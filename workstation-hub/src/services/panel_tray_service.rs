use crate::models::status::{
    ManagedIndicatorInfo, PanelAndTrayInfo, PanelAppletInfo, PanelSegment, PanelTarget,
    TrayItemInfo,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;

fn cosmic_target_dir(target: PanelTarget) -> PathBuf {
    let sub = match target {
        PanelTarget::Panel => "cosmic/com.system76.CosmicPanel.Panel/v1",
        PanelTarget::Dock => "cosmic/com.system76.CosmicPanel.Dock/v1",
    };
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join(sub)
}

fn status_hub_config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("cosmic/io.github.marcelogomes90.cosmic-ext-applet-status-hub/v1")
}

pub fn parse_status_hub_keys(raw: &str) -> Vec<String> {
    parse_ron_string_list(raw)
}

fn format_status_hub_keys(ids: &[String]) -> String {
    if ids.is_empty() {
        return "[]\n".to_string();
    }
    let mut out = String::from("[\n");
    for id in ids {
        let escaped = id.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&format!(
            "    (\n        id: \"{escaped}\",\n        dup: 0,\n    ),\n"
        ));
    }
    out.push_str("]\n");
    out
}

pub fn move_tray_item_step(item_id: &str, delta: isize) -> Result<(), String> {
    let dir = status_hub_config_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar config do Status Hub: {e}"))?;
    }
    let order_path = dir.join("order");
    let mut ids = parse_status_hub_keys(&fs::read_to_string(&order_path).unwrap_or_default());
    if let Some(idx) = ids.iter().position(|id| id == item_id) {
        let target = idx as isize + delta;
        if target >= 0 && (target as usize) < ids.len() {
            let item = ids.remove(idx);
            ids.insert(target as usize, item);
            fs::write(&order_path, format_status_hub_keys(&ids))
                .map_err(|e| format!("Falha ao gravar ordem do Status Hub: {e}"))?;
        }
    }
    Ok(())
}

pub fn move_tray_item_before(source_id: &str, target_id: &str) -> Result<(), String> {
    if source_id.is_empty() || source_id == target_id {
        return Ok(());
    }
    let dir = status_hub_config_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar config do Status Hub: {e}"))?;
    }
    let order_path = dir.join("order");
    let mut ids = parse_status_hub_keys(&fs::read_to_string(&order_path).unwrap_or_default());
    ids.retain(|id| id != source_id);
    if let Some(idx) = ids.iter().position(|id| id == target_id) {
        ids.insert(idx, source_id.to_string());
    } else {
        ids.push(source_id.to_string());
    }
    fs::write(&order_path, format_status_hub_keys(&ids))
        .map_err(|e| format!("Falha ao gravar ordem do Status Hub: {e}"))?;
    Ok(())
}

pub fn toggle_tray_item_pin(item_id: &str) -> Result<bool, String> {
    if item_id.is_empty() {
        return Ok(false);
    }
    let dir = status_hub_config_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Falha ao criar config do Status Hub: {e}"))?;
    }
    let pinned_path = dir.join("pinned");
    let mut ids = parse_status_hub_keys(&fs::read_to_string(&pinned_path).unwrap_or_default());
    let now_pinned = if let Some(idx) = ids.iter().position(|id| id == item_id) {
        ids.remove(idx);
        false
    } else {
        ids.push(item_id.to_string());
        true
    };
    fs::write(&pinned_path, format_status_hub_keys(&ids))
        .map_err(|e| format!("Falha ao gravar fixados do Status Hub: {e}"))?;
    Ok(now_pinned)
}

fn parse_ron_string_list(text: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut in_quotes = false;
    let mut escaped = false;
    let mut current = String::new();
    for ch in text.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            if in_quotes {
                if !current.is_empty() {
                    items.push(current.clone());
                    current.clear();
                }
                in_quotes = false;
            } else {
                in_quotes = true;
            }
        } else if in_quotes {
            current.push(ch);
        }
    }
    items
}

pub fn parse_panel_wings(raw: &str) -> (Vec<String>, Vec<String>) {
    if let Some((left, right)) = raw.split_once("],") {
        (parse_ron_string_list(left), parse_ron_string_list(right))
    } else {
        (Vec::new(), parse_ron_string_list(raw))
    }
}

