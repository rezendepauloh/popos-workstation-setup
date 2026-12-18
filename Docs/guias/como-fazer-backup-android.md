🌐 **Language / Idioma:** **English** | [Português (PT-BR)](como-fazer-backup-android.pt-BR.md)

# 📱 Android Device Backup and Restore Guide via ADB

This guide details the practical and safe workflow for performing a full backup, factory reset, and data restoration for Android devices (Xiaomi/MIUI, Samsung, Motorola, etc.) using the [backup_android.sh](../../util/android-backup/backup_android.sh) and [restore_android.sh](../../util/android-backup/restore_android.sh) utilities.

---

#### Step 1: WhatsApp Backup Safeguard (Done on the phone itself)
1. On the phone, open **WhatsApp**.
2. Tap the 3 dots > **Settings > Chats > Chat backup**.
3. Verify that a Google account is linked. Check whether you want to include videos and tap **Back up** (wait until it reaches 100% on Google Drive).

---

#### Step 2: Enable USB Debugging on the Phone
1. On the phone, go to **Settings > About phone**.
2. Look for **Build number** (or *OS version / MIUI version*) and tap it rapidly **7 times in a row** until the message *"You are now a developer!"* appears.
3. Go back to **Settings > Developer options** (or *Additional settings > Developer options*).
4. Toggle **USB debugging** on.
   *(On Xiaomi/MIUI phones, if you plan to install APKs via restore, it is also recommended to enable "Install via USB" if prompted).*

---

#### Step 3: Connect to Pop!_OS and Run the Backup Utility
1. Connect the phone to the PC using a **good-quality USB cable**.
2. A pop-up will appear on the phone screen: **"Allow USB debugging?"**.
   * Check the box: ☑️ **"Always allow from this computer"**.
   * Tap **Allow**.
3. In the Pop!_OS terminal, run:
   ```bash
   ./util/android-backup/backup_android.sh
   ```
4. **Backup Script Behavior and Features:**
   * **Automatic Identification:** Detects model, manufacturer, Android version, and serial number, generating the `info_dispositivo.txt` report.
   * **Real-Time Monitoring and Progress:** Features a continuous animation (spinner), elapsed timer (`[⏱️ Tempo: MM:SS]`), and disk-written size meter (`[💾 No destino: X.X GB]`), ensuring visibility even for massive directories (such as WhatsApp with tens of thousands of files).
   * **Formatted Data Units:** All transfer outputs are automatically converted to the nearest human-readable unit (`GB`, `MB`, `KB`, or `bytes`), instead of showing raw hard-to-read numbers (e.g., `2.1 GB` instead of `2248083276 bytes`).
   * **Automatic Log Generation:** All terminal output is saved in detail with a timestamp in the [Logs](Logs) directory (e.g., `Logs/backup_android_DD-MM-YYYY_HH-MM-SS.log`).
   * **Media and Files:** Copies `DCIM` (Camera/Screenshots), `Pictures`, `Download`, `Documents`, `Movies`, `Music`, `Audiobooks`, `Podcasts`.
   * **System Audio and Recorder:** `Recordings`, `VoiceRecorder`, `Sounds`, `Notifications`, `Ringtones`, `Alarms`.
   * **Messengers:** `WhatsApp` (legacy and modern `Android/media/com.whatsapp`), `WhatsApp Business`, and `Telegram`.
   * **System Backups:** `MIUI/backup` and `com.xiaomi.bluetooth`.
   * **Applications:** Generates a list of installed packages (`lista_aplicativos_instalados.txt`) and asks whether you want to extract the actual installers (`.apk`) of all user apps to the `APKs/` folder (with a count and progress bar).
   * **Backup Destination:** Automatically saves to `/mnt/storage_930/Backups_Android/android-backup-DD-MM-YYYY_HH-MM-SS/` (with smart fallback to `/mnt/storage_700`, `/mnt/nvme_01`, or `~/Backups_Android`).

---

#### Step 4: Crucial Precaution Before Resetting the Phone (Avoid FRP Anti-Theft Lock)
> [!CAUTION]
> **NEVER** factory reset the phone before removing linked accounts, to avoid triggering the FRP (*Factory Reset Protection*) hardware lock:
1. Go to **Settings > Accounts & sync** (or *Manage accounts*).
2. Tap the connected **Google Account** and select **Remove account**.
3. If it is a **Xiaomi** device: Go to **Mi Account** and sign out (make sure you know the login/password if it is enabled).
4. Verify that passwords for essential apps (banking, email, social media) are synced in **Google Password Manager** or a password vault (e.g., Bitwarden).

---

#### Step 5: How to Factory Reset
1. On the phone, go to **Settings > About phone > Factory reset** (or *Additional settings > Factory reset*).
2. Tap **Erase all data**.
3. Wait for the device to completely reboot and load the initial factory setup screen.

---

#### Step 6: Post-Reset Restoration (With 1 Command)
After booting the wiped phone, completing the initial Android setup, and signing in to your Google Account:
1. Re-enable **USB debugging** (7 taps on Build/MIUI Version).
2. Connect to the PC with the USB cable and run on Pop!_OS:
   ```bash
   ./util/android-backup/restore_android.sh
   ```
3. **Restore Process Features:**
   * **Interactive Backup Menu:** Lists backups saved on disk with date, time, and total size formatted in friendly units (`GB` / `MB`). Just press ENTER to select the most recent one.
   * **Real-Time Progress Monitoring:** Displays a continuous visual indicator, elapsed timer, and size of the file batch being transmitted to internal storage.
   * **Pre-creation of Directory Structure:** The script recursively pre-creates destination folders on Android before pushing files, avoiding permission failures or file creation errors from Android's FUSE/MTP subsystem (such as `remote couldn't create file: No such file or directory` in hidden or thumbnail subfolders).
   * **Log Recording:** Saves the full restore report and output in [Logs](Logs) (e.g., `Logs/restore_android_DD-MM-YYYY_HH-MM-SS.log`).
   * **File and Messenger Restoration:** Sends all folders back to `/sdcard/` and restores WhatsApp, WhatsApp Business, and Telegram media to the standard Android 11+ path (`Android/media/...`).
   * **Automatic App Reinstallation:** If the backup contained APKs, asks whether you want to batch-reinstall all apps at once via ADB.
   * **Media Reindexer (`MediaScanner`):** Runs Android's internal scanner so all photos, videos, music, and ringtones immediately appear in the Gallery and media players without needing to reboot the device!
4. Open WhatsApp on the phone, authenticate with your number, and select **"Restore from Google Drive"**. All chats and media will be ready to use.
