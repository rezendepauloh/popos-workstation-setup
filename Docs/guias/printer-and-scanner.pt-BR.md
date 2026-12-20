# Impressora e Scanner (Epson EcoTank L4360 & Workstation Hub)

**Idioma:** [English](printer-and-scanner.md) | Português (Brasil)

<!-- doc-ref: workstation-hub/src/services/printer_service.rs -->
<!-- doc-ref: workstation-hub/src/views/printer.rs -->

Este guia documenta como funcionam a impressão em rede, o scanner e o monitoramento nativo de níveis de tinta via IPP no Pop!_OS 24.04 LTS (COSMIC) e na aba **Impressora** do **Workstation Hub**.

## 1. Configuração Driverless no Pop!_OS

Multifuncionais modernas como a **Epson EcoTank L4360 Series** funcionam nativamente no Linux sem precisar instalar pacotes `.deb` proprietários:

- **Impressão (CUPS / IPP Everywhere):** Detectada automaticamente pelo `cups-browsed` (`implicitclass://EPSON_L4360_Series/`), com `printer-driver-escpr` disponível como fallback.
- **Scanner (SANE / eSCL):** Detectado automaticamente via `sane-airscan` (`airscan`), `escl` e `epson2`. Use o **Document Scanner** (`simple-scan`) para digitalizar.
- **Definir como impressora padrão:**
  ```bash
  lpoptions -d EPSON_L4360_Series
  ```

## 2. Workstation Hub — Aba Impressora

A aba nativa COSMIC **Impressora** (`workstation-hub/src/views/printer.rs`) consome os dados coletados por `workstation-hub/src/services/printer_service.rs`:

- **Níveis de Tinta via IPP:** Consulta `ipptool -tv <ipp_uri> /usr/share/cups/ipptool/get-printer-attributes.test` para exibir `marker-names`, `marker-colors`, `marker-levels` e `marker-low-levels` com barras coloridas reais e alerta de tinta baixa.
- **Fila de Impressão:** Lista os trabalhos ativos no CUPS (`lpstat -o`) com botão para cancelar (`cancel <job_id>`).
- **Scanner:** Lista os dispositivos SANE detectados (`scanimage -L`) e oferece atalho para abrir o **Document Scanner** (`simple-scan`).
- **Ações Rápidas:** Atualizar status, definir como impressora padrão (`lpoptions -d`), imprimir página de teste do CUPS (`lp -d <queue> /usr/share/cups/data/testprint`), abrir o painel web da impressora ou abrir o CUPS (`http://localhost:631`).

## 3. Variáveis de Ambiente (`.env`)

Todas as variáveis da impressora são opcionais (há autodetecção quando vazias) e ficam no `.env` (mockadas no `.env.example`):

| Variável | Descrição |
| :--- | :--- |
| `PRINTER_LABEL` | Nome de exibição mostrado na aba Impressora do Workstation Hub. |
| `PRINTER_QUEUE` | Nome da fila CUPS (ex.: `EPSON_L4360_Series`). |
| `PRINTER_HOST` | IP local ou hostname da impressora na rede LAN. |
| `PRINTER_IPP_URI` | URI IPP completa para leitura de níveis de tinta (padrão: `ipp://<host>:631/ipp/print`). |
