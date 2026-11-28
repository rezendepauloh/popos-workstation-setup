use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub const MAX_LOG_FILE_BYTES: u64 = 3 * 1024 * 1024; // 3 MB

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubExecutionRecord {
    pub timestamp: String,
    pub label: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestRunMetrics {
    pub suite_key: String,
    pub label: String,
    pub timestamp: String,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    pub succeeded: bool,
}

impl TestRunMetrics {
    pub fn total(&self) -> usize {
        self.passed + self.failed + self.ignored
    }

    pub fn pass_rate_percent(&self) -> f32 {
        let active = self.passed + self.failed;
        if active == 0 {
            if self.succeeded { 100.0 } else { 0.0 }
        } else {
            (self.passed as f32 / active as f32) * 100.0
        }
    }
}

pub fn classify_test_suite_key(label: &str) -> Option<&'static str> {
    let l = label.to_ascii_lowercase();
    if l.contains("cargo test") || l.contains("suíte rust") || l.contains("suite rust") {
        Some("hub_rust")
    } else if l.contains("sandbox") && l.contains("docker") {
        Some("popos_docker")
    } else if l.contains("homelab") && (l.contains("--unit") || l.contains("unitário") || l.contains("unitario")) {
        Some("homelab_unit")
    } else if l.contains("homelab") && (l.contains("--integration") || l.contains("integração") || l.contains("integracao")) {
        Some("homelab_integration")
    } else if l.contains("homelab") && (l.contains("teste") || l.contains("suíte") || l.contains("suite")) {
        Some("homelab_full")
    } else if (l.contains("pop!_os") || l.contains("popos")) && (l.contains("teste") || l.contains("suíte") || l.contains("suite")) {
        Some("popos_full")
    } else {
        None
    }
}

fn extract_after_key(line: &str, key: &str) -> Option<usize> {
    let idx = line.find(key)?;
    let after_key = &line[idx + key.len()..];
    let (_, rhs) = after_key.split_once(':')?;
    rhs.trim().split_whitespace().next()?.parse::<usize>().ok()
}