pub fn parse_panel_center(raw: &str) -> Vec<String> {
    parse_ron_string_list(raw)
}

fn format_ron_array(items: &[String]) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let mut out = String::from("[\n");
    for item in items {
        out.push_str(&format!("    \"{item}\",\n"));
    }
    out.push(']');
    out
}

fn write_panel_lists(
    dir: &Path,
    start: &[String],
    center: &[String],
    end: &[String],
) -> Result<(), String> {
    let wings_path = dir.join("plugins_wings");
    let center_path = dir.join("plugins_center");

    let wings_out = format!(
        "Some(({}, {}))\n",
        format_ron_array(start),
        format_ron_array(end)
    );
    let center_out = format!("Some({})\n", format_ron_array(center));

    fs::write(&wings_path, wings_out)
        .map_err(|e| format!("Falha ao gravar plugins_wings: {e}"))?;
    fs::write(&center_path, center_out)
        .map_err(|e| format!("Falha ao gravar plugins_center: {e}"))?;
    Ok(())
}

fn read_panel_lists(dir: &Path) -> Result<(Vec<String>, Vec<String>, Vec<String>), String> {
    if !dir.exists() {
        return Err(format!(
            "Diretório do Painel COSMIC não encontrado: {}",
            dir.display()
        ));
    }
    let wings_raw = fs::read_to_string(dir.join("plugins_wings")).unwrap_or_default();
    let center_raw = fs::read_to_string(dir.join("plugins_center")).unwrap_or_default();
    let (start, end) = parse_panel_wings(&wings_raw);
    let center = parse_panel_center(&center_raw);
    Ok((start, center, end))
}

pub fn reorder_step_in_lists(
    start: &mut Vec<String>,
    center: &mut Vec<String>,
    end: &mut Vec<String>,
    applet_id: &str,
    delta: isize,
) -> bool {
    let move_in = |list: &mut Vec<String>| -> bool {
        let Some(idx) = list.iter().position(|id| id == applet_id) else {
            return false;
        };
        let target = idx as isize + delta;
        if target < 0 || (target as usize) >= list.len() {
            return false;
        }
        let item = list.remove(idx);
        list.insert(target as usize, item);
        true
    };
    move_in(start) || move_in(center) || move_in(end)
}

pub fn reorder_before_in_lists(
    start: &mut Vec<String>,
    center: &mut Vec<String>,
    end: &mut Vec<String>,
    source_id: &str,
    target_id: &str,
    target_segment: PanelSegment,
) -> bool {
    if source_id.is_empty() || source_id == target_id {
        return false;
    }
    start.retain(|id| id != source_id);
    center.retain(|id| id != source_id);
    end.retain(|id| id != source_id);

    let dest = match target_segment {
        PanelSegment::Start => start,
        PanelSegment::Center => center,
        PanelSegment::End => end,
        PanelSegment::Hidden => return true,
    };

    if !target_id.is_empty()
        && let Some(idx) = dest.iter().position(|id| id == target_id)
    {
        dest.insert(idx, source_id.to_string());
    } else {
        dest.push(source_id.to_string());
    }
    true
}

pub fn set_applet_segment_for(
    panel_target: PanelTarget,
    applet_id: &str,
    target: PanelSegment,
) -> Result<(), String> {
    let dir = cosmic_target_dir(panel_target);
    let (mut start, mut center, mut end) = read_panel_lists(&dir)?;

    start.retain(|id| id != applet_id);
    center.retain(|id| id != applet_id);
    end.retain(|id| id != applet_id);

    match target {
        PanelSegment::Start => start.push(applet_id.to_string()),
        PanelSegment::Center => center.push(applet_id.to_string()),
        PanelSegment::End => end.push(applet_id.to_string()),
        PanelSegment::Hidden => {}
    }

    write_panel_lists(&dir, &start, &center, &end)
}

