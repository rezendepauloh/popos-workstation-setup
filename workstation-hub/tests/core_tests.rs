use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use tempfile_helper::TempSandbox;
use workstation_hub::models::catalog::{
    HOMELAB_SETUP_MODULES, HOMELAB_UTIL_ACTIONS, HOMELAB_WEB_SERVICES, LOCAL_UTIL_ACTIONS,
    SETUP_MODULES,
};
use workstation_hub::models::doc_entry::{
    AlertKind, DocSourceKind, MarkdownBlock, MarkdownInlineKind, MarkdownLinkResolution,
};
use workstation_hub::models::env_entry::{EnvTarget, EnvVarItem, is_secret_key};
use workstation_hub::models::log_entry::AnsiColor;
use workstation_hub::services::ansi_parser::parse_ansi_line;
use workstation_hub::services::doc_service::{
    CATEGORY_ALL, SOURCE_ALL, available_categories, available_sources, discover_all_documents,
    export_standalone_html, filter_documents, parse_inlines, parse_markdown, resolve_markdown_link,
};
use workstation_hub::services::env_service::{load_env_file, save_env_file};
use workstation_hub::services::input_validator::{
    resolve_safe_script, validate_env_key, validate_env_value, validate_identifier,
    validate_module_filename,
};
use workstation_hub::services::progress_service::{
    clear_all_flags, clear_flag, progress_file_path, read_completed_flags,
};
use workstation_hub::services::runner_service::{
    build_remote_homelab_logs_command, build_script_command, build_setup_batch_command,
    build_tailscale_command, build_vpn_mpms_command,
};

mod tempfile_helper {
    use std::fs;
    use std::path::{Path, PathBuf};

    pub struct TempSandbox {
        path: PathBuf,
    }

    impl TempSandbox {
        pub fn new(prefix: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "whub_test_{prefix}_{}_{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(&p).unwrap();
            Self { path: p }
        }

