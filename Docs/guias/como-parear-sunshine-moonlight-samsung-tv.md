🌐 **Language / Idioma:** **English** | [Português (PT-BR)](como-parear-sunshine-moonlight-samsung-tv.pt-BR.md)

# 🎮 Complete Guide: Pairing Sunshine (Workstation) with Moonlight on Samsung Smart TV (Tizen OS)

This guide walks through configuring **Sunshine Game Streamer** on your Pop!_OS Workstation and installing the **Moonlight** client on your **Samsung Smart TV** (Tizen OS 5.5+), allowing you to game from the comfort of your living room with ultra-low latency over the local network.

---

## ⚠️ Does Samsung Smart TV support direct installation via USB Flash Drive?

> [!IMPORTANT]
> **Unlike Android TV systems (which install `.apk` files directly from a USB drive), Samsung Smart TVs running Tizen OS do not run loose installers from a USB flash drive by default.**
> 
> Samsung TVs require the application to be packaged in the Tizen Widget (`.wgt`) format, digitally signed with a developer certificate, and pushed over the network via **Smart Development Bridge (SDB)** with **Developer Mode** enabled on the TV.

To make your life easier, there are **two recommended and very practical ways** to install [Moonlight Tizen](https://github.com/brightcraft/moonlight-tizen) on your TV:
1. **Method 1 (Simplest and Fastest):** Use the desktop tool [Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung/releases/latest) (available for Linux, Windows, and Android).
2. **Method 2 (Without installing extra programs on the PC, via Docker):** Use the official Moonlight Tizen container with Docker and SDB directly from your terminal.

---

## 🛠️ Step 1: Prepare the Samsung Smart TV (Enable Developer Mode)

Before using either installation method, you must enable developer mode on the TV:

1. Turn on the TV and make sure it is connected to the **same local network (Wi-Fi or Ethernet)** as your Pop!_OS Workstation.
2. In the TV menu, open the **Apps** tab.
3. On the remote control, enter the numeric sequence: `1 2 3 4 5`.
   *(If your remote does not have physical number keys, press the `123` button to open the on-screen virtual keypad and enter `1 2 3 4 5`).*
4. A pop-up window called **Developer Mode** will appear.
5. Toggle the switch to **ON**.
6. In the **Host PC IP** field, enter the local IP address of your Pop!_OS Workstation (to find your IP on Pop!_OS, run `ip a` in the terminal, e.g., `192.168.1.50`).
7. Click **OK**.
8. **You must reboot the TV:** Press and hold the **Power** button on the remote control for about 5 seconds until the TV turns off and the *"Smart TV Powered by Tizen"* logo appears.
9. When you open the Apps store again, you will see a subtle `DEVELOP MODE` notice at the top.

### Finding the Smart TV's IP:
* On the TV, go to **Settings > General > Network > Network Status > IP Settings**.
* Note the **TV IP Address** (e.g., `192.168.1.120`).

---

## 📦 Step 2: Install Moonlight on the TV

### Option A: Via Apps2Samsung (Primary & Recommended Method)
> [!TIP]
> The **Apps2Samsung** utility is now automatically installed on your Pop!_OS via the `06_softwares_workflow.sh` module. You can also launch it by typing `apps2samsung` in the terminal or searching for it in the system menu.

1. Open **Apps2Samsung** on Pop!_OS (or use the app on Android/Windows).
2. The application will automatically detect the Samsung TV connected to your local network.
3. In the package field, select **Moonlight-Tizen** (or select the downloaded `Moonlight.wgt` file).
4. Click **Download & Install**.
5. In less than 1 minute, the **Moonlight** app will be installed and ready on your TV!

### Option B: Via Docker on Pop!_OS (Direct Command Line)
If you already have Docker configured on your system:

1. Pull the prebuilt Moonlight Tizen image:
   ```bash
   docker pull ghcr.io/brightcraft/moonlight-tizen:master
   ```
2. Start the interactive container:
   ```bash
   docker run -it --rm ghcr.io/brightcraft/moonlight-tizen:master
   ```
3. Inside the container, connect to the TV using its IP:
   ```bash
   sdb connect SEU_IP_DA_TV
   ```
   *(Example: `sdb connect 192.168.1.120`)*
4. Confirm the connection by listing devices:
   ```bash
   sdb devices
   ```
   *(Copy the TV ID shown in the last column, e.g., `UE55AU7172UXXH`)*
5. Install the package on the TV:
   ```bash
   tizen install -n Moonlight.wgt -t SEU_DEVICE_ID
   ```
6. Moonlight will automatically appear in the TV's app list!

---

## 🔗 Step 3: Configure and Pair with Sunshine on the Workstation

### 1. Access the Sunshine Web UI
Sunshine already runs as a background user service on Pop!_OS.

1. In the Workstation browser, open:
   [https://localhost:47990](https://localhost:47990)
   *(Accept the self-signed certificate warning in the browser).*
2. On first access, create an **Admin Username and Password** for Sunshine and log in.

### 2. Pair with Moonlight on the TV
1. On your Samsung Smart TV, open the **Moonlight** app.
2. Moonlight will scan the network and display your Pop!_OS Workstation icon. If it does not appear automatically, select **Add Host manually** and enter the Workstation's IP.
3. Click the computer icon. The TV will display a **4-digit PIN code** on screen (example: `4821`).
4. Return to the Workstation browser at [https://localhost:47990](https://localhost:47990):
   - Go to the top **PIN** tab.
   - Enter the 4-digit PIN displayed on the TV.
   - Click **Send**.
5. On the TV, the Workstation icon will change to **Connected** (with an open/green padlock).

---

## 🎮 Step 4: Playing and Performance Recommendations

1. In Moonlight on the TV, click your paired machine. You will see options such as **Desktop**, **Steam**, or registered games.
2. **Recommended Controllers:**
   - Pair your Bluetooth controller (DualSense, Xbox, or generic) directly to the Samsung TV's Bluetooth or connect via USB cable to the TV's rear port.
   - Alternatively, if the TV is close to your bedroom/office, you can keep the controller connected directly to the PC.
3. **Quality Settings in Moonlight (The Freestyle / Smart TV Settings):**
   - **Video Resolution:** Set to **1080p (1920x1080)** at **60 FPS** (the Samsung The Freestyle SP-LSP3BLAXZA projector has a native Full HD 1080p optical resolution).
   - **Bitrate:** Start between **20 Mbps and 30 Mbps** for 5GHz Wi-Fi connections (avoid 2.4GHz to prevent stuttering). If connected via Ethernet cable on the TV, use 40 Mbps to 60 Mbps.
   - **Video Codec:** Leave on **Auto** or force **H.264** / **HEVC**.

4. **Ultrawide Monitors (21:9 / 32:9) vs. TV / Projector (16:9):**
   - Our primary monitor is an Ultrawide (3440x1440p / 21:9 or 32:9). Streaming the raw screen to a 16:9 TV or Projector will produce black bars at the top and bottom (letterbox effect).
   - Sunshine has been configured to dynamically switch the monitor resolution to **1920x1080 (16:9)** during game/Steam Big Picture streaming and automatically restore **3440x1440** as soon as you disconnect!
   - If you want to use the desktop without distortion on the TV, select the **Desktop 1080p (16:9 TV/Projetor)** option in the Moonlight menu.

5. **Open Firewall Ports (UFW):** The `22_limpeza_otimizacao.sh` module already opens Sunshine ports and local network communication:
   - `47984:47990/tcp` (Web UI and HTTPS Handshake)
   - `48010/tcp` (RTSP Handshake - essential to avoid *error 73*)
   - `47998:48010/udp` (Video, Audio, and Input Streaming)
   - Local Network: Allowed for the `192.168.0.0/24` subnet.

---

## 🛑 How to End Streaming in Moonlight (Tizen OS)

> [!IMPORTANT]
> If you simply press the **Home** button on the TV/Projector remote, Tizen only minimizes Moonlight in the background. As a result, **Sunshine keeps streaming** and your computer's resolution **does not return** to 3440x1440!

To end the stream cleanly (notifying Sunshine to run `undo` and restore Ultrawide):

1. **Via Gamepad / Controller (DualSense / Xbox / Generic):**
   - Hold simultaneously: **`Select/Back` + `Start/Play` + `L1/LB` + `R1/RB`**.
   - This shortcut immediately closes the streaming session and returns to Moonlight's game menu.
2. **Via Samsung Remote Control (The Freestyle / Smart TV):**
   - **Remotes with colored buttons:** Press the **Red (A)** key to end the stream.
   - **Compact The Freestyle remote (white Smart Remote):**
     - Press the **123 / Color** button (which opens the on-screen virtual number/color keypad).
     - Select the **Red** button to end the stream.
     - Or double-press the **Return / Back** button to open the exit confirmation dialog.
3. **Via USB/Bluetooth Keyboard (if connected):**
   - Press **`Ctrl` + `Alt` + `Shift` + `Q`**.
4. **Via Steam Big Picture Menu:**
   - In the Steam Big Picture menu, go to the **Power** icon and select **Exit Big Picture** or **Disconnect**.

---

## 🛠️ Known Troubleshooting

### "handshake RTSP failed (error 73)" error
- **Cause:** The Moonlight client on Tizen did not receive a response on TCP port `48010` (connection timeout / WASM socket timeout).
- **Solution:** Ensure TCP port `48010` and the local subnet are allowed in the Workstation firewall with `sudo ufw allow 48010/tcp && sudo ufw allow from 192.168.0.0/24`.

### My computer got stuck at 1080p after closing the projector
- This happens if the Moonlight app was closed using the projector's Home button without ending the session.
- To manually return to Ultrawide in the PC terminal:
  ```bash
  cosmic-randr mode DP-1 3440 1440 --refresh 59.999
  ```

---

Enjoy playing your Steam, Heroic, and emulator titles directly on the big screen of your Samsung Smart TV or The Freestyle Projector!
