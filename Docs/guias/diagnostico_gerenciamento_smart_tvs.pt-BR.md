🌐 **Idioma / Language:** [English](diagnostico_gerenciamento_smart_tvs.md) | **Português (PT-BR)**

# 📺 Diagnóstico & Gerenciamento de Smart TVs e Projetores (CLI + Workstation Hub)

> Guia técnico completo para monitoramento, análise de aplicativos, instalação lateral (*sideload*) e manutenção preventiva de **Smart TVs Samsung (Tizen)**, **Projetor Samsung The Freestyle (Tizen)** e **Smart TV SEMP (Google TV / Android TV)** via CLI ([`util/remote-devices/tv_diagnostics.py`](../../util/remote-devices/tv_diagnostics.py)) e pela aba **📺 TVs & Diagnóstico** do [`workstation-hub`](../../workstation-hub).

---

## 🎯 1. Visão Geral da Arquitetura

Seguindo o princípio de **desacoplamento estrito (CLI ↔ GUI)** deste repositório:
- **Motor CLI standalone:** [`util/remote-devices/tv_diagnostics.py`](../../util/remote-devices/tv_diagnostics.py) — implementado com biblioteca padrão Python 3 (sem dependências externas), falando nativamente:
  - **Samsung Tizen:** REST API (`:8001/api/v2/`), WebSocket RFC6455 (controle remoto), **SDB nativo em Python (`:26101`)** para capabilities, `vd_applist`, `was_execute`, `kill`, `vd_appinstall` e `vd_appuninstall`, além de Wake-on-LAN (UDP porta 9).
  - **Google TV / Android TV (SEMP):** Google Cast Eureka (`:8008/setup/eureka_info`), sondagem de portas Android TV Remote (`:6466`/`:6467`), **ADB Wi-Fi (`:5555`)** para RAM, armazenamento `/data`, lista de apps, `am force-stop`, `pm trim-caches`, `adb install`/`uninstall` e `input keyevent`, além de Wake-on-LAN.
- **Interface Gráfica COSMIC:** aba **📺 TVs & Diagnóstico** ([`views/tvs.rs`](../../workstation-hub/src/views/tvs.rs) + [`services/tv_diag_service.rs`](../../workstation-hub/src/services/tv_diag_service.rs)), que consome a saída `--json` do utilitário CLI e renderiza:
  - Visão geral das 3 TVs (online/offline, latência LAN, score de saúde `0..100` e cards seletores);
  - **Gráficos nativos COSMIC (`charts.rs`):** *Donut Gauges* de Saúde e Apps Ativos/Disco, *Segmented Bar* de distribuição (Loja Oficial vs. Dev Mode vs. Sem Uso), *Usage Bars* para **Top Apps Mais Usados** e **Maiores Apps em Armazenamento**, além de barras de RAM e `/data` (Android TV via ADB);
  - **Alertas automáticos inteligentes:** detecção de apps duplicados, acúmulo de apps com 0 usos, divergência no `Host PC IP` do Modo Desenvolvedor, armazenamento crítico e instruções de ativação de SDB/ADB;
  - **Gerenciador de Apps + Instalador de Pacotes:** busca/filtros (*Todos / Mais usados / Sem uso / Dev Mode*), abertura remota de apps, encerramento (`kill`/`force-stop`), desinstalação de apps de Dev Mode e instalador de pacotes locais (`.wgt` assinado para Tizen / `.apk` para Android TV).

---

## ⚙️ 2. Configuração no `.env` (Zero Dados Hardcoded)

Todas as TVs são configuradas no arquivo `.env` na raiz do repositório (também editável de forma segura pela aba **Configurações** do `workstation-hub` com `chmod 0600`):

```bash
# Smart TV Samsung Principal (Tizen)
REMOTE_TV_LABEL="Smart TV Samsung"
REMOTE_TV_IP="192.168.0.x"
REMOTE_TV_MAC="AA:BB:CC:DD:EE:FF"

# Projetor Samsung The Freestyle (Tizen)
REMOTE_PROJECTOR_LABEL="Projetor Samsung"
REMOTE_PROJECTOR_IP="192.168.0.y"
REMOTE_PROJECTOR_MAC="AA:BB:CC:DD:EE:FF"

# Smart TV SEMP / Monitor Secundário (Google TV / Android TV)
SEMP_REMOTE_TV_LABEL="Smart TV SEMP (Google TV)"
SEMP_REMOTE_TV_IP="192.168.0.z"
SEMP_REMOTE_TV_MAC="AA:BB:CC:DD:EE:FF"
SEMP_REMOTE_TV_ADB_PORT="5555"
```

---

## 🖥️ 3. Uso via Terminal (CLI)

