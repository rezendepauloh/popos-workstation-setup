🌐 **Idioma / Language:** [English](comutacao_inteligente_audio_bt_g733.md) | **Português (PT-BR)**

# 🎧 Comutação Inteligente de Áudio — QCY H3S (Bluetooth) & Logitech G733 (HID++ 2.0)

<!-- doc-ref: scripts/daemons/bt-audio-switcher.py::parse_g733_adc_packet -->
<!-- doc-ref: scripts/daemons/bt-audio-switcher.py::select_fallback_sink -->

> Guia técnico do daemon [`scripts/daemons/bt-audio-switcher.py`](../../scripts/daemons/bt-audio-switcher.py), responsável por alternar automaticamente a saída de áudio padrão do **PipeWire/PulseAudio** entre headsets sem fio e as caixas de som internas no **Pop!_OS 24.04 LTS (COSMIC)**.

---

## 🎯 1. Problema Resolvido

No Linux com PipeWire/PulseAudio, dois cenários comuns exigem intervenção manual constante:
1. **Headsets Bluetooth (ex.: QCY H3S):** ao conectar ou desconectar, os streams de áudio já em reprodução (navegador, jogos, chamadas) nem sempre migram automaticamente para o dispositivo correto ou retornam às caixas de som.
2. **Headsets Wireless com Dongle USB (ex.: Logitech G733):** o receptor USB permanece conectado ao PC 100% do tempo, mantendo o *sink* ALSA (`Logitech_G733`) sempre "disponível" para o sistema operacional — mesmo quando o headset está fisicamente desligado. Como resultado, o áudio continua sendo enviado para um fone desligado até o usuário trocar manualmente.

---

## ⚙️ 2. Como o Daemon Funciona

O serviço de usuário (`bt-audio-switcher.service`) combina duas estratégias complementares em um único loop assíncrono (`GLib.MainLoop`):

### A. Monitoramento Bluetooth via D-Bus (`BlueZ`)
- Ouve sinais `PropertiesChanged` no barramento de sistema para o dispositivo configurado (`MAC_QCY_H3S` ou `BT_AUDIO_DEVICE_NAME`, padrão `QCY H3S`).
- Ao detectar `Connected = True`, localiza o *sink* `bluez` correspondente via `pactl`, define-o como saída padrão (`set-default-sink`) e move todos os streams ativos (`move-sink-input`).

### B. Detecção Real de Energia do Logitech G733 via HID++ 2.0
- Localiza dinamicamente o dispositivo `/dev/hidraw*` do dongle Logitech (`VID 0x046D`, `PIDs 0x0AB5 / 0x0AFE`).
- Consulta a feature HID++ 2.0 **`0x1F20` (ADC Measurement)** a cada 3 segundos (`G733_POLL_INTERVAL_SEC = 3`):
  - **Tensão > 0 mV:** headset **ligado** → ativa automaticamente o *sink* do G733 e move os streams.
  - **Tensão == 0 mV ou erro HID++ `0xFF` (`HW_ERROR`):** headset **desligado** → após debounce de 2 segundos (`G733_OFFLINE_DEBOUNCE_SEC = 2`), realiza o fallback inteligente.

### C. Política de Prioridade e Fallback
1. Ao **ligar/conectar** qualquer um dos headsets (QCY H3S ou G733), ele assume imediatamente como saída padrão.
2. Ao **desligar/desconectar** um headset:
   - Se o **outro headset** estiver ligado/conectado, o áudio migra para ele automaticamente.
   - Caso contrário, o áudio retorna ao *sink* de fallback (caixas de som / áudio analógico interno `FALLBACK_AUDIO_SINK`, evitando selecionar outros headsets USB/BT por engano).

---

## 🔧 3. Variáveis de Ambiente Suportadas

O daemon respeita as seguintes variáveis (configuráveis via `.env` ou drop-in do `systemd --user`):

| Variável | Padrão | Descrição |
| :--- | :--- | :--- |
| `MAC_QCY_H3S` | *(vazio)* | Endereço MAC Bluetooth do fone (ex.: `AA:BB:CC:DD:EE:FF`) para correspondência exata |
| `BT_AUDIO_DEVICE_NAME` | `QCY H3S` | Nome do dispositivo Bluetooth usado caso o MAC não esteja definido |
| `G733_SINK_TOKEN` | `Logitech_G733` | Substring para identificar o *sink* PipeWire/PulseAudio do G733 |
| `FALLBACK_AUDIO_SINK` | `alsa_output.pci-0000_00_1f.3.analog-stereo` | *Sink* padrão das caixas de som quando nenhum headset estiver ativo |

---

## 🛠️ 4. Gerenciamento & Diagnóstico

```bash
# Verificar status do serviço de usuário
systemctl --user status bt-audio-switcher.service

# Acompanhar logs de comutação em tempo real
journalctl --user -u bt-audio-switcher.service -f

# Reiniciar o daemon após alterar variáveis ou regras udev
systemctl --user restart bt-audio-switcher.service

# Listar sinks ativos no PipeWire/PulseAudio
pactl list short sinks
```

### Validação Automatizada
A lógica de extração de MAC BlueZ, correspondência de *sinks*, seleção de fallback e decodificação de pacotes HID++ 2.0 ADC (`parse_g733_adc_packet`) é coberta pela suíte unitária em [`tests/unit/test_bt_audio_switcher.py`](../../tests/unit/test_bt_audio_switcher.py):

```bash
./setup_popos.sh --test
```