pub fn move_applet_step_for(
    panel_target: PanelTarget,
    applet_id: &str,
    delta: isize,
) -> Result<(), String> {
    let dir = cosmic_target_dir(panel_target);
    let (mut start, mut center, mut end) = read_panel_lists(&dir)?;
    if reorder_step_in_lists(&mut start, &mut center, &mut end, applet_id, delta) {
        write_panel_lists(&dir, &start, &center, &end)?;
    }
    Ok(())
}

pub fn move_applet_before_for(
    panel_target: PanelTarget,
    source_id: &str,
    target_id: &str,
    target_segment: PanelSegment,
) -> Result<(), String> {
    let dir = cosmic_target_dir(panel_target);
    let (mut start, mut center, mut end) = read_panel_lists(&dir)?;
    if reorder_before_in_lists(
        &mut start,
        &mut center,
        &mut end,
        source_id,
        target_id,
        target_segment,
    ) {
        write_panel_lists(&dir, &start, &center, &end)?;
    }
    Ok(())
}

struct DesktopEntryMeta {
    name: String,
    comment: String,
    icon: String,
    is_cosmic_applet: bool,
}

fn find_icon_file(icon_name: &str) -> String {
    let trimmed = icon_name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if Path::new(trimmed).is_absolute() && Path::new(trimmed).exists() {
        return trimmed.to_string();
    }

    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    let search_roots = [
        home.join(".local/share/icons"),
        home.join(".local/share/flatpak/exports/share/icons"),
        PathBuf::from("/usr/share/icons/Cosmic"),
        PathBuf::from("/usr/share/icons/hicolor"),
        PathBuf::from("/usr/share/pixmaps"),
        PathBuf::from("/var/lib/flatpak/exports/share/icons"),
    ];

    for root in &search_roots {
        if !root.exists() {
            continue;
        }
        for ext in ["svg", "png"] {
            let fname = format!("{trimmed}.{ext}");
            for sub in [
                "",
                "hicolor/scalable/apps",
                "hicolor/48x48/apps",
                "hicolor/64x64/apps",
                "hicolor/128x128/apps",
                "hicolor/256x256/apps",
                "scalable/apps",
                "48x48/apps",
                "64x64/apps",
                "128x128/apps",
                "256x256/apps",
                "24x24/apps",
                "scalable/status",
                "apps/scalable",
            ] {
                let p = if sub.is_empty() {
                    root.join(&fname)
                } else {
                    root.join(sub).join(&fname)
                };
                if p.is_file() {
                    return p.to_string_lossy().to_string();
                }
            }
        }
    }

    trimmed.to_string()
}

fn parse_desktop_file(path: &Path) -> Option<DesktopEntryMeta> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_desktop_entry = false;
    let mut name_default = String::new();
    let mut name_pt = String::new();
    let mut name_pt_br = String::new();
    let mut comment_default = String::new();
    let mut comment_pt = String::new();
    let mut comment_pt_br = String::new();
    let mut icon = String::new();
    let mut is_cosmic_applet = false;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_desktop_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry || trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "Name" => name_default = val.to_string(),
            "Name[pt]" => name_pt = val.to_string(),
            "Name[pt_BR]" => name_pt_br = val.to_string(),
            "Comment" => comment_default = val.to_string(),
            "Comment[pt]" => comment_pt = val.to_string(),
            "Comment[pt_BR]" => comment_pt_br = val.to_string(),
            "Icon" => icon = val.to_string(),
            "X-CosmicApplet" => is_cosmic_applet = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    let name = if !name_pt_br.is_empty() {
        name_pt_br
    } else if !name_pt.is_empty() {
        name_pt
    } else {
        name_default
    };
    if name.is_empty() {
        return None;
    }

    let comment = if !comment_pt_br.is_empty() {
        comment_pt_br
    } else if !comment_pt.is_empty() {
        comment_pt
    } else {
        comment_default
    };

    Some(DesktopEntryMeta {
        name,
        comment,
        icon,
        is_cosmic_applet,
    })
}

