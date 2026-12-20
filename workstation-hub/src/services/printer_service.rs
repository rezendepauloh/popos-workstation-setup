use std::collections::BTreeMap;
use std::process::Command;

/// Configuração opcional da impressora vinda do `.env`.
#[derive(Debug, Clone, Default)]
pub struct PrinterConfig {
    pub label: Option<String>,
    pub queue: Option<String>,
    pub host: Option<String>,
    pub ipp_uri: Option<String>,
}

impl PrinterConfig {
    pub fn from_env_map(env: &BTreeMap<String, String>) -> Self {
        let non_empty = |key: &str| {
            env.get(key)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        Self {
            label: non_empty("PRINTER_LABEL"),
            queue: non_empty("PRINTER_QUEUE"),
            host: non_empty("PRINTER_HOST"),
            ipp_uri: non_empty("PRINTER_IPP_URI"),
        }
    }
}

/// Nível de um suprimento/tanque de tinta reportado via IPP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InkSupply {
    pub name: String,
    pub color_hex: String,
    pub level: u8,
    pub low_level: u8,
}

impl InkSupply {
    pub fn is_low(&self) -> bool {
        self.level <= self.low_level
    }
}

/// Trabalho ativo na fila de impressão CUPS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintJob {
    pub id: String,
    pub user: String,
    pub size: String,
    pub raw: String,
}

/// Dispositivo de digitalização detectado pelo SANE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannerDevice {
    pub uri: String,
    pub description: String,
}

/// Estado consolidado da impressora e scanner para exibição na aba Impressora.
#[derive(Debug, Clone, Default)]
pub struct PrinterSnapshot {
    pub queue_name: Option<String>,
    pub display_name: String,
    pub model: Option<String>,
    pub host: Option<String>,
    pub ipp_uri: Option<String>,
    pub is_default: bool,
    pub state: String,
    pub state_reasons: Vec<String>,
    pub accepting_jobs: Option<bool>,
    pub ink_supplies: Vec<InkSupply>,
    pub jobs: Vec<PrintJob>,
    pub scanners: Vec<ScannerDevice>,
    pub collected_at: String,
    pub error: Option<String>,
}

/// Converte uma cor hexadecimal `#RRGGBB` em RGB `(r, g, b)`.
pub fn parse_hex_color(hex: &str) -> (u8, u8, u8) {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() == 6 {
        let r = u8::from_str_radix(&cleaned[0..2], 16).unwrap_or(120);
        let g = u8::from_str_radix(&cleaned[2..4], 16).unwrap_or(120);
        let b = u8::from_str_radix(&cleaned[4..6], 16).unwrap_or(120);
        (r, g, b)
    } else {
        (120, 120, 120)
    }
}

/// Extrai a fila padrão a partir da saída de `lpstat -d`.
pub fn parse_lpstat_default(output: &str) -> Option<String> {
    for line in output.lines() {
        if let Some((_, rhs)) = line.split_once(':') {
            let trimmed = rhs.trim();
            if !trimmed.is_empty()
                && !trimmed.eq_ignore_ascii_case("no system default destination")
                && !trimmed.to_lowercase().contains("nenhum destino")
            {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Extrai o nome da primeira fila encontrada em `lpstat -p`.
pub fn parse_lpstat_first_queue(output: &str) -> Option<String> {
    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && (parts[0] == "printer" || parts[0] == "impressora") {
            return Some(parts[1].to_string());
        }
    }
    None
}

/// Extrai trabalhos ativos da saída de `lpstat -o`.
pub fn parse_lpstat_jobs(output: &str) -> Vec<PrintJob> {
    output
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.is_empty() {
                return None;
            }
            Some(PrintJob {
                id: parts[0].to_string(),
                user: parts.get(1).copied().unwrap_or("-").to_string(),
                size: parts.get(2).copied().unwrap_or("-").to_string(),
                raw: trimmed.to_string(),
            })
        })
        .collect()
}

/// Extrai dispositivos SANE da saída de `scanimage -L`.
pub fn parse_scanimage_devices(output: &str) -> Vec<ScannerDevice> {
    let mut devices = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(start) = trimmed.find('`') {
            if let Some(end_rel) = trimmed[start + 1..].find('\'') {
                let uri = trimmed[start + 1..start + 1 + end_rel].to_string();
                let desc = trimmed[start + 1 + end_rel + 1..]
                    .trim()
                    .trim_start_matches("is a")
                    .trim()
                    .to_string();
                devices.push(ScannerDevice {
                    uri,
                    description: if desc.is_empty() {
                        "Scanner".to_string()
                    } else {
                        desc
                    },
                });
            }
        }
    }
    devices
}