        pub fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempSandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

#[test]
fn test_catalog_has_all_28_modules_and_valid_filenames() {
    assert_eq!(SETUP_MODULES.len(), 28);
    for (idx, m) in SETUP_MODULES.iter().enumerate() {
        let expected_id = format!("{:02}", idx + 1);
        assert_eq!(m.id, expected_id);
        assert!(validate_module_filename(m.filename).is_ok());
        assert!(!m.flag_name.is_empty());
    }
    assert!(!LOCAL_UTIL_ACTIONS.is_empty());
    assert!(!HOMELAB_UTIL_ACTIONS.is_empty());
    assert!(HOMELAB_UTIL_ACTIONS.iter().any(|a| a.id == "hl_reparar_zrok_check"));
    assert!(HOMELAB_UTIL_ACTIONS.iter().any(|a| a.id == "hl_reparar_zrok_repair"));
    assert_eq!(HOMELAB_SETUP_MODULES.len(), 7);
    assert_eq!(HOMELAB_WEB_SERVICES.len(), 22);
}

#[test]
fn test_input_validator_fail_closed_rules() {
    assert!(validate_module_filename("01_otimizacao_sistema.sh").is_ok());
    assert!(validate_module_filename("../evil.sh").is_err());
    assert!(validate_module_filename("01_bad;rm.sh").is_err());

    assert!(validate_identifier("immich").is_ok());
    assert!(validate_identifier("arr-stack").is_ok());
    assert!(validate_identifier("immich; whoami").is_err());
    assert!(validate_identifier("-flag").is_err());

    assert!(validate_env_key("LOCAL_DNS_PRIMARY").is_ok());
    assert!(validate_env_key("1BAD").is_err());
    assert!(validate_env_key("BAD KEY").is_err());

    assert!(validate_env_value("valor seguro 123").is_ok());
    assert!(validate_env_value("linha1\nEVIL=1").is_err());
}

#[test]
fn test_resolve_safe_script_blocks_traversal() {
    let sb = TempSandbox::new("traversal");
    let scripts_dir = sb.path().join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();
    let ok_script = scripts_dir.join("01_test.sh");
    fs::write(&ok_script, "#!/bin/bash\n").unwrap();

    assert!(resolve_safe_script(sb.path(), "scripts/01_test.sh").is_ok());
    assert!(resolve_safe_script(sb.path(), "../etc/passwd").is_err());
    assert!(resolve_safe_script(sb.path(), "/etc/passwd").is_err());
}

#[test]
fn test_ansi_parser_extracts_colors_and_handles_cr() {
    let parsed = parse_ansi_line("\x1b[0;32m[SUCCESS]\x1b[0m Concluído");
    assert_eq!(parsed.as_plain_text(), "[SUCCESS] Concluído");
    assert_eq!(parsed.segments[0].color, AnsiColor::Green);

    let cr_parsed = parse_ansi_line("Progresso 10%\rProgresso 100%");
    assert_eq!(cr_parsed.as_plain_text(), "Progresso 100%");
}

#[test]
fn test_env_service_masks_secrets_enforces_0600_and_blocks_symlinks() {
    assert!(is_secret_key("VPN_PASSWORD"));
    assert!(is_secret_key("RCLONE_CONFIG_TOKEN"));
    assert!(!is_secret_key("LOCAL_DNS_PRIMARY"));

    let sb = TempSandbox::new("env");
    fs::write(
        sb.path().join(".env.example"),
        "# Comentário preservado\nLOCAL_DNS_PRIMARY=\"192.168.0.10\"\nVPN_PASSWORD=\"placeholder\"\n",
    )
    .unwrap();

    let loaded = load_env_file(sb.path(), EnvTarget::Popos).unwrap();
    assert!(loaded.loaded_from_example);
    assert_eq!(loaded.entries.len(), 2);

    let updated = vec![
        EnvVarItem {
            key: "LOCAL_DNS_PRIMARY".into(),
            value: "192.168.0.50".into(),
            comment: String::new(),
            section: String::new(),
            is_secret: false,
            revealed: false,
        },
        EnvVarItem {
            key: "VPN_PASSWORD".into(),
            value: "segredo_teste_unitario".into(),
            comment: String::new(),
            section: String::new(),
            is_secret: true,
            revealed: false,
        },
    ];

    let saved = save_env_file(sb.path(), EnvTarget::Popos, &updated).unwrap();
    let mode = fs::metadata(&saved).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    let raw = fs::read_to_string(&saved).unwrap();
    assert!(raw.contains("# Comentário preservado"));
    assert!(raw.contains("LOCAL_DNS_PRIMARY=\"192.168.0.50\""));

    // Symlink check (fail-closed)
    let link_root = sb.path().join("sym");
    fs::create_dir_all(&link_root).unwrap();
    symlink(&saved, link_root.join(".env")).unwrap();
    assert!(load_env_file(&link_root, EnvTarget::Popos).is_err());
}

#[test]
fn test_progress_tracker_and_command_builders() {
    let sb = TempSandbox::new("progress");
    fs::create_dir_all(sb.path().join("Logs")).unwrap();
    fs::create_dir_all(sb.path().join("scripts")).unwrap();
    fs::write(
        sb.path().join("scripts/01_otimizacao_sistema.sh"),
        "#!/bin/bash\n",
    )
    .unwrap();

    fs::write(
        progress_file_path(sb.path()),
        "OTIMIZACAO_SISTEMA\nCONFIG_TECLADO\n",
    )
    .unwrap();
    let flags = read_completed_flags(sb.path());
    assert!(flags.contains("OTIMIZACAO_SISTEMA"));
    assert!(flags.contains("CONFIG_TECLADO"));

    clear_flag(sb.path(), "OTIMIZACAO_SISTEMA").unwrap();
    let flags2 = read_completed_flags(sb.path());
    assert!(!flags2.contains("OTIMIZACAO_SISTEMA"));
    assert!(flags2.contains("CONFIG_TECLADO"));

    clear_all_flags(sb.path()).unwrap();
    assert!(read_completed_flags(sb.path()).is_empty());

    let cmd = build_script_command(
        "Teste",
        sb.path(),
        "scripts/01_otimizacao_sistema.sh",
        &["--force"],
        true,
    )
    .unwrap();
    assert_eq!(cmd.program, "/usr/bin/pkexec");
    assert_eq!(cmd.args[0], "bash");

    let batch = build_setup_batch_command(
        "Batch",
        sb.path(),
        &["01_otimizacao_sistema.sh".into()],
        false,
    )
    .unwrap();
    assert_eq!(batch.program, "/usr/bin/pkexec");
    if let Some(p) = batch.cleanup_file {
        assert!(p.exists());
        let _ = fs::remove_file(p);
    }

    let vpn = build_vpn_mpms_command("123456", "", sb.path());
    assert_eq!(vpn.program, "/usr/bin/bash");
    assert!(vpn.args.iter().any(|a| a == "123456"));

    let ts = build_tailscale_command("up", sb.path());
    assert_eq!(ts.program, "/usr/bin/pkexec");
    assert_eq!(ts.args, vec!["tailscale", "up"]);

    let rlogs = build_remote_homelab_logs_command("umbrel", "umbrel.local", sb.path());
    assert_eq!(rlogs.program, "ssh");
    assert!(rlogs.args.iter().any(|a| a == "umbrel@umbrel.local"));
}

#[test]
fn test_log_rotation_3mb_max_3_files() {
    let sb = TempSandbox::new("logrot");
    let logs_dir = sb.path().join("logs");
    // Simulate small max_bytes=120 to trigger rotation across 4 writes
    for i in 1..=4 {
        workstation_hub::services::log_service::append_rotated_log_with_limit(
            &logs_dir,
            &format!("Exec_{i}"),
            "linha de log de teste com conteudo suficiente para rotacionar",
            120,
        )
        .unwrap();
    }
    assert!(logs_dir.join("workstation-hub.log").exists());
    assert!(logs_dir.join("workstation-hub.1.log").exists());
    assert!(logs_dir.join("workstation-hub.2.log").exists());
    assert!(!logs_dir.join("workstation-hub.3.log").exists());

    let parsed = workstation_hub::services::log_service::parse_hub_executions(&logs_dir);
    assert!(!parsed.is_empty());
    assert_eq!(parsed[0].label, "Exec_4");
}

#[test]
fn test_env_service_merges_missing_example_keys() {
    let sb = TempSandbox::new("envmerge");
    fs::write(
        sb.path().join(".env.example"),
        "EXISTING_KEY=\"default\"\nNEW_REMOTE_KEY=\"placeholder\"\n",
    )
    .unwrap();
    fs::write(sb.path().join(".env"), "EXISTING_KEY=\"custom\"\n").unwrap();

    let loaded = load_env_file(sb.path(), EnvTarget::Popos).unwrap();
    assert!(!loaded.loaded_from_example);
    assert_eq!(loaded.entries.len(), 2);
    assert_eq!(loaded.entries[0].value, "custom");
    assert_eq!(loaded.entries[1].key, "NEW_REMOTE_KEY");
}

#[test]
fn test_ui_responsiveness_and_padding_helpers() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ui_src = fs::read_to_string(manifest_dir.join("src/views/ui.rs")).unwrap();
    assert!(ui_src.contains("widget::flex_row"));
    assert!(ui_src.contains("Wrapping::WordOrGlyph"));
    assert!(ui_src.contains("padding([8, 16])"));
    assert!(ui_src.contains("padding([0, 14, 0, 0])"));

