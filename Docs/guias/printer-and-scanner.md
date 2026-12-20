# Printer & Scanner (Epson EcoTank L4360 & Workstation Hub)

**Language:** English | [Português (Brasil)](printer-and-scanner.pt-BR.md)

<!-- doc-ref: workstation-hub/src/services/printer_service.rs -->
<!-- doc-ref: workstation-hub/src/views/printer.rs -->

This guide documents how network printing, scanning, and native IPP ink-level monitoring work on Pop!_OS 24.04 LTS (COSMIC) and inside the **Workstation Hub** (`Impressora` tab).

## 1. Driverless Setup on Pop!_OS

Modern multifunction printers such as the **Epson EcoTank L4360 Series** work out of the box on Linux without proprietary `.deb` drivers:

- **Printing (CUPS / IPP Everywhere):** Automatically discovered by `cups-browsed` (`implicitclass://EPSON_L4360_Series/`), with `printer-driver-escpr` available as a fallback.
- **Scanning (SANE / eSCL):** Automatically detected via `sane-airscan` (`airscan`), `escl`, and `epson2`. Use **Document Scanner** (`simple-scan`) for graphical scanning.
- **Set as default printer:**
  ```bash
  lpoptions -d EPSON_L4360_Series
  ```

## 2. Workstation Hub — Printer Tab

The native COSMIC **Printer** tab (`workstation-hub/src/views/printer.rs`) reads data from `workstation-hub/src/services/printer_service.rs`:

- **Ink Levels via IPP:** Queries `ipptool -tv <ipp_uri> /usr/share/cups/ipptool/get-printer-attributes.test` to display `marker-names`, `marker-colors`, `marker-levels`, and `marker-low-levels` with color-coded bars and low-ink alerts.
- **Print Queue:** Lists active CUPS jobs (`lpstat -o`) with a one-click cancel button (`cancel <job_id>`).
- **Scanner:** Lists SANE devices (`scanimage -L`) and launches **Document Scanner** (`simple-scan`).
- **Quick Actions:** Refresh status, set default printer (`lpoptions -d`), print a CUPS test page (`lp -d <queue> /usr/share/cups/data/testprint`), open the printer web panel, or open CUPS (`http://localhost:631`).

## 3. Environment Variables (`.env`)

All printer-specific settings are optional (auto-detection is used when empty) and live in `.env` (mocked in `.env.example`):

| Variable | Description |
| :--- | :--- |
| `PRINTER_LABEL` | Display name shown in the Workstation Hub Printer tab. |
| `PRINTER_QUEUE` | CUPS queue name (e.g., `EPSON_L4360_Series`). |
| `PRINTER_HOST` | Local IP or hostname of the printer on the LAN. |
| `PRINTER_IPP_URI` | Full IPP URI for ink-level polling (defaults to `ipp://<host>:631/ipp/print`). |