fn load_desktop_applets() -> HashMap<String, DesktopEntryMeta> {
    let mut map = HashMap::new();
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    let dirs_to_scan = [
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        home.join(".local/share/applications"),
        home.join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];

    for dir in dirs_to_scan {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "desktop")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && let Some(mut meta) = parse_desktop_file(&p)
                && (meta.is_cosmic_applet
                    || stem.contains("CosmicApplet")
                    || stem.contains("CosmicPanel")
                    || stem.contains("YapCap"))
            {
                meta.icon = find_icon_file(&meta.icon);
                map.insert(stem.to_string(), meta);
            }
        }
    }
    map
}

fn extract_gdbus_str_prop(output: &str, key: &str) -> String {
    let needle = format!("'{key}': <'");
    if let Some(after) = output.split(&needle).nth(1)
        && let Some(val) = after.split("'>").next()
    {
        return val.to_string();
    }
    String::new()
}

fn map_sni_unit(id: &str, title: &str) -> Option<String> {
    let k = format!("{} {}", id.to_ascii_lowercase(), title.to_ascii_lowercase());
    if k.contains("espanso") {
        Some("espanso-indicator.service".to_string())
    } else if k.contains("gdrive") || k.contains("google drive") {
        Some("gdrive-indicator.service".to_string())
    } else if k.contains("onedrive-pessoal") || k.contains("onedrive pessoal") {
        Some("onedrive-pessoal-indicator.service".to_string())
    } else if k.contains("onedrive") {
        Some("onedrive-indicator.service".to_string())
    } else if k.contains("mega") {
        Some("mega-indicator.service".to_string())
    } else {
        None
    }
}

fn load_all_desktop_icons() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    let dirs_to_scan = [
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        home.join(".local/share/applications"),
        home.join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];

    for dir in dirs_to_scan {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|e| e == "desktop")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && let Some(meta) = parse_desktop_file(&p)
                && !meta.icon.is_empty()
            {
                let resolved = find_icon_file(&meta.icon);
                if Path::new(&resolved).is_file() {
                    map.entry(stem.to_ascii_lowercase())
                        .or_insert_with(|| resolved.clone());
                    if let Some(last) = stem.rsplit('.').next() {
                        map.entry(last.to_ascii_lowercase())
                            .or_insert_with(|| resolved.clone());
                    }
                    map.entry(meta.name.to_ascii_lowercase())
                        .or_insert_with(|| resolved.clone());
                }
            }
        }
    }
    map
}

pub fn fallback_sni_icon_with_map(
    id: &str,
    title: &str,
    raw_icon: &str,
    desktop_icons: &HashMap<String, String>,
) -> String {
    if !raw_icon.trim().is_empty() {
        let resolved = find_icon_file(raw_icon);
        if Path::new(&resolved).is_file() {
            return resolved;
        }
    }
    let key = format!("{} {}", id.to_ascii_lowercase(), title.to_ascii_lowercase());
    let candidate = if key.contains("zapzap") || key.contains("whatsapp") {
        "com.rtosta.zapzap"
    } else if key.contains("rustdesk") {
        "rustdesk"
    } else if key.contains("copyq") {
        "copyq"
    } else if key.contains("openrgb") {
        "org.openrgb.OpenRGB"
    } else if key.contains("nextcloud") {
        "com.nextcloud.desktopclient.nextcloud"
    } else if key.contains("sunshine") {
        "dev.lizardbyte.app.Sunshine"
    } else if key.contains("artcraft") {
        "ai.storyteller.artcraft-launcher"
    } else if key.contains("kando") {
        "kando"
    } else if key.contains("kde connect") || key.contains("kdeconnect") {
        "kdeconnect"
    } else if key.contains("remmina") {
        "org.remmina.Remmina"
    } else if key.contains("discord") {
        "discord"
    } else if key.contains("telegram") {
        "org.telegram.desktop"
    } else if key.contains("steam") {
        "steam"
    } else if key.contains("spotify") {
        "spotify"
    } else if key.contains("obsidian") {
        "md.obsidian.Obsidian"
    } else {
        ""
    };
    if !candidate.is_empty() {
        let resolved = find_icon_file(candidate);
        if Path::new(&resolved).is_file() {
            return resolved;
        }
    }

    // Dynamic lookup in installed .desktop files
    for probe in [id.to_ascii_lowercase(), title.to_ascii_lowercase()] {
        let p = probe.trim();
        if !p.is_empty()
            && let Some(found) = desktop_icons.get(p)
        {
            return found.clone();
        }
        for token in p.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.') {
            if token.len() >= 3
                && let Some(found) = desktop_icons.get(token)
            {
                return found.clone();
            }
        }
    }

    if !raw_icon.trim().is_empty() {
        return raw_icon.trim().to_string();
    }
    "application-x-executable-symbolic".to_string()
}