    let views_dir = manifest_dir.join("src/views");
    for entry in fs::read_dir(&views_dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "rs") {
            let fname = path.file_name().unwrap().to_str().unwrap();
            if matches!(
                fname,
                "dashboard.rs"
                    | "docker.rs"
                    | "homelab.rs"
                    | "network.rs"
                    | "panel_tray.rs"
                    | "remote.rs"
                    | "settings.rs"
                    | "setup.rs"
                    | "system.rs"
                    | "tests.rs"
                    | "utils.rs"
                    | "vpn.rs"
            ) {
                let content = fs::read_to_string(&path).unwrap();
                assert!(
                    content.contains("ui::page_scroll("),
                    "{fname} deve usar ui::page_scroll para manter margem da barra de rolagem"
                );
            }
        }
    }
}

#[test]
fn test_doc_service_discovery_fulltext_search_and_symlink_blocking() {
    let popos = TempSandbox::new("docs_popos");
    let homelab = TempSandbox::new("docs_homelab");
    let outside = TempSandbox::new("docs_outside");

    fs::create_dir_all(popos.path().join("Docs/guias")).unwrap();
    fs::create_dir_all(popos.path().join("Docs/issues")).unwrap();
    fs::create_dir_all(homelab.path().join("Docs")).unwrap();

    fs::write(
        popos.path().join("README.md"),
        "# 🚀 Workstation Setup\n\n> Guia principal de automação COSMIC Wayland.\n",
    )
    .unwrap();
    fs::write(
        popos.path().join("Docs/guias/backup_android.md"),
        "# 📱 Backup Android ADB\n\nProcedimento rápido para extração de fotos via ADB.\n\nPalavra-chave oculta: `scrcpy_wireless_token`.\n",
    )
    .unwrap();
    fs::write(
        popos.path().join("Docs/issues/issue_cedilha.md"),
        "# 🚨 Cedilha Wayland\n\nPatch binário em ui::CharacterComposer.\n",
    )
    .unwrap();
    fs::write(
        homelab.path().join("Docs/README.md"),
        "# 🏠 Homelab umbrelOS\n\nDocumentação da infraestrutura self-hosted.\n",
    )
    .unwrap();

    // Cria symlink apontando para fora da raiz — deve ser ignorado (fail-closed)
    let secret_outside = outside.path().join("leak.md");
    fs::write(&secret_outside, "# Segredo Externo\n\nNão deve aparecer.").unwrap();
    symlink(&secret_outside, popos.path().join("Docs/guias/symlink_leak.md")).unwrap();

    let docs = discover_all_documents(popos.path(), homelab.path());
    assert_eq!(docs.len(), 4);
    assert!(docs.iter().all(|d| !d.file_name.contains("symlink_leak")));

    let android_doc = docs
        .iter()
        .find(|d| d.file_name == "backup_android.md")
        .unwrap();
    assert_eq!(android_doc.emoji, "📱");
    assert_eq!(android_doc.title, "Backup Android ADB");
    assert_eq!(android_doc.badge_text, "GUIA");
    assert!(android_doc.summary.contains("extração de fotos"));

    let sources = available_sources(&docs);
    assert!(sources.contains(&SOURCE_ALL.to_string()));
    assert!(sources.contains(&DocSourceKind::PoposWorkstation.label().to_string()));
    assert!(sources.contains(&DocSourceKind::Homelab.label().to_string()));

    let cats = available_categories(&docs, DocSourceKind::PoposWorkstation.label());
    assert!(cats.contains(&CATEGORY_ALL.to_string()));
    assert!(cats.contains(&"Guias & Manuais".to_string()));
    assert!(cats.contains(&"Issues & Diagnósticos".to_string()));

    // Busca full-text no corpo do documento
    let hits = filter_documents(&docs, "scrcpy_wireless_token", SOURCE_ALL, CATEGORY_ALL);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].file_name, "backup_android.md");

    // Filtro por origem
    let homelab_hits = filter_documents(&docs, "", DocSourceKind::Homelab.label(), CATEGORY_ALL);
    assert_eq!(homelab_hits.len(), 1);
    assert_eq!(homelab_hits[0].source_kind, DocSourceKind::Homelab);
}

