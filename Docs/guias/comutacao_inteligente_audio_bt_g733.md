🌐 **Language / Idioma:** **English** | [Português (PT-BR)](comutacao_inteligente_audio_bt_g733.pt-BR.md)

# 🎧 Smart Audio Switching — QCY H3S (Bluetooth) & Logitech G733 (HID++ 2.0)

<!-- doc-ref: scripts/daemons/bt-audio-switcher.py::parse_g733_adc_packet -->
<!-- doc-ref: scripts/daemons/bt-audio-switcher.py::select_fallback_sink -->

> Technical guide for the [`scripts/daemons/bt-audio-switcher.py`](../../scripts/daemons/bt-audio-switcher.py) daemon, responsible for automatically switching the default **PipeWire/PulseAudio** audio output between wireless headsets and internal speakers on **Pop!_OS 24.04 LTS (COSMIC)**.

---

## 🎯 1. Problem Solved

On Linux with PipeWire/PulseAudio, two common scenarios require constant manual intervention:
1. **Bluetooth Headsets (e.g., QCY H3S):** when connecting or disconnecting, currently playing audio streams (browser, games, calls) do not always migrate automatically to the right device or return to the speakers.
2. **Wireless Headsets with USB Dongle (e.g., Logitech G733):** the USB receiver stays plugged into the PC 100% of the time, keeping the ALSA *sink* (`Logitech_G733`) permanently "available" to the operating system — even when the headset is physically powered off. As a result, audio keeps routing to a powered-off headset until the user switches it manually.

---

## ⚙️ 2. How the Daemon Works

The user service (`bt-audio-switcher.service`) combines two complementary strategies in a single asynchronous loop (`GLib.MainLoop`):

### A. Bluetooth Monitoring via D-Bus (`BlueZ`)
- Listens for `PropertiesChanged` signals on the system bus for the configured device (`MAC_QCY_H3S` or `BT_AUDIO_DEVICE_NAME`, default `QCY H3S`).
- Upon detecting `Connected = True`, locates the matching `bluez` *sink* via `pactl`, sets it as the default output (`set-default-sink`), and moves all active streams (`move-sink-input`).

### B. Real Power Detection for Logitech G733 via HID++ 2.0
- Dynamically locates the `/dev/hidraw*` device of the Logitech dongle (`VID 0x046D`, `PIDs 0x0AB5 / 0x0AFE`).
- Queries HID++ 2.0 feature **`0x1F20` (ADC Measurement)** every 3 seconds (`G733_POLL_INTERVAL_SEC = 3`):
  - **Voltage > 0 mV:** headset **powered on** → automatically activates the G733 *sink* and moves active streams.
  - **Voltage == 0 mV or HID++ error `0xFF` (`HW_ERROR`):** headset **powered off** → after a 2-second debounce (`G733_OFFLINE_DEBOUNCE_SEC = 2`), performs smart fallback.

### C. Priority and Fallback Policy
1. When **powering on/connecting** either headset (QCY H3S or G733), it immediately becomes the default output.
2. When **powering off/disconnecting** a headset:
   - If the **other headset** is powered on/connected, audio migrates to it automatically.
   - Otherwise, audio returns to the fallback *sink* (speakers / internal analog audio `FALLBACK_AUDIO_SINK`, avoiding accidentally selecting other USB/BT headsets).

---

## 🔧 3. Supported Environment Variables

The daemon respects the following variables (configurable via `.env` or a `systemd --user` drop-in):

| Variable | Default | Description |
| :--- | :--- | :--- |
| `MAC_QCY_H3S` | *(empty)* | Bluetooth MAC address of the headset (e.g., `AA:BB:CC:DD:EE:FF`) for exact matching |
| `BT_AUDIO_DEVICE_NAME` | `QCY H3S` | Bluetooth device name used if the MAC address is not set |
| `G733_SINK_TOKEN` | `Logitech_G733` | Substring to identify the G733 PipeWire/PulseAudio *sink* |
| `FALLBACK_AUDIO_SINK` | `alsa_output.pci-0000_00_1f.3.analog-stereo` | Default speaker *sink* when no headset is active |

---

## 🛠️ 4. Management & Diagnostics

```bash
# Check user service status
systemctl --user status bt-audio-switcher.service

# Follow switching logs in real time
journalctl --user -u bt-audio-switcher.service -f

# Restart the daemon after changing variables or udev rules
systemctl --user restart bt-audio-switcher.service

# List active sinks in PipeWire/PulseAudio
pactl list short sinks
```

### Automated Validation
The BlueZ MAC extraction logic, *sink* matching, fallback selection, and HID++ 2.0 ADC packet decoding (`parse_g733_adc_packet`) are covered by the unit test suite in [`tests/unit/test_bt_audio_switcher.py`](../../tests/unit/test_bt_audio_switcher.py):

```bash
./setup_popos.sh --test
```