async fn probe_tray_items() -> Vec<TrayItemInfo> {
    let Ok(Ok(out)) = tokio::time::timeout(
        Duration::from_secs(2),
        Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.kde.StatusNotifierWatcher",
                "--object-path",
                "/StatusNotifierWatcher",
                "--method",
                "org.freedesktop.DBus.Properties.Get",
                "org.kde.StatusNotifierWatcher",
                "RegisteredStatusNotifierItems",
            ])
            .output(),
    )
    .await
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let mut targets = Vec::new();
    for part in raw.split('\'') {
        let s = part.trim();
        if s.starts_with(':') || s.starts_with("org.") || s.starts_with("com.") {
            let (bus, path) = if let Some((b, p)) = s.split_once('/') {
                (b.to_string(), format!("/{p}"))
            } else {
                (s.to_string(), "/StatusNotifierItem".to_string())
            };
            targets.push((bus, path));
        }
    }

    let desktop_icons = std::sync::Arc::new(load_all_desktop_icons());
    let mut futs = Vec::with_capacity(targets.len());
    for (bus, path) in targets {
        let icons_ref = std::sync::Arc::clone(&desktop_icons);
        futs.push(async move {
            let Ok(Ok(prop_out)) = tokio::time::timeout(
                Duration::from_secs(1),
                Command::new("gdbus")
                    .args([
                        "call",
                        "--session",
                        "--dest",
                        &bus,
                        "--object-path",
                        &path,
                        "--method",
                        "org.freedesktop.DBus.Properties.GetAll",
                        "org.kde.StatusNotifierItem",
                    ])
                    .output(),
            )
            .await
            else {
                return None;
            };
            if !prop_out.status.success() {
                return None;
            }
            let text = String::from_utf8_lossy(&prop_out.stdout);
            let id = extract_gdbus_str_prop(&text, "Id");
            let mut title = extract_gdbus_str_prop(&text, "Title");
            if title.is_empty() {
                title = if id.is_empty() { bus.clone() } else { id.clone() };
            }
            let raw_icon = extract_gdbus_str_prop(&text, "IconName");
            let icon = fallback_sni_icon_with_map(&id, &title, &raw_icon, &icons_ref);
            let status = extract_gdbus_str_prop(&text, "Status");
            let systemd_unit = map_sni_unit(&id, &title);
            Some(TrayItemInfo {
                bus_name: bus,
                object_path: path,
                id,
                title,
                icon,
                status: if status.is_empty() { "Active".to_string() } else { status },
                systemd_unit,
                pinned: false,
            })
        });
    }

    futures::future::join_all(futs)
        .await
        .into_iter()
        .flatten()
        .collect()
}

async fn probe_managed_indicators() -> Vec<ManagedIndicatorInfo> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/home"));
    let specs = vec![
        (
            "espanso-indicator.service",
            "Espanso (Snippets)",
            "/usr/share/pixmaps/espanso.png".to_string(),
        ),
        (
            "gdrive-indicator.service",
            "Google Drive Pessoal",
            home.join(".local/share/icons/hicolor/48x48/apps/google-drive.png")
                .to_string_lossy()
                .to_string(),
        ),
        (
            "onedrive-pessoal-indicator.service",
            "OneDrive Pessoal",
            home.join(".local/share/icons/hicolor/48x48/apps/onedrive-pessoal.png")
                .to_string_lossy()
                .to_string(),
        ),
        (
            "mega-indicator.service",
            "MEGA Pessoal",
            home.join(".local/share/icons/hicolor/48x48/apps/mega.png")
                .to_string_lossy()
                .to_string(),
        ),
        (
            "onedrive-indicator.service",
            "OneDrive MPMS",
            home.join(".local/share/icons/hicolor/48x48/apps/onedrive.png")
                .to_string_lossy()
                .to_string(),
        ),
    ];

    let mut out = Vec::with_capacity(specs.len());
    for (unit, label, icon_path) in specs {
        let active = tokio::time::timeout(
            Duration::from_secs(1),
            Command::new("systemctl")
                .args(["--user", "is-active", unit])
                .output(),
        )
        .await
        .is_ok_and(|r| r.is_ok_and(|o| o.status.success()));

        out.push(ManagedIndicatorInfo {
            unit: unit.to_string(),
            label: label.to_string(),
            icon: find_icon_file(&icon_path),
            active,
        });
    }
    out
}