#[test]
fn test_doc_service_markdown_parser_alerts_lists_inlines_and_links() {
    let md = r#"# Título Principal

> [!WARNING]
> Atenção ao rodar *comando* com ~~risco~~ e `flag`.

1. Primeiro passo
  - Subitem aninhado
- [x] Concluído
- [ ] Pendente

```bash
echo "hello"
```
"#;
    let blocks = parse_markdown(md);
    assert!(matches!(blocks[0], MarkdownBlock::Heading { level: 1, .. }));
    assert!(matches!(
        blocks[1],
        MarkdownBlock::BlockQuote {
            alert: Some(AlertKind::Warning),
            ..
        }
    ));
    let Some(MarkdownBlock::List { items }) = blocks.get(2) else {
        panic!("Bloco de lista esperado");
    };
    assert_eq!(items.len(), 4);
    assert_eq!(items[0].marker, "1.");
    assert_eq!(items[1].indent_level, 1);
    assert_eq!(items[2].checked, Some(true));
    assert_eq!(items[3].checked, Some(false));

    let inlines = parse_inlines("**negrito** *itálico* ~~riscado~~ `cod` <kbd>Ctrl</kbd>");
    assert!(inlines.iter().any(|s| s.kind == MarkdownInlineKind::Bold));
    assert!(inlines.iter().any(|s| s.kind == MarkdownInlineKind::Italic));
    assert!(
        inlines
            .iter()
            .any(|s| s.kind == MarkdownInlineKind::Strikethrough)
    );
    assert!(inlines.iter().any(|s| s.kind == MarkdownInlineKind::Code));
    assert!(inlines.iter().any(|s| s.kind == MarkdownInlineKind::Kbd));

    // Resolução fail-closed de links
    let sb = TempSandbox::new("docs_links");
    fs::create_dir_all(sb.path().join("Docs/img")).unwrap();
    let cur = sb.path().join("Docs/guia.md");
    let target = sb.path().join("Docs/outro.md");
    let img = sb.path().join("Docs/img/foto.png");
    fs::write(&cur, "# Guia").unwrap();
    fs::write(&target, "# Outro").unwrap();
    fs::write(&img, [0x89, b'P', b'N', b'G']).unwrap();

    assert!(matches!(
        resolve_markdown_link(sb.path(), &cur, "outro.md"),
        MarkdownLinkResolution::InternalDocument { .. }
    ));
    assert!(matches!(
        resolve_markdown_link(sb.path(), &cur, "img/foto.png"),
        MarkdownLinkResolution::LocalImage(_)
    ));
    assert!(matches!(
        resolve_markdown_link(sb.path(), &cur, "https://example.com"),
        MarkdownLinkResolution::ExternalHttpUrl(_)
    ));
    assert!(matches!(
        resolve_markdown_link(sb.path(), &cur, "#secao-1"),
        MarkdownLinkResolution::Anchor(_)
    ));
    // Traversal deve ser bloqueado
    assert!(matches!(
        resolve_markdown_link(sb.path(), &cur, "../../../etc/passwd"),
        MarkdownLinkResolution::Unsupported(_)
    ));
}