```bash
# Diagnóstico completo legível das 3 TVs em paralelo
./util/remote-devices/tv_diagnostics.py --target all

# Diagnóstico estruturado em JSON (consumido pelo workstation-hub)
./util/remote-devices/tv_diagnostics.py --target all --json

# Diagnosticar apenas uma TV específica (tv | projector | semp)
./util/remote-devices/tv_diagnostics.py --target projector
./util/remote-devices/tv_diagnostics.py --target semp

# Abrir um aplicativo remotamente (hub_id numérico via REST :8001 ou tizen_id/package)
./util/remote-devices/tv_diagnostics.py --target projector --action launch --app 111299001912

# Encerrar um app travado (SDB no Tizen / ADB na SEMP)
./util/remote-devices/tv_diagnostics.py --target projector --action kill --app AprZAARz4r

# Instalar pacote local (.wgt assinado no Tizen / .apk na SEMP)
./util/remote-devices/tv_diagnostics.py --target projector --action install --package /caminho/app.wgt
./util/remote-devices/tv_diagnostics.py --target semp --action install --package /caminho/app.apk

# Desinstalar app de Modo Desenvolvedor (SDB) ou app Android (ADB)
./util/remote-devices/tv_diagnostics.py --target projector --action uninstall --app FreeMyTVio

# Limpar cache global na SEMP (via ADB pm trim-caches)
./util/remote-devices/tv_diagnostics.py --target semp --action clear-cache

# Wake-on-LAN e teclas remotas
./util/remote-devices/tv_diagnostics.py --target tv --action wol
./util/remote-devices/tv_diagnostics.py --target tv --action key --key KEY_MUTE
```

---

## 🔐 4. Capacidades e Limitações por Plataforma

| Recurso | Samsung Tizen (sem Dev Mode) | Samsung Tizen (com Dev Mode / SDB) | SEMP Google TV (sem ADB) | SEMP Google TV (com ADB `:5555`) |
| :--- | :---: | :---: | :---: | :---: |
| Ping, latência, modelo, OS e portas | ✅ (`:8001`) | ✅ (`:8001` + `:26101`) | ✅ (`:8008` / `:6466`) | ✅ |
| Wake-on-LAN | ✅ | ✅ | ✅ | ✅ |
| Controle remoto (Power, Vol, Home...) | ✅ (`:8001`) | ✅ (`:8001`) | ⚠️ (requer pareamento Remote v2) | ✅ (`input keyevent`) |
| Listar apps, tamanhos e uso | ❌ | ✅ (`0 vd_applist`) | ❌ | ✅ (`pm list packages -3`) |
| Monitorar RAM & Disco `/data` | ❌ | ❌ *(bloqueado pelo sdbd)* | ❌ | ✅ |
| Abrir apps remotamente | ✅ *(via REST `hub_id`)* | ✅ *(REST + SDB)* | ❌ | ✅ (`monkey`) |
| Instalar / Desinstalar apps Dev Mode | ❌ | ✅ (`.wgt` assinado) | ❌ | ✅ (`.apk`) |
| Desinstalar apps da loja oficial | ❌ *(usar controle)* | ❌ *(bloqueado pelo Tizen)* | ❌ | ✅ (`adb uninstall`) |
| Limpar cache remotamente | ❌ *(usar Assistência)* | ❌ *(bloqueado pelo Tizen)* | ❌ | ✅ (`pm trim-caches`) |

---

## 🧹 5. Manutenção Preventiva & Ativação do Modo Desenvolvedor

### Samsung Tizen (Smart TV & The Freestyle)
1. **Ativar Modo Desenvolvedor (opcional, para diagnóstico profundo):** abra **Apps** → digite `1 2 3 4 5` no controle → ative **Developer Mode** → informe o **IP LAN desta workstation** em *Host PC IP* → reinicie a TV.
2. **Limpar cache sem perder logins:** *Configurações → Suporte → Assistência do Aparelho → Iniciar Assistência do Aparelho* e *Gerenciar Armazenamento → App → Ver Detalhes → Limpar Cache*.
3. **Cold Reboot (limpa 100% da RAM):** com a TV/projetor ligado, segure o botão **Power** do controle remoto por **~5 segundos** até reiniciar mostrando o logo da Samsung.

### SEMP (Google TV / Android TV)
1. **Ativar ADB Wi-Fi (`:5555`):** *Configurações → Preferências do dispositivo → Sobre* → clique **7 vezes** em *Compilação/Versão* → volte em *Opções do desenvolvedor* → ative **Depuração USB** (aceite o aviso *"Sempre permitir deste computador"* na 1ª conexão).
2. **Limpeza de cache:** use o botão **Limpar Cache (ADB)** na aba **TVs & Diagnóstico** (executa `pm trim-caches`), ou manualmente em *Configurações → Armazenamento → Dados em cache*.