fn probe_applets_for(
    target: PanelTarget,
    base_desktop_map: &HashMap<String, DesktopEntryMeta>,
) -> Vec<PanelAppletInfo> {
    let dir = cosmic_target_dir(target);
    let wings_raw = fs::read_to_string(dir.join("plugins_wings")).unwrap_or_default();
    let center_raw = fs::read_to_string(dir.join("plugins_center")).unwrap_or_default();

    let (start_ids, end_ids) = parse_panel_wings(&wings_raw);
    let center_ids = parse_panel_center(&center_raw);

    let mut seen = std::collections::HashSet::new();
    let mut applets = Vec::new();

    let mut push_id = |id: &str, seg: PanelSegment| {
        seen.insert(id.to_string());
        if let Some(meta) = base_desktop_map.get(id) {
            applets.push(PanelAppletInfo {
                id: id.to_string(),
                name: meta.name.clone(),
                comment: meta.comment.clone(),
                icon: meta.icon.clone(),
                segment: seg,
            });
        } else {
            applets.push(PanelAppletInfo {
                id: id.to_string(),
                name: id.rsplit('.').next().unwrap_or(id).to_string(),
                comment: id.to_string(),
                icon: find_icon_file(id),
                segment: seg,
            });
        }
    };

    for id in &start_ids {
        push_id(id, PanelSegment::Start);
    }
    for id in &center_ids {
        push_id(id, PanelSegment::Center);
    }
    for id in &end_ids {
        push_id(id, PanelSegment::End);
    }

    let mut hidden: Vec<(&String, &DesktopEntryMeta)> = base_desktop_map
        .iter()
        .filter(|(id, _)| !seen.contains(id.as_str()))
        .collect();
    hidden.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    for (id, meta) in hidden {
        if id == "com.system76.CosmicSettings.Panel" {
            continue;
        }
        applets.push(PanelAppletInfo {
            id: id.clone(),
            name: meta.name.clone(),
            comment: meta.comment.clone(),
            icon: meta.icon.clone(),
            segment: PanelSegment::Hidden,
        });
    }
    applets
}

pub async fn probe_panel_and_tray() -> PanelAndTrayInfo {
    let desktop_map = load_desktop_applets();
    let applets = probe_applets_for(PanelTarget::Panel, &desktop_map);
    let dock_applets = probe_applets_for(PanelTarget::Dock, &desktop_map);

    let (mut tray_items, managed_indicators) =
        tokio::join!(probe_tray_items(), probe_managed_indicators());

    let sh_dir = status_hub_config_dir();
    let status_hub_active = sh_dir.exists()
        || applets.iter().any(|a| {
            a.id == "io.github.marcelogomes90.cosmic-ext-applet-status-hub"
                && a.segment != PanelSegment::Hidden
        });
    if sh_dir.exists() {
        let order_ids =
            parse_status_hub_keys(&fs::read_to_string(sh_dir.join("order")).unwrap_or_default());
        let pinned_ids =
            parse_status_hub_keys(&fs::read_to_string(sh_dir.join("pinned")).unwrap_or_default());
        for item in &mut tray_items {
            item.pinned = pinned_ids.iter().any(|p| p == &item.id);
        }
        tray_items.sort_by_key(|item| {
            order_ids
                .iter()
                .position(|o| o == &item.id)
                .unwrap_or(usize::MAX)
        });
    }

    PanelAndTrayInfo {
        applets,
        dock_applets,
        tray_items,
        managed_indicators,
        status_hub_active,
    }
}