#[test]
fn test_doc_service_export_standalone_html_embeds_images_and_escapes_xss() {
    let sb = TempSandbox::new("docs_html");
    fs::create_dir_all(sb.path().join("Docs")).unwrap();
    let img = sb.path().join("Docs/sample.png");
    fs::write(&img, [0x89, b'P', b'N', b'G', 0x0D, 0x0A]).unwrap();
    let doc_path = sb.path().join("Docs/manual.md");
    let raw_md = "# 📘 Manual <script>alert(1)</script>\n\n> [!TIP]\n> Dica útil.\n\n![Print](sample.png)\n";
    fs::write(&doc_path, raw_md).unwrap();

    let docs = discover_all_documents(sb.path(), sb.path());
    let doc = docs.iter().find(|d| d.file_name == "manual.md").unwrap();
    let html = export_standalone_html(doc, raw_md);

    assert!(html.contains("<!DOCTYPE html>"));
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("alert-tip"));
    assert!(html.contains("data:image/png;base64,"));
    assert!(html.contains("id=\"btnToggleToc\""));
    assert!(html.contains("↑ Topo"));
    assert!(html.contains("id=\"sec-1\""));
    assert!(html.contains("class=\"toc-item toc-l1\""));
}

#[test]
fn test_docker_update_analyzer_parsers() {
    use workstation_hub::services::probe_service::{
        parse_imagetools_digest, parse_local_image_metadata, parse_remote_manifest_digest,
        short_sha,
    };

    assert_eq!(short_sha("sha256:abcdef1234567890"), "abcdef123456");
    assert_eq!(short_sha(""), "desconhecido");

    let imagetools_out = "Name:      docker.io/dockurr/windows:latest\nMediaType: application/vnd.oci.image.index.v1+json\nDigest:    sha256:16fd7c39a3e48bb946d29c59dc6015942e5b900a1fa5d7e5552053bfc48ee2ea\n";
    assert_eq!(
        parse_imagetools_digest(imagetools_out).as_deref(),
        Some("sha256:16fd7c39a3e48bb946d29c59dc6015942e5b900a1fa5d7e5552053bfc48ee2ea")
    );

    let img_json = r#"[{
        "Config": {
            "Labels": {
                "org.opencontainers.image.version": "1.2.3"
            }
        },
        "RepoDigests": [
            "nginx@sha256:11111111111122222222222233333333"
        ]
    }]"#;
    let (ver, digests, primary) = parse_local_image_metadata(img_json, "sha256:fallback");
    assert_eq!(ver, "1.2.3");
    assert!(digests.contains("sha256:11111111111122222222222233333333"));
    assert_eq!(primary, "sha256:11111111111122222222222233333333");

    let manifest_list_json = r#"[
        {
            "Descriptor": {
                "digest": "sha256:arm64digest0000000000",
                "platform": { "os": "linux", "architecture": "arm64" }
            }
        },
        {
            "Descriptor": {
                "digest": "sha256:amd64digest9999999999",
                "platform": { "os": "linux", "architecture": "amd64" }
            }
        }
    ]"#;
    assert_eq!(
        parse_remote_manifest_digest(manifest_list_json, "amd64").as_deref(),
        Some("sha256:amd64digest9999999999")
    );
    assert_eq!(
        parse_remote_manifest_digest(manifest_list_json, "arm64").as_deref(),
        Some("sha256:arm64digest0000000000")
    );

    let single_manifest_json = r#"{
        "Descriptor": {
            "digest": "sha256:singledigest55555555"
        }
    }"#;
    assert_eq!(
        parse_remote_manifest_digest(single_manifest_json, "amd64").as_deref(),
        Some("sha256:singledigest55555555")
    );
}