/// Tenta extrair um IPv4 da lista de scanners detectados pelo SANE.
pub fn extract_host_from_scanners(scanners: &[ScannerDevice]) -> Option<String> {
    for dev in scanners {
        for text in [&dev.description, &dev.uri] {
            if let Some(idx) = text.find("ip=") {
                let rest = &text[idx + 3..];
                let candidate = rest.split([',', ' ', '&']).next().unwrap_or("").trim();
                if !candidate.is_empty() {
                    return Some(candidate.to_string());
                }
            }
            if let Some(idx) = text.find("net:") {
                let rest = &text[idx + 4..];
                let candidate = rest.split([':', '/', ' ']).next().unwrap_or("").trim();
                if !candidate.is_empty() {
                    return Some(candidate.to_string());
                }
            }
            if let Some(idx) = text.find("://") {
                let rest = &text[idx + 3..];
                let candidate = rest.split([':', '/', ' ']).next().unwrap_or("").trim();
                if !candidate.is_empty() {
                    return Some(candidate.to_string());
                }
            }
        }
    }
    None
}

/// Atributos IPP parseados a partir da saída de `ipptool -tv`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct IppAttributes {
    pub model: Option<String>,
    pub state: Option<String>,
    pub state_reasons: Vec<String>,
    pub accepting_jobs: Option<bool>,
    pub ink_supplies: Vec<InkSupply>,
}

/// Faz o parse da saída textual de `ipptool -tv <uri> get-printer-attributes.test`.
pub fn parse_ipptool_attributes(output: &str) -> IppAttributes {
    let mut attrs = IppAttributes::default();
    let mut names: Vec<String> = Vec::new();
    let mut colors: Vec<String> = Vec::new();
    let mut levels: Vec<u8> = Vec::new();
    let mut low_levels: Vec<u8> = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        let Some((lhs, rhs)) = trimmed.split_once('=') else {
            continue;
        };
        let key = lhs.split_whitespace().next().unwrap_or("");
        let val = rhs.trim();

        match key {
            "printer-make-and-model" | "printer-info" => {
                if attrs.model.is_none() && !val.is_empty() {
                    attrs.model = Some(val.to_string());
                }
            }
            "printer-state" => {
                if !val.is_empty() {
                    attrs.state = Some(val.to_string());
                }
            }
            "printer-state-reasons" => {
                attrs.state_reasons = val
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && s != "none")
                    .collect();
            }
            "printer-is-accepting-jobs" => {
                attrs.accepting_jobs = match val {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                };
            }
            "marker-names" => {
                names = val.split(',').map(|s| s.trim().to_string()).collect();
            }
            "marker-colors" => {
                colors = val.split(',').map(|s| s.trim().to_string()).collect();
            }
            "marker-levels" => {
                levels = val
                    .split(',')
                    .filter_map(|s| s.trim().parse::<i32>().ok())
                    .map(|v| v.clamp(0, 100) as u8)
                    .collect();
            }
            "marker-low-levels" => {
                low_levels = val
                    .split(',')
                    .filter_map(|s| s.trim().parse::<i32>().ok())
                    .map(|v| v.clamp(0, 100) as u8)
                    .collect();
            }
            _ => {}
        }
    }

    let count = levels.len().min(names.len());
    for i in 0..count {
        attrs.ink_supplies.push(InkSupply {
            name: names[i].clone(),
            color_hex: colors
                .get(i)
                .cloned()
                .unwrap_or_else(|| "#64748B".to_string()),
            level: levels[i],
            low_level: low_levels.get(i).copied().unwrap_or(15),
        });
    }

    attrs
}

fn run_cmd(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if stdout.trim().is_empty() && !stderr.trim().is_empty() {
        Some(stderr)
    } else {
        Some(stdout)
    }
}

