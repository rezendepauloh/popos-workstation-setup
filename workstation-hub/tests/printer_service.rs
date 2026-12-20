use workstation_hub::services::printer_service::{
    extract_host_from_scanners, parse_hex_color, parse_ipptool_attributes, parse_lpstat_default,
    parse_lpstat_first_queue, parse_lpstat_jobs, parse_scanimage_devices,
};

#[test]
fn parses_lpstat_default_english_and_portuguese() {
    assert_eq!(parse_lpstat_default("no system default destination\n"), None);
    assert_eq!(
        parse_lpstat_default("nenhum destino padrão de sistema\n"),
        None
    );
    assert_eq!(
        parse_lpstat_default("system default destination: EPSON_L4360_Series\n"),
        Some("EPSON_L4360_Series".to_string())
    );
}

#[test]
fn parses_lpstat_first_queue() {
    let out = "impressora EPSON_L4360_Series está inativa; habilitada\n";
    assert_eq!(
        parse_lpstat_first_queue(out),
        Some("EPSON_L4360_Series".to_string())
    );
}

#[test]
fn parses_lpstat_jobs() {
    let out = "EPSON_L4360_Series-12 paulo 20480 dom 20 dez 2026\n";
    let jobs = parse_lpstat_jobs(out);
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].id, "EPSON_L4360_Series-12");
    assert_eq!(jobs[0].user, "paulo");
    assert_eq!(jobs[0].size, "20480");
}

#[test]
fn parses_ipptool_ink_levels() {
    let sample = r#"
        printer-make-and-model (textWithoutLanguage) = EPSON L4360 Series
        printer-state (enum) = idle
        printer-state-reasons (keyword) = none
        printer-is-accepting-jobs (boolean) = true
        marker-names (1setOf nameWithoutLanguage) = Black,Cyan,Magenta,Yellow
        marker-colors (1setOf nameWithoutLanguage) = #000000,#00AEEF,#ED008C,#FFF200
        marker-low-levels (1setOf integer) = 15,15,15,15
        marker-levels (1setOf integer) = 76,84,84,84
    "#;
    let attrs = parse_ipptool_attributes(sample);
    assert_eq!(attrs.model.as_deref(), Some("EPSON L4360 Series"));
    assert_eq!(attrs.state.as_deref(), Some("idle"));
    assert_eq!(attrs.accepting_jobs, Some(true));
    assert_eq!(attrs.ink_supplies.len(), 4);
    assert_eq!(attrs.ink_supplies[0].name, "Black");
    assert_eq!(attrs.ink_supplies[0].level, 76);
    assert!(!attrs.ink_supplies[0].is_low());
    assert_eq!(attrs.ink_supplies[3].color_hex, "#FFF200");
}

#[test]
fn parses_scanimage_and_extracts_host() {
    let out = "device `airscan:e0:EPSON L4360 Series' is a eSCL EPSON L4360 Series ip=192.0.2.10, fe80::1\n";
    let devs = parse_scanimage_devices(out);
    assert_eq!(devs.len(), 1);
    assert_eq!(
        extract_host_from_scanners(&devs),
        Some("192.0.2.10".to_string())
    );
}

#[test]
fn parses_hex_color_values() {
    assert_eq!(parse_hex_color("#00AEEF"), (0, 174, 239));
    assert_eq!(parse_hex_color("invalid"), (120, 120, 120));
}