#[test]
fn test_parse_onedrive_sync_status_and_winapps_view() {
    use workstation_hub::services::probe_service::parse_onedrive_sync_status;

    let sample = "\u{feff}{\"state\":\"completed\",\"message\":\"Sincronização concluída (34s).\",\"timestamp\":\"2026-11-28T02:43:20\"}";
    let (state, msg, ts) = parse_onedrive_sync_status(sample);
    assert_eq!(state, "completed");
    assert_eq!(msg, "Sincronização concluída (34s).");
    assert_eq!(ts, "2026-11-28T02:43:20");

    let (empty_st, empty_msg, empty_ts) = parse_onedrive_sync_status("not json");
    assert!(empty_st.is_empty());
    assert!(empty_msg.is_empty());
    assert!(empty_ts.is_empty());

    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let winapps_view = fs::read_to_string(manifest_dir.join("src/views/winapps.rs")).unwrap();
    assert!(winapps_view.contains("sync_onedrive"));
    assert!(winapps_view.contains("ui::page_scroll"));
    assert!(winapps_view.contains("ui::wrap_row"));
}

#[test]
fn test_telemetry_parsers_and_ring_buffer_history() {
    use workstation_hub::models::status::{
        FastTelemetrySample, NetworkHostStatus, TelemetryHistory,
    };
    use workstation_hub::services::probe_service::{
        parse_human_size_bytes, parse_proc_net_dev, parse_proc_stat_cpu,
    };
    use workstation_hub::views::charts::{format_bytes, format_rate_kib};

    // Human-readable size parser (Docker df format)
    assert_eq!(parse_human_size_bytes("0B"), 0);
    assert_eq!(parse_human_size_bytes("1.5GB (50%)"), 1_500_000_000);
    assert_eq!(parse_human_size_bytes("512MB"), 512_000_000);
    assert_eq!(parse_human_size_bytes("2GiB"), 2 * 1_073_741_824);

    // /proc/stat CPU parser
    let stat_sample = "cpu  100 20 30 800 50 0 0 0 0 0\ncpu0 50 10 15 400 25 0 0 0 0 0\n";
    let (busy, total) = parse_proc_stat_cpu(stat_sample).expect("should parse cpu line");
    assert_eq!(total, 1000);
    assert_eq!(busy, 150);

    // /proc/net/dev parser (excludes lo, veth, docker, br-)
    let net_sample = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 999999       10    0    0    0     0          0         0 999999       10    0    0    0     0       0          0
  enp5s0: 102400    100    0    0    0     0          0         0  20480       50    0    0    0     0       0          0
docker0: 500000      50    0    0    0     0          0         0 500000       50    0    0    0     0       0          0
veth123: 123456      12    0    0    0     0          0         0 123456       12    0    0    0     0       0          0
  wlan0:  10240      10    0    0    0     0          0         0   4096       10    0    0    0     0       0          0
";
    let (rx, tx) = parse_proc_net_dev(net_sample);
    assert_eq!(rx, 112_640);
    assert_eq!(tx, 24_576);

    // Ring-buffer cap & clamping
    let mut hist = TelemetryHistory::new(12);
    for i in 0..20 {
        hist.push_sample(&FastTelemetrySample {
            cpu_percent: (i * 10) as f32,
            ram_percent: 55.5,
            gpu_detected: true,
            gpu_util_percent: 40.0,
            gpu_temp_c: Some(61.0),
            cpu_temp_c: Some(52.0),
            net_rx_kib_s: 128.0,
            net_tx_kib_s: 32.0,
            ..Default::default()
        });
    }
    assert_eq!(hist.cpu_pct.len(), 12);
    assert_eq!(*hist.cpu_pct.back().unwrap(), 100.0);
    assert_eq!(hist.gpu_util_pct.len(), 12);
    assert_eq!(hist.net_rx_kib_s.len(), 12);

    hist.push_network_latencies(&[NetworkHostStatus {
        label: "Gateway".to_string(),
        host: "192.168.0.1".to_string(),
        network_type: "LAN".to_string(),
        online: true,
        latency_ms: "1.2 ms".to_string(),
        latency_val_ms: Some(1.2),
    }]);
    assert_eq!(hist.host_latencies.get("Gateway").unwrap().len(), 1);

    // Chart formatting helpers
    assert_eq!(format_rate_kib(0.5), "512 B/s");
    assert_eq!(format_rate_kib(42.5), "42.5 KB/s");
    assert_eq!(format_rate_kib(2048.0), "2.00 MB/s");
    assert_eq!(format_bytes(1024 * 1024 * 1024), "1.00 GB");
}