/// Coleta o estado completo da impressora (CUPS, IPP, fila e scanner).
pub fn collect_printer_snapshot(env: &BTreeMap<String, String>) -> PrinterSnapshot {
    let cfg = PrinterConfig::from_env_map(env);
    let collected_at = chrono::Local::now().format("%H:%M:%S").to_string();

    let default_out = run_cmd("lpstat", &["-d"]).unwrap_or_default();
    let default_queue = parse_lpstat_default(&default_out);

    let printers_out = run_cmd("lpstat", &["-p"]).unwrap_or_default();
    let detected_queue = parse_lpstat_first_queue(&printers_out);

    let queue_name = cfg
        .queue
        .clone()
        .or_else(|| default_queue.clone())
        .or(detected_queue);

    let is_default = match (&queue_name, &default_queue) {
        (Some(q), Some(d)) => q == d,
        _ => false,
    };

    let jobs_out = run_cmd("lpstat", &["-o"]).unwrap_or_default();
    let jobs = parse_lpstat_jobs(&jobs_out);

    let scan_out = run_cmd("scanimage", &["-L"]).unwrap_or_default();
    let scanners = parse_scanimage_devices(&scan_out);

    let host = cfg
        .host
        .clone()
        .or_else(|| extract_host_from_scanners(&scanners));

    let ipp_uri = cfg
        .ipp_uri
        .clone()
        .or_else(|| host.as_ref().map(|h| format!("ipp://{}:631/ipp/print", h)));

    let mut snap = PrinterSnapshot {
        queue_name: queue_name.clone(),
        display_name: cfg
            .label
            .clone()
            .or_else(|| queue_name.clone())
            .unwrap_or_else(|| "Impressora".to_string()),
        model: None,
        host,
        ipp_uri: ipp_uri.clone(),
        is_default,
        state: "desconhecido".to_string(),
        state_reasons: Vec::new(),
        accepting_jobs: None,
        ink_supplies: Vec::new(),
        jobs,
        scanners,
        collected_at,
        error: None,
    };

    if let Some(uri) = ipp_uri {
        match run_cmd(
            "ipptool",
            &[
                "-tv",
                &uri,
                "/usr/share/cups/ipptool/get-printer-attributes.test",
            ],
        ) {
            Some(out) if out.contains("printer-state") || out.contains("marker-levels") => {
                let attrs = parse_ipptool_attributes(&out);
                if let Some(m) = attrs.model {
                    snap.model = Some(m);
                }
                if let Some(s) = attrs.state {
                    snap.state = s;
                }
                snap.state_reasons = attrs.state_reasons;
                snap.accepting_jobs = attrs.accepting_jobs;
                snap.ink_supplies = attrs.ink_supplies;
            }
            _ => {
                snap.error = Some("Não foi possível consultar os atributos IPP da impressora.".into());
            }
        }
    }

    snap
}

/// Define a fila informada como impressora padrão do usuário.
pub fn set_default_printer(queue: &str) -> Result<String, String> {
    let out = Command::new("lpoptions")
        .args(["-d", queue])
        .output()
        .map_err(|e| format!("Falha ao executar lpoptions: {}", e))?;
    if out.status.success() {
        Ok(format!("Impressora padrão definida para {}", queue))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Cancela um trabalho na fila CUPS.
pub fn cancel_job(job_id: &str) -> Result<String, String> {
    let out = Command::new("cancel")
        .arg(job_id)
        .output()
        .map_err(|e| format!("Falha ao executar cancel: {}", e))?;
    if out.status.success() {
        Ok(format!("Trabalho {} cancelado.", job_id))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Envia uma página de teste padrão do CUPS para a fila informada.
pub fn print_test_page(queue: &str) -> Result<String, String> {
    let out = Command::new("lp")
        .args(["-d", queue, "/usr/share/cups/data/testprint"])
        .output()
        .map_err(|e| format!("Falha ao executar lp: {}", e))?;
    if out.status.success() {
        Ok(format!("Página de teste enviada para {}.", queue))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Abre o aplicativo gráfico Document Scanner (`simple-scan`).
pub fn open_scanner() -> Result<String, String> {
    Command::new("simple-scan")
        .spawn()
        .map_err(|e| format!("Falha ao abrir simple-scan: {}", e))?;
    Ok("Document Scanner aberto.".to_string())
}