pub fn parse_test_execution_metrics(rec: &HubExecutionRecord) -> Option<TestRunMetrics> {
    let suite_key = classify_test_suite_key(&rec.label)?;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut errors = 0usize;
    let mut ignored = 0usize;
    let mut parsed_structured = false;

    for line in rec.body.lines() {
        let t = line.trim();

        // Ignora linhas intermediárias por sub-suíte ("⏱ Tempo: 99.6ms | Rodados: 10 | Falhas: 0 | Erros: 0")
        if t.contains("Rodados:") && t.contains("Tempo:") {
            continue;
        }

        // Formato Homelab: "Total: 17 | Passou: 17 | Falhas: 0 | Erros: 0 | Pulados: 0"
        if t.contains("Passou:") && t.contains("Falhas:") {
            if let Some(v) = extract_after_key(t, "Passou") {
                passed = v;
                parsed_structured = true;
            }
            if let Some(v) = extract_after_key(t, "Falhas") {
                failed = v;
                parsed_structured = true;
            }
            if let Some(v) = extract_after_key(t, "Erros") {
                errors = v;
                parsed_structured = true;
            }
            if let Some(v) = extract_after_key(t, "Pulados").or_else(|| extract_after_key(t, "Ignorados")) {
                ignored = v;
            }
            continue;
        }

        // Formato Pop!_OS: "• Sucesso Total : 44", "• Falhas : 0", "• Erros : 0", "• Ignorados : 0"
        if t.contains("Sucesso Total") {
            if let Some(v) = extract_after_key(t, "Sucesso Total") {
                passed = v;
                parsed_structured = true;
            }
        } else if t.contains("Falhas") && t.contains(':') {
            if let Some(v) = extract_after_key(t, "Falhas") {
                failed = v;
                parsed_structured = true;
            }
        } else if t.contains("Erros") && t.contains(':') && !t.contains("Quedas") {
            if let Some(v) = extract_after_key(t, "Erros") {
                errors = v;
                parsed_structured = true;
            }
        } else if t.contains("Ignorados") && t.contains(':') {
            if let Some(v) = extract_after_key(t, "Ignorados") {
                ignored = v;
                parsed_structured = true;
            }
        } else if t.starts_with("test result:") {
            // Rust cargo test: "test result: ok. 16 passed; 0 failed; 0 ignored; ..."
            for part in t.split(';') {
                let words: Vec<&str> = part.split_whitespace().collect();
                if words.len() >= 2 {
                    let last = *words.last().unwrap_or(&"");
                    let prev = words[words.len() - 2];
                    if let Ok(n) = prev.parse::<usize>() {
                        match last {
                            "passed" => {
                                passed += n;
                                parsed_structured = true;
                            }
                            "failed" => {
                                failed += n;
                                parsed_structured = true;
                            }
                            "ignored" => {
                                ignored += n;
                                parsed_structured = true;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    let total_failed = failed + errors;

    if !parsed_structured {
        for line in rec.body.lines() {
            if line.contains("✔ PASS") || line.contains(" ... ok") {
                passed += 1;
            } else if line.contains("✖ FAIL") || line.contains(" ... FAILED") || line.contains("ERROR:") {
                failed += 1;
            }
        }
    }
    let final_failed = if parsed_structured { total_failed } else { failed };

    let has_nonzero_exit = rec.body.contains("FINALIZADO (código ")
        || rec.body.contains("FALHOU")
        || final_failed > 0;
    let succeeded = !has_nonzero_exit
        && (passed > 0
            || rec.body.contains("FINALIZADO (0)")
            || rec.body.contains("100% DE SUCESSO")
            || rec.body.contains("Todos os testes passaram"));

    let mut final_passed = passed;
    let mut final_fail_out = final_failed;
    if final_passed == 0 && final_fail_out == 0 {
        if succeeded {
            final_passed = 1;
        } else if has_nonzero_exit {
            final_fail_out = 1;
        }
    }

    Some(TestRunMetrics {
        suite_key: suite_key.to_string(),
        label: rec.label.clone(),
        timestamp: rec.timestamp.clone(),
        passed: final_passed,
        failed: final_fail_out,
        ignored,
        succeeded,
    })
}

/// Parses `=== [timestamp] EXEC: label ===` blocks from `workstation-hub.log` (newest first).
pub fn parse_hub_executions(logs_dir: &Path) -> Vec<HubExecutionRecord> {
    let active = logs_dir.join("workstation-hub.log");
    let Ok(content) = fs::read_to_string(&active) else {
        return Vec::new();
    };

    let mut records = Vec::new();
    let mut current_ts = String::new();
    let mut current_label = String::new();
    let mut current_lines: Vec<&str> = Vec::new();

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("=== [")
            && let Some((ts, after_ts)) = rest.split_once("] EXEC: ")
            && let Some(label) = after_ts.strip_suffix(" ===")
        {
            if !current_label.is_empty() {
                records.push(HubExecutionRecord {
                    timestamp: std::mem::take(&mut current_ts),
                    label: std::mem::take(&mut current_label),
                    body: current_lines.join("\n").trim().to_string(),
                });
                current_lines.clear();
            }
            current_ts = ts.to_string();
            current_label = label.to_string();
            continue;
        }
        if !current_label.is_empty() {
            current_lines.push(line);
        }
    }

    if !current_label.is_empty() {
        records.push(HubExecutionRecord {
            timestamp: current_ts,
            label: current_label,
            body: current_lines.join("\n").trim().to_string(),
        });
    }

    records.reverse();
    records
}

pub fn delete_hub_execution(
    logs_dir: &Path,
    target_timestamp: &str,
    target_label: &str,
) -> Result<(), String> {
    let target_header = format!("=== [{target_timestamp}] EXEC: {target_label} ===");
    for fname in [
        "workstation-hub.log",
        "workstation-hub.log.1",
        "workstation-hub.log.2",
    ] {
        let p = logs_dir.join(fname);
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        let mut out = String::with_capacity(raw.len());
        let mut skipping = false;
        let mut changed = false;
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("=== [") && trimmed.contains("] EXEC: ") && trimmed.ends_with(" ===") {
                if trimmed == target_header && !changed {
                    skipping = true;
                    changed = true;
                    continue;
                }
                skipping = false;
            }
            if !skipping {
                out.push_str(line);
                out.push('\n');
            }
        }
        if changed {
            fs::write(&p, out).map_err(|e| format!("Falha ao atualizar {}: {e}", p.display()))?;
            return Ok(());
        }
    }
    Ok(())
}

pub fn clear_hub_executions(logs_dir: &Path) -> Result<(), String> {
    for fname in [
        "workstation-hub.log",
        "workstation-hub.log.1",
        "workstation-hub.log.2",
    ] {
        let p = logs_dir.join(fname);
        if p.exists() {
            fs::remove_file(&p)
                .map_err(|e| format!("Falha ao remover {}: {e}", p.display()))?;
        }
    }
    Ok(())
}

pub fn append_rotated_log(logs_dir: &Path, label: &str, content: &str) -> Result<(), String> {
    append_rotated_log_with_limit(logs_dir, label, content, MAX_LOG_FILE_BYTES)
}

pub fn append_rotated_log_with_limit(
    logs_dir: &Path,
    label: &str,
    content: &str,
    max_bytes: u64,
) -> Result<(), String> {
    fs::create_dir_all(logs_dir)
        .map_err(|e| format!("Erro ao criar diretório de logs {}: {e}", logs_dir.display()))?;

    let active = logs_dir.join("workstation-hub.log");
    let rot1 = logs_dir.join("workstation-hub.1.log");
    let rot2 = logs_dir.join("workstation-hub.2.log");

    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    let block = format!("=== [{ts}] EXEC: {label} ===\n{content}\n\n");

    let current_size = fs::metadata(&active).map(|m| m.len()).unwrap_or(0);
    if current_size > 0 && current_size + block.len() as u64 > max_bytes {
        if rot2.exists() {
            let _ = fs::remove_file(&rot2);
        }
        if rot1.exists() {
            let _ = fs::rename(&rot1, &rot2);
        }
        let _ = fs::rename(&active, &rot1);
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&active)
        .map_err(|e| format!("Erro ao abrir {}: {e}", active.display()))?;
    file.write_all(block.as_bytes())
        .map_err(|e| format!("Erro ao gravar log: {e}"))?;
    Ok(())
}