#[test]
fn test_homelab_telemetry_and_http_status_parsers() {
    use workstation_hub::models::status::{
        HomelabServiceHealth, ServiceHealthState, TelemetryHistory,
    };
    use workstation_hub::services::probe_service::{
        parse_homelab_telemetry_output, parse_http_status_code,
    };

    assert_eq!(parse_http_status_code("HTTP/1.1 200 OK\r\nServer: nginx"), Some(200));
    assert_eq!(parse_http_status_code("HTTP/1.0 502 Bad Gateway\r\n"), Some(502));
    assert_eq!(parse_http_status_code("not-http"), None);

    let sample_ssh = "\
LOAD|1.20|4
MEM|16777216|8388608
TEMP|48500
DISK|/|45G|120G|75G|38%
DISK|/mnt/disk1|620G|930G|310G|67%
DOCKER|28|26|immich_ml,jellyfin
";
    let tel = parse_homelab_telemetry_output(sample_ssh);
    assert!(tel.online);
    assert!((tel.cpu_percent - 30.0).abs() < 0.1);
    assert_eq!(tel.cpu_temp_c, Some(48.5));
    assert!((tel.ram_percent - 50.0).abs() < 0.1);
    assert_eq!(tel.disks.len(), 2);
    assert_eq!(tel.disks[1].mount_point, "/mnt/disk1");
    assert_eq!(tel.disks[1].used_percent, 67.0);
    assert_eq!(tel.containers_total, 28);
    assert_eq!(tel.containers_running, 26);
    assert_eq!(tel.containers_unhealthy, vec!["immich_ml", "jellyfin"]);

    let mut hist = TelemetryHistory::default();
    hist.push_homelab_snapshot(
        &tel,
        &[HomelabServiceHealth {
            name: "Immich Fotos".to_string(),
            subdomain: "fotos".to_string(),
            port: 2283,
            state: ServiceHealthState::Online,
            http_status: Some(200),
            latency_ms: Some(12.5),
            detail: "200 · 12 ms".to_string(),
        }],
    );
    assert_eq!(hist.homelab_cpu_pct.len(), 1);
    assert_eq!(hist.homelab_service_latencies.get("fotos").unwrap().len(), 1);
}

#[test]
fn test_parse_test_execution_metrics_python_and_rust() {
    use workstation_hub::services::log_service::{
        HubExecutionRecord, parse_test_execution_metrics,
    };

    let py_rec = HubExecutionRecord {
        timestamp: "2026-11-28 11:00:00".to_string(),
        label: "Suíte de Testes Pop!_OS".to_string(),
        body: "Sucesso Total : 42\nFalhas : 2\nErros : 0\nIgnorados : 1\n".to_string(),
    };
    let py_m = parse_test_execution_metrics(&py_rec).expect("should parse python test run");
    assert_eq!(py_m.suite_key, "popos_full");
    assert_eq!(py_m.passed, 42);
    assert_eq!(py_m.failed, 2);
    assert_eq!(py_m.ignored, 1);
    assert!(!py_m.succeeded);

    let rust_rec = HubExecutionRecord {
        timestamp: "2026-11-28 11:05:00".to_string(),
        label: "Suíte Rust (workstation-hub cargo test)".to_string(),
        body: "test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured\n".to_string(),
    };
    let rust_m = parse_test_execution_metrics(&rust_rec).expect("should parse rust test run");
    assert_eq!(rust_m.suite_key, "hub_rust");
    assert_eq!(rust_m.passed, 16);
    assert_eq!(rust_m.failed, 0);
    assert!(rust_m.succeeded);
    assert!((rust_m.pass_rate_percent() - 100.0).abs() < 0.01);

    let hl_rec = HubExecutionRecord {
        timestamp: "2026-11-28 12:08:00".to_string(),
        label: "Testes Homelab Completo (umbrelos-scripts)".to_string(),
        body: "⏱ Tempo: 99.6ms | Rodados: 10 | Falhas: 0 | Erros: 0\n✔ SUCESSO: Todos os testes passaram perfeitamente!\nTotal: 17 | Passou: 17 | Falhas: 0 | Erros: 0\n".to_string(),
    };
    let hl_m = parse_test_execution_metrics(&hl_rec).expect("should parse homelab test run");
    assert_eq!(hl_m.suite_key, "homelab_full");
    assert_eq!(hl_m.passed, 17);
    assert_eq!(hl_m.failed, 0);
    assert!(hl_m.succeeded);
    assert!((hl_m.pass_rate_percent() - 100.0).abs() < 0.01);
}

