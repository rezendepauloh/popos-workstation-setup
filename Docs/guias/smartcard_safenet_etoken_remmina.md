🌐 **Language / Idioma:** **English** | [Português (PT-BR)](smartcard_safenet_etoken_remmina.pt-BR.md)

# Technical Guide: A3 Digital Certificate (SafeNet eToken) & Smartcard Redirection in Remmina RDP

This guide documents the architecture and idempotent configuration of the **SafeNet eToken 5110 SC / Token JC** (`0529:0620`) USB token on **Pop!_OS 24.04 LTS (COSMIC)**, covering both local usage (browsers and PKCS#11 signers) and redirection via **Remmina RDP** to the MPMS Windows workstation.

---

## 1. Layered Architecture

1. **PC/SC + CCID Layer (Linux Host):**
   - Packages: `pcscd`, `pcsc-tools`, `libccid`.
   - The `libccid` driver communicates directly with the USB CCID device (`0529:0620` — *Aladdin Knowledge Systems Token JC / eToken 5110 SC*).
   - The `pcscd.socket` and `pcscd.service` systemd units keep the `/run/pcscd/pcscd.comm` bus active on demand.
2. **Local PKCS#11 Layer (Browsers & Signers):**
   - Packages: `opensc`, `opensc-pkcs11`, `libnss3-tools`, `p11-kit`, `p11-kit-modules`.
   - The `p11-kit-proxy.so` module is registered in the user's NSS store (`~/.pki/nssdb` via `modutil`), allowing **Google Chrome** and **Brave** to automatically see any PKCS#11 provider listed in `p11-kit`.
   - If a local system/signer requires the proprietary **SafeNet Authentication Client (SAC)** middleware, simply place the official `.deb` package in `config/safenet/` before running module 23 (or install it normally): the script detects `/usr/lib/libeTPkcs11.so` (or `libeToken.so`) and registers `/etc/pkcs11/modules/safenet-etoken.module`.
3. **RDP Layer (Remmina + FreeRDP 3):**
   - The corporate RDP profile (`group=MPMS`) in Remmina is provisioned with `sharesmartcard=1` and `smartcardname=` (shares all available PC/SC readers).
   - FreeRDP 3 forwards APDU commands from the remote Windows machine directly to the local `pcscd`; the remote Windows machine uses its own SafeNet driver/minidriver without conflicting with the Linux host.

---

## 2. Idempotent Provisioning

Full support is applied by module [23_trabalho_remoto_vpn_rdp.sh](../../scripts/23_trabalho_remoto_vpn_rdp.sh):

```bash
sudo ./scripts/23_trabalho_remoto_vpn_rdp.sh --force
```

---

## 3. Local Usage vs. Remmina RDP Redirection

* **In Remmina RDP (remote Windows workstation):** works immediately with just `pcscd` + `libccid`, since the remote Windows machine uses its own SafeNet driver over the redirected PC/SC channel (`sharesmartcard=1`), without requiring SafeNet Authentication Client on Linux.
* **On local Linux (Chrome, Brave, signers):** some **eToken 5110 SC** tokens (such as `ATR: 3B D5 18 00 81 31 FE 7D 80 73 C8 21 10 F4`) show `(token not recognized)` in `opensc-pkcs11`. In that case, use the **SafeNet Authentication Client (SAC) 10.9 GA** package:
  1. Download the official package from the [DigiCert Knowledge Base](https://knowledge.digicert.com/general-information/how-to-download-safenet-authentication-client) (direct link: `https://www.digicert.com/StaticFiles/Linux_SAC_10.9_GA.zip`).
  2. Extract the `.zip` and copy the headless `.deb` (`SAC_10.9 GA/Installation/withoutUI/Ubuntu-2204/safenetauthenticationclient-core_10.9.4723_amd64.deb`) to `config/safenet/` in the repository.
  3. Run `sudo ./scripts/23_trabalho_remoto_vpn_rdp.sh --force` to install the package and automatically register `libeTPkcs11.so` in `p11-kit` (`/etc/pkcs11/modules/safenet-etoken.module`) and in the NSS store (`~/.pki/nssdb`).

---

## 4. Verification Commands & Browser Tests

1. **Physical USB detection:**
   ```bash
   lsusb | grep -i 0529:0620
   ```
2. **PC/SC service status and token reading:**
   ```bash
   systemctl status pcscd.socket pcscd.service
   pcsc_scan -n
   ```
3. **Listing PKCS#11 modules and objects:**
   ```bash
   p11-kit list-modules
   opensc-tool -n
   pkcs11-tool --module /usr/lib/x86_64-linux-gnu/opensc-pkcs11.so -L
   ```
4. **NSS store verification (Chrome / Brave):**
   ```bash
   modutil -list -dbdir sql:$HOME/.pki/nssdb
   certutil -L -d sql:$HOME/.pki/nssdb -h all
   ```
5. **Browser / ICP-Brasil website tests (after SAC is installed for local use):**
   * **Chrome / Brave:** open `chrome://settings/certificates` (*Your certificates* tab) to confirm the A3 certificate appears.
   * **gov.br Portal:** `https://sso.acesso.gov.br` (*Your digital certificate* option).
   * **e-CAC (Receita Federal):** `https://cav.receita.fazenda.gov.br` (login via digital certificate).