#[test]
fn test_panel_applet_reorder_step_and_drag_drop() {
    use workstation_hub::models::status::PanelSegment;
    use workstation_hub::services::panel_tray_service::{
        fallback_sni_icon_with_map, reorder_before_in_lists, reorder_step_in_lists,
    };

    let mut start = vec!["a".to_string(), "b".to_string()];
    let mut center = vec!["c".to_string()];
    let mut end = vec![
        "io.github.TopiCsarno.YapCap".to_string(),
        "io.github.cosmic_utils.minimon-applet".to_string(),
        "com.system76.CosmicAppletStatusArea".to_string(),
    ];

    // Move Minimon up (left) before YapCap
    assert!(reorder_step_in_lists(
        &mut start,
        &mut center,
        &mut end,
        "io.github.cosmic_utils.minimon-applet",
        -1
    ));
    assert_eq!(end[0], "io.github.cosmic_utils.minimon-applet");
    assert_eq!(end[1], "io.github.TopiCsarno.YapCap");

    // Drag YapCap to Center before "c"
    assert!(reorder_before_in_lists(
        &mut start,
        &mut center,
        &mut end,
        "io.github.TopiCsarno.YapCap",
        "c",
        PanelSegment::Center
    ));
    assert_eq!(center, vec!["io.github.TopiCsarno.YapCap", "c"]);
    assert!(!end.contains(&"io.github.TopiCsarno.YapCap".to_string()));

    // Dynamic desktop icon lookup for ZapZap
    let mut map = std::collections::HashMap::new();
    map.insert(
        "zapzap".to_string(),
        "/var/lib/flatpak/exports/share/icons/hicolor/scalable/apps/com.rtosta.zapzap.svg"
            .to_string(),
    );
    let icon = fallback_sni_icon_with_map("ZapZap", "ZapZap", "", &map);
    assert!(icon.contains("zapzap"), "esperava ícone do zapzap, obtido: {icon}");
}

#[test]
fn test_tv_diagnostics_json_parser_and_error_handling() {
    use workstation_hub::services::tv_diag_service::parse_tv_diagnostics_json;

    let sample = r#"{
        "timestamp": "2026-11-29 14:00:00",
        "local_ips": ["10.0.0.10"],
        "devices": [
            {
                "id": "projector",
                "label": "Projetor Samsung",
                "platform": "tizen",
                "platform_label": "Samsung Tizen",
                "ip": "10.0.0.13",
                "mac": "aa:bb:cc:dd:ee:01",
                "configured": true,
                "online": true,
                "latency_ms": 11.5,
                "device_name": "Projetor Teste",
                "model_name": "SP-LSP3BLAXZA",
                "os_version": "Tizen 6.5",
                "resolution": "1920x1080",
                "power_state": "on",
                "developer_mode": true,
                "sdb_connected": true,
                "open_ports": [8001, 26101],
                "health_score": 88,
                "summary": {
                    "total_apps": 2,
                    "active_apps": 2,
                    "unused_apps": 0,
                    "dev_mode_apps": 1,
                    "store_apps": 1,
                    "total_apps_bytes": 52428800,
                    "duplicate_titles": []
                },
                "alerts": [{"level": "ok", "title": "TV saudável", "detail": "Tudo certo"}],
                "apps": [
                    {
                        "title": "Jellyfin",
                        "app_id": "AprZAARz4r.Jellyfin",
                        "package_name": "AprZAARz4r",
                        "hub_id": "AprZAARz4r.Jellyfin",
                        "size_bytes": 15728640,
                        "use_count": 8,
                        "is_dev_mode": true,
                        "is_removable": true,
                        "source": "Dev Mode (SDB)"
                    }
                ],
                "maintenance_tips": ["Cold Reboot"]
            },
            {
                "id": "semp",
                "label": "Smart TV SEMP (Google TV)",
                "platform": "android_tv",
                "platform_label": "Google TV / Android TV",
                "ip": "10.0.0.65",
                "configured": true,
                "online": true,
                "open_ports": [6466, 8008],
                "health_score": 100
            }
        ]
    }"#;

    let report = parse_tv_diagnostics_json(sample).expect("JSON válido deve ser parseado");
    assert_eq!(report.devices.len(), 2);
    assert_eq!(report.devices[0].id, "projector");
    assert_eq!(report.devices[0].health_score, 88);
    assert_eq!(report.devices[0].apps.len(), 1);
    assert!(report.devices[0].apps[0].is_dev_mode);
    assert_eq!(report.devices[1].id, "semp");
    assert_eq!(report.devices[1].platform, "android_tv");

    assert!(parse_tv_diagnostics_json("").is_err());
    assert!(parse_tv_diagnostics_json("{invalido").is_err());
}
