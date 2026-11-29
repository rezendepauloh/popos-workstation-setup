#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Utilitário CLI: Diagnóstico & Gerenciamento de Smart TVs e Projetores (Samsung Tizen + Google/Android TV).
Utiliza apenas biblioteca padrão Python 3 (REST API :8001, SDB :26101, WebSocket RFC6455,
Google Cast Eureka :8008, UDP Wake-on-LAN e ADB opcional para Android/Google TV).

Exemplos de uso:
  ./tv_diagnostics.py --target all
  ./tv_diagnostics.py --target projector --json
  ./tv_diagnostics.py --target semp --action diagnose
  ./tv_diagnostics.py --target projector --action launch --app 9Ur5IzDKqV.TizenYouTube
  ./tv_diagnostics.py --target projector --action install --package /caminho/app.wgt
  ./tv_diagnostics.py --target tv --action wol
"""

import argparse
import base64
import concurrent.futures
import json
import os
import re
import shutil
import socket
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.request
import zipfile
from collections import Counter

SDB_PORT = 26101
SDB_MAX_DATA = 4096

ANDROID_KEYMAP = {
    "KEY_POWER": "26",
    "KEY_VOLUP": "24",
    "KEY_VOLDOWN": "25",
    "KEY_MUTE": "164",
    "KEY_HOME": "3",
    "KEY_SOURCE": "178",
    "KEY_BACK": "4",
    "KEY_ENTER": "66",
}


def load_env(env_path: str) -> dict:
    data = {}
    if not env_path or not os.path.isfile(env_path) or os.path.islink(env_path):
        return data
    with open(env_path, "r", encoding="utf-8", errors="ignore") as f:
        for raw in f:
            line = raw.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            k, v = line.split("=", 1)
            k = k.strip()
            v = v.strip().strip('"').strip("'")
            data[k] = v
    return data


def env_get_any(env: dict, keys: list, default: str = "") -> str:
    for k in keys:
        val = env.get(k, "").strip()
        if val:
            return val
    return default


def get_targets_from_env(env: dict) -> dict:
    return {
        "tv": {
            "id": "tv",
            "platform": "tizen",
            "label": env_get_any(env, ["REMOTE_TV_LABEL"], "Smart TV Samsung"),
            "ip": env_get_any(env, ["REMOTE_TV_IP"], ""),
            "mac": env_get_any(env, ["REMOTE_TV_MAC"], ""),
            "adb_port": "",
        },
        "projector": {
            "id": "projector",
            "platform": "tizen",
            "label": env_get_any(env, ["REMOTE_PROJECTOR_LABEL"], "Projetor Samsung"),
            "ip": env_get_any(env, ["REMOTE_PROJECTOR_IP"], ""),
            "mac": env_get_any(env, ["REMOTE_PROJECTOR_MAC"], ""),
            "adb_port": "",
        },
        "semp": {
            "id": "semp",
            "platform": "android_tv",
            "label": env_get_any(
                env,
                ["SEMP_REMOTE_TV_LABEL", "SEMP_REMORTE_TV_LABEL"],
                "Smart TV SEMP (Google TV)",
            ),
            "ip": env_get_any(env, ["SEMP_REMOTE_TV_IP", "SEMP_REMORTE_TV_IP"], ""),
            "mac": env_get_any(env, ["SEMP_REMOTE_TV_MAC", "SEMP_REMORTE_TV_MAC"], ""),
            "adb_port": env_get_any(
                env, ["SEMP_REMOTE_TV_ADB_PORT", "SEMP_REMORTE_TV_ADB_PORT"], "5555"
            ),
        },
    }


def validate_ip(ip: str) -> str:
    if not ip or not re.match(r"^[a-zA-Z0-9._-]+$", ip):
        raise ValueError("IP/host da TV ausente ou inválido no .env.")
    return ip


def validate_mac(mac: str) -> str:
    if not mac or not re.match(r"^([0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}$", mac):
        raise ValueError("MAC da TV ausente ou inválido no .env (AA:BB:CC:DD:EE:FF).")
    return mac


def get_local_ips() -> list:
    ips = set()
    try:
        out = subprocess.check_output(["hostname", "-I"], text=True, timeout=2)
        for token in out.split():
            if "." in token and not token.startswith("127."):
                ips.add(token.strip())
    except Exception:
        pass
    return sorted(ips)


def ping_host(ip: str) -> tuple:
    """Retorna (online: bool, latency_ms: float | None)."""
    try:
        proc = subprocess.run(
            ["ping", "-c", "1", "-W", "1", ip],
            capture_output=True,
            text=True,
            timeout=3,
        )
        if proc.returncode == 0:
            m = re.search(r"time=([0-9.]+)\s*ms", proc.stdout)
            return True, float(m.group(1)) if m else None
    except Exception:
        pass
    return False, None


def tcp_port_open(ip: str, port: int, timeout: float = 0.8) -> bool:
    try:
        with socket.create_connection((ip, port), timeout=timeout):
            return True
    except OSError:
        return False


def send_wol(mac: str) -> None:
    clean = validate_mac(mac).replace(":", "").replace("-", "")
    payload = b"\xff" * 6 + bytes.fromhex(clean) * 16
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
        sock.sendto(payload, ("255.255.255.255", 9))
    print(f"[OK] Pacote Wake-on-LAN enviado para {mac}.")


# =============================================================================
# Protocolo SDB (Samsung Debug Bridge - porta 26101) puro em Python
# =============================================================================


class SdbClient:
    """Cliente leve do protocolo SDB (framing compatível com ADB, porta 26101)."""

    def __init__(self, ip: str, timeout: float = 8.0):
        self.sock = socket.create_connection((ip, SDB_PORT), timeout=timeout)
        self.buf = b""
        self.next_id = 1
        self.okay = {}
        self.inbox = {}
        self.closed = set()
        self.send(b"CNXN", 0x01000000, SDB_MAX_DATA, b"host::\0")
        cmd, _, max_data, data = self.read()
        if cmd != b"CNXN":
            raise ConnectionError(f"Resposta inesperada do SDB: {cmd!r}")
        self.max = min(max_data, SDB_MAX_DATA)
        self.banner = data.rstrip(b"\0").decode("utf-8", "replace")

    def close(self) -> None:
        try:
            self.sock.close()
        except OSError:
            pass

    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc, tb):
        self.close()

    def send(self, cmd: bytes, arg0: int, arg1: int, data: bytes = b"") -> None:
        c = struct.unpack("<I", cmd)[0]
        header = struct.pack(
            "<6I", c, arg0, arg1, len(data), sum(data) & 0xFFFFFFFF, c ^ 0xFFFFFFFF
        )
        self.sock.sendall(header + data)

    def _recv(self, n: int) -> bytes:
        while len(self.buf) < n:
            chunk = self.sock.recv(65536)
            if not chunk:
                raise ConnectionError("Conexão SDB encerrada pela TV.")
            self.buf += chunk
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def read(self):
        cmd, arg0, arg1, n, _, _ = struct.unpack("<6I", self._recv(24))
        return struct.pack("<I", cmd), arg0, arg1, self._recv(n) if n else b""

    def pump(self) -> None:
        cmd, remote, local, data = self.read()
        if cmd == b"OKAY":
            self.okay[local] = remote
        elif cmd == b"WRTE":
            self.inbox[local] = self.inbox.get(local, b"") + data
            self.send(b"OKAY", local, remote)
        elif cmd == b"CLSE":
            self.closed.add(local)

    def open(self, service: str):
        local = self.next_id
        self.next_id += 1
        self.send(b"OPEN", local, 0, service.encode("utf-8") + b"\0")
        while local not in self.okay:
            if local in self.closed:
                raise ConnectionError(f"TV recusou serviço SDB: {service}")
            self.pump()
        return local, self.okay.pop(local)

    def write(self, stream, data: bytes) -> None:
        local, remote = stream
        self.send(b"WRTE", local, remote, data)
        while local not in self.okay:
            if local in self.closed:
                raise ConnectionError("Stream SDB encerrado pela TV.")
            self.pump()
        del self.okay[local]

    def read_until(self, stream, done, seconds: float) -> bytes:
        local = stream[0]
        end = time.time() + seconds
        while (
            time.time() < end
            and local not in self.closed
            and not done(self.inbox.get(local, b""))
        ):
            self.sock.settimeout(max(0.1, end - time.time()))
            try:
                self.pump()
            except socket.timeout:
                break
        self.sock.settimeout(8.0)
        return self.inbox.pop(local, b"")

    def shell(self, command: str, until: str = None, seconds: float = 12.0) -> str:
        stream = self.open("shell:" + command)
        out = self.read_until(
            stream,
            lambda t: bool(until and re.search(until, t.decode("utf-8", "replace"))),
            seconds,
        )
        return out.decode("utf-8", "replace")

    def capabilities(self) -> dict:
        text = self.read_until(self.open("capability:"), lambda _: False, 3.0).decode(
            "utf-8", "replace"
        )
        caps = {}
        for line in text.splitlines():
            if ":" in line:
                k, v = line.split(":", 1)
                k_clean = re.sub(r"^[^a-zA-Z0-9_]+", "", k).strip()
                if k_clean:
                    caps[k_clean] = v.strip()
        return caps

    def push(self, remote_path: str, data: bytes) -> None:
        stream = self.open("sync:")
        spec = f"{remote_path},{0o100644}".encode("utf-8")
        self.write(stream, b"SEND" + struct.pack("<I", len(spec)) + spec)
        step = self.max - 8
        for i in range(0, len(data), step):
            part = data[i : i + step]
            self.write(stream, b"DATA" + struct.pack("<I", len(part)) + part)
        self.write(stream, b"DONE" + struct.pack("<I", int(time.time())))
        answer = self.read_until(stream, lambda t: len(t) >= 8, 60.0)
        if answer[:4] != b"OKAY":
            msg = answer[8:].decode("utf-8", "replace")
            raise ConnectionError(f"TV recusou o envio do arquivo: {msg}")
        self.send(b"WRTE", stream[0], stream[1], b"QUIT" + struct.pack("<I", 0))


def parse_vd_applist(raw_output: str) -> list:
    """Faz parsing robusto da saída do comando Tizen `0 vd_applist`."""
    apps = []
    blocks = re.split(r"-{40,}", raw_output)
    for block in blocks:
        if "app_title" not in block and "app_tizen_id" not in block:
            continue

        def get_field(key: str) -> str:
            m = re.search(r"-*" + re.escape(key) + r"\s*=(.*?)-*\s*$", block, re.M)
            return m.group(1).strip() if m else ""

        title = get_field("app_title") or get_field("app_runtitle")
        tizen_id = get_field("app_tizen_id")
        if not title and not tizen_id:
            continue

        app_id = get_field("app_id")
        pkg = get_field("app_package_name") or (tizen_id.split(".")[0] if "." in tizen_id else tizen_id)
        try:
            size_bytes = int(get_field("app_size") or "0")
        except ValueError:
            size_bytes = 0
        try:
            use_count = int(get_field("use_count") or "0")
        except ValueError:
            use_count = 0

        # Apps instalados via SDB/Modo Dev normalmente possuem app_id igual ao tizen_id (não numérico)
        is_dev_mode = bool(app_id and not app_id.isdigit())
        is_removable = get_field("is_removable") != "0"

        apps.append(
            {
                "title": title or tizen_id,
                "app_id": tizen_id or app_id,
                "package_name": pkg,
                "hub_id": app_id,
                "version": get_field("app_version"),
                "install_date": get_field("install_date"),
                "size_bytes": max(0, size_bytes),
                "use_count": max(0, use_count),
                "is_dev_mode": is_dev_mode,
                "is_removable": is_removable,
                "source": "Dev Mode (SDB)" if is_dev_mode else "Samsung Store",
            }
        )
    return apps


def compute_health_and_alerts(diag: dict, local_ips: list) -> None:
    """Calcula score de saúde (0..100), métricas agregadas e alertas acionáveis."""
    apps = diag.get("apps", [])
    total_apps = len(apps)
    total_bytes = sum(a.get("size_bytes", 0) for a in apps)
    dev_apps = sum(1 for a in apps if a.get("is_dev_mode"))
    store_apps = total_apps - dev_apps
    unused_apps = sum(1 for a in apps if a.get("use_count", 0) == 0) if diag["platform"] == "tizen" else 0
    active_apps = total_apps - unused_apps

    title_counts = Counter(a.get("title", "").strip().lower() for a in apps if a.get("title"))
    duplicate_titles = sorted(
        {a["title"] for a in apps if title_counts[a.get("title", "").strip().lower()] > 1}
    )

    alerts = []
    score = 100

    if not diag.get("configured"):
        score = 0
        alerts.append(
            {
                "level": "warn",
                "title": "IP não configurado no .env",
                "detail": "Preencha o IP desta TV na aba Configurações para habilitar o diagnóstico.",
            }
        )
    elif not diag.get("online"):
        score = 0
        alerts.append(
            {
                "level": "err",
                "title": "Dispositivo offline ou em standby profundo",
                "detail": "Não respondeu ao ping na LAN. Use 'Ligar (WoL)' se o MAC estiver configurado.",
            }
        )
    else:
        lat = diag.get("latency_ms")
        if lat is not None and lat >= 80.0:
            score -= 10
            alerts.append(
                {
                    "level": "warn",
                    "title": f"Latência Wi-Fi elevada ({lat:.0f} ms)",
                    "detail": "Sinal Wi-Fi instável pode causar engasgos em streaming e no Smart Hub.",
                }
            )

        if diag["platform"] == "tizen":
            if diag.get("developer_mode"):
                dev_ip = diag.get("developer_ip", "")
                if dev_ip and local_ips and dev_ip not in local_ips:
                    score -= 5
                    alerts.append(
                        {
                            "level": "warn",
                            "title": f"Host PC IP divergente ({dev_ip})",
                            "detail": f"Este PC está em {', '.join(local_ips[:2])}. Atualize em Apps → 12345 na TV para usar SDB.",
                        }
                    )
                if not diag.get("sdb_connected"):
                    alerts.append(
                        {
                            "level": "info",
                            "title": "Modo Desenvolvedor ativo, mas SDB (:26101) indisponível",
                            "detail": "Reinicie a TV (Cold Boot) ou confira o Host PC IP em Apps → 12345.",
                        }
                    )
            else:
                alerts.append(
                    {
                        "level": "info",
                        "title": "Modo Desenvolvedor desativado (diagnóstico básico via API :8001)",
                        "detail": "Para listar apps, tamanhos e uso detalhado, abra Apps → digite 12345 no controle e informe o IP deste PC.",
                    }
                )

            if duplicate_titles:
                score -= min(24, len(duplicate_titles) * 12)
                alerts.append(
                    {
                        "level": "warn",
                        "title": f"Apps duplicados detectados: {', '.join(duplicate_titles)}",
                        "detail": "Remova a versão antiga pelo menu Apps → Configurações da TV para liberar espaço e evitar lentidão.",
                    }
                )

            if unused_apps >= 3:
                score -= min(25, unused_apps * 4)
                alerts.append(
                    {
                        "level": "warn",
                        "title": f"{unused_apps} apps com 0 usos instalados",
                        "detail": "Desinstalar apps sem uso reduz consumo de armazenamento e acelera o Tizen.",
                    }
                )

            if total_bytes > 250 * 1024 * 1024:
                score -= 10
                alerts.append(
                    {
                        "level": "info",
                        "title": f"Alto volume de apps ({total_bytes / (1024 * 1024):.1f} MB)",
                        "detail": "Execute a Assistência do Aparelho e limpe o cache dos apps de streaming.",
                    }
                )
        else:
            # Android TV / Google TV (SEMP)
            if not diag.get("adb_connected"):
                alerts.append(
                    {
                        "level": "info",
                        "title": "ADB Wi-Fi (:5555) desativado na TV SEMP",
                        "detail": "Conectividade LAN e Android TV Remote OK. Para listar apps, RAM, armazenamento e limpar cache pelo Hub, ative Depuração USB em Configurações → Sobre → Compilação (7x).",
                    }
                )
            storage_pct = diag.get("storage_used_percent")
            if storage_pct is not None and storage_pct >= 85.0:
                score -= 20
                alerts.append(
                    {
                        "level": "warn",
                        "title": f"Armazenamento crítico ({storage_pct:.0f}% usado)",
                        "detail": "Android TV fica muito lento com pouco espaço livre. Use 'Limpar Cache (ADB)' ou remova apps sem uso.",
                    }
                )
            ram_pct = diag.get("ram_used_percent")
            if ram_pct is not None and ram_pct >= 85.0:
                score -= 12
                alerts.append(
                    {
                        "level": "warn",
                        "title": f"Uso elevado de RAM ({ram_pct:.0f}%)",
                        "detail": "Feche apps em segundo plano ou reinicie a TV para liberar memória.",
                    }
                )

        if not alerts:
            alerts.append(
                {
                    "level": "ok",
                    "title": "TV saudável e sem alertas críticos",
                    "detail": "Conectividade estável e sem indícios de bloat excessivo.",
                }
            )

    diag["health_score"] = max(0, min(100, int(score)))
    diag["summary"] = {
        "total_apps": total_apps,
        "active_apps": active_apps,
        "unused_apps": unused_apps,
        "dev_mode_apps": dev_apps,
        "store_apps": store_apps,
        "total_apps_bytes": total_bytes,
        "duplicate_titles": duplicate_titles,
    }
    diag["alerts"] = alerts


def diagnose_tizen(target: dict, local_ips: list) -> dict:
    ip = target["ip"]
    diag = {
        "id": target["id"],
        "label": target["label"],
        "platform": "tizen",
        "platform_label": "Samsung Tizen",
        "ip": ip,
        "mac": target["mac"],
        "configured": bool(ip),
        "online": False,
        "latency_ms": None,
        "device_name": target["label"],
        "model_name": "",
        "model_code": "",
        "os_version": "Tizen",
        "resolution": "",
        "cpu_arch": "",
        "power_state": "offline",
        "developer_mode": False,
        "developer_ip": "",
        "sdb_connected": False,
        "adb_connected": False,
        "open_ports": [],
        "ram_used_mb": None,
        "ram_total_mb": None,
        "ram_used_percent": None,
        "storage_used_mb": None,
        "storage_total_mb": None,
        "storage_used_percent": None,
        "apps": [],
        "maintenance_tips": [
            "Assistência do Aparelho: Configurações → Suporte → Assistência do Aparelho → Iniciar.",
            "Limpar cache sem perder logins: Gerenciar Armazenamento → App → Ver Detalhes → Limpar Cache.",
            "Cold Reboot (limpa 100% da RAM): segure Power no controle por ~5s até reiniciar com logo Samsung.",
            "Aliviar Smart Hub: desative 'Execução automática do Smart Hub' e anúncios em Geral e Privacidade.",
        ],
    }

    if not ip:
        compute_health_and_alerts(diag, local_ips)
        return diag

    online, lat = ping_host(ip)
    diag["online"] = online
    diag["latency_ms"] = lat

    # Checa portas em paralelo
    ports_to_check = [8001, 8002, 26101]
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as ex:
        results = list(ex.map(lambda p: (p, tcp_port_open(ip, p, 0.8)), ports_to_check))
    diag["open_ports"] = [p for p, ok in results if ok]
    if diag["open_ports"]:
        diag["online"] = True

    # Consulta API REST Samsung :8001
    if 8001 in diag["open_ports"]:
        try:
            with urllib.request.urlopen(f"http://{ip}:8001/api/v2/", timeout=3) as resp:
                info = json.loads(resp.read().decode("utf-8", errors="ignore"))
            dev = info.get("device", {})
            diag["device_name"] = dev.get("name") or info.get("name") or target["label"]
            diag["model_name"] = dev.get("modelName", "")
            diag["model_code"] = dev.get("model", "")
            diag["resolution"] = dev.get("resolution", "")
            diag["power_state"] = dev.get("PowerState", "on")
            diag["developer_mode"] = str(dev.get("developerMode", "0")) == "1"
            diag["developer_ip"] = dev.get("developerIP", "")
            if not diag["mac"] and dev.get("wifiMac"):
                diag["mac"] = dev.get("wifiMac", "").lower()
        except Exception:
            pass

    # Consulta profunda via SDB :26101 se estiver aberto
    if 26101 in diag["open_ports"]:
        try:
            with SdbClient(ip, timeout=6.0) as sdb:
                caps = sdb.capabilities()
                diag["sdb_connected"] = True
                pver = caps.get("platform_version", "")
                if pver:
                    diag["os_version"] = f"Tizen {pver}"
                diag["cpu_arch"] = caps.get("cpu_arch", "")
                raw_apps = sdb.shell("0 vd_applist", seconds=8.0)
                apps = parse_vd_applist(raw_apps)
                apps.sort(key=lambda a: (-a["use_count"], -a["size_bytes"], a["title"].lower()))
                diag["apps"] = apps
        except Exception:
            diag["sdb_connected"] = False

    compute_health_and_alerts(diag, local_ips)
    return diag


def diagnose_android_tv(target: dict, local_ips: list) -> dict:
    ip = target["ip"]
    adb_port = target.get("adb_port") or "5555"
    try:
        adb_port_int = int(adb_port)
    except ValueError:
        adb_port_int = 5555

    diag = {
        "id": target["id"],
        "label": target["label"],
        "platform": "android_tv",
        "platform_label": "Google TV / Android TV",
        "ip": ip,
        "mac": target["mac"],
        "configured": bool(ip),
        "online": False,
        "latency_ms": None,
        "device_name": target["label"],
        "model_name": "SEMP Android TV",
        "model_code": "",
        "os_version": "Android TV / Google TV",
        "resolution": "",
        "cpu_arch": "",
        "power_state": "offline",
        "developer_mode": False,
        "developer_ip": "",
        "sdb_connected": False,
        "adb_connected": False,
        "open_ports": [],
        "ram_used_mb": None,
        "ram_total_mb": None,
        "ram_used_percent": None,
        "storage_used_mb": None,
        "storage_total_mb": None,
        "storage_used_percent": None,
        "apps": [],
        "maintenance_tips": [
            "Ativar ADB Wi-Fi: Configurações → Preferências do dispositivo → Sobre → clique 7x em 'Versão/Compilação' → Opções do desenvolvedor → Depuração USB.",
            "Limpar cache de todos os apps: Configurações → Armazenamento → Dados em cache → OK (ou pelo botão 'Limpar Cache' quando ADB estiver ativo).",
            "Reduzir animações: em Opções do desenvolvedor, mude as 3 escalas de animação para 0.5x ou Desligada.",
            "Cold Reboot: Configurações → Preferências do dispositivo → Sobre → Reiniciar.",
        ],
    }

    if not ip:
        compute_health_and_alerts(diag, local_ips)
        return diag

    online, lat = ping_host(ip)
    diag["online"] = online
    diag["latency_ms"] = lat

    ports_to_check = [adb_port_int, 6466, 6467, 8008, 8009]
    with concurrent.futures.ThreadPoolExecutor(max_workers=5) as ex:
        results = list(ex.map(lambda p: (p, tcp_port_open(ip, p, 0.8)), ports_to_check))
    diag["open_ports"] = [p for p, ok in results if ok]
    if diag["open_ports"]:
        diag["online"] = True
        diag["power_state"] = "on"

    # Google Cast Eureka info (porta 8008), quando exposta
    if 8008 in diag["open_ports"]:
        try:
            with urllib.request.urlopen(f"http://{ip}:8008/setup/eureka_info", timeout=2.5) as resp:
                eu = json.loads(resp.read().decode("utf-8", errors="ignore"))
            if eu.get("name"):
                diag["device_name"] = eu["name"]
            eu_mac = eu.get("mac_address", "")
            if eu_mac and eu_mac != "00:00:00:00:00:00" and not diag["mac"]:
                diag["mac"] = eu_mac.lower()
            model = (eu.get("detail") or {}).get("model_name") or eu.get("model_name")
            if model:
                diag["model_name"] = model
            cast_rev = eu.get("cast_build_revision", "")
            if cast_rev:
                diag["os_version"] = f"Google/Android TV (Cast {cast_rev})"
            uptime_s = eu.get("uptime")
            if isinstance(uptime_s, (int, float)) and uptime_s > 0:
                mins = int(uptime_s // 60)
                hrs, rem_m = divmod(mins, 60)
                diag["power_state"] = f"on (uptime {hrs}h{rem_m:02d}m)" if hrs > 0 else f"on (uptime {rem_m}m)"
        except Exception:
            pass

    # Diagnóstico profundo via ADB quando porta 5555 estiver aberta e adb instalado
    adb_bin = shutil.which("adb")
    if adb_port_int in diag["open_ports"] and adb_bin:
        diag["developer_mode"] = True
        serial = f"{ip}:{adb_port_int}"
        try:
            subprocess.run([adb_bin, "connect", serial], capture_output=True, text=True, timeout=4)
            state = subprocess.run(
                [adb_bin, "-s", serial, "get-state"], capture_output=True, text=True, timeout=3
            )
            if state.returncode == 0 and "device" in state.stdout:
                diag["adb_connected"] = True

                def adb_sh(cmd: str, t: float = 4.0) -> str:
                    r = subprocess.run(
                        [adb_bin, "-s", serial, "shell", cmd],
                        capture_output=True,
                        text=True,
                        timeout=t,
                    )
                    return r.stdout.strip() if r.returncode == 0 else ""

                model = adb_sh("getprop ro.product.model")
                brand = adb_sh("getprop ro.product.brand")
                android_ver = adb_sh("getprop ro.build.version.release")
                abi = adb_sh("getprop ro.product.cpu.abi")
                wm = adb_sh("wm size")
                if model:
                    diag["model_name"] = f"{brand} {model}".strip() if brand else model
                if android_ver:
                    diag["os_version"] = f"Android TV {android_ver}"
                if abi:
                    diag["cpu_arch"] = abi
                m_res = re.search(r"(\d+x\d+)", wm)
                if m_res:
                    diag["resolution"] = m_res.group(1)

                # RAM
                meminfo = adb_sh("cat /proc/meminfo")
                m_tot = re.search(r"MemTotal:\s+(\d+)\s+kB", meminfo)
                m_avl = re.search(r"MemAvailable:\s+(\d+)\s+kB", meminfo)
                if m_tot and m_avl:
                    tot_mb = int(m_tot.group(1)) / 1024.0
                    avl_mb = int(m_avl.group(1)) / 1024.0
                    used_mb = max(0.0, tot_mb - avl_mb)
                    diag["ram_total_mb"] = round(tot_mb, 1)
                    diag["ram_used_mb"] = round(used_mb, 1)
                    diag["ram_used_percent"] = round((used_mb / tot_mb) * 100.0, 1) if tot_mb > 0 else 0.0

                # Armazenamento /data
                df_out = adb_sh("df -k /data | tail -n 1")
                parts = df_out.split()
                if len(parts) >= 5 and parts[1].isdigit() and parts[2].isdigit():
                    tot_mb = int(parts[1]) / 1024.0
                    used_mb = int(parts[2]) / 1024.0
                    diag["storage_total_mb"] = round(tot_mb, 1)
                    diag["storage_used_mb"] = round(used_mb, 1)
                    diag["storage_used_percent"] = round((used_mb / tot_mb) * 100.0, 1) if tot_mb > 0 else 0.0

                # Apps instalados (terceiros)
                pkgs_raw = adb_sh("pm list packages -3", t=6.0)
                apps = []
                for line in pkgs_raw.splitlines():
                    if not line.startswith("package:"):
                        continue
                    pkg = line.split("package:", 1)[1].strip()
                    if not pkg:
                        continue
                    short_name = pkg.split(".")[-1].replace("_", " ").title()
                    apps.append(
                        {
                            "title": short_name,
                            "app_id": pkg,
                            "package_name": pkg,
                            "hub_id": pkg,
                            "version": "",
                            "install_date": "",
                            "size_bytes": 0,
                            "use_count": 1,
                            "is_dev_mode": True,
                            "is_removable": True,
                            "source": "Android TV (ADB)",
                        }
                    )
                apps.sort(key=lambda a: a["title"].lower())
                diag["apps"] = apps
        except Exception:
            diag["adb_connected"] = False

    compute_health_and_alerts(diag, local_ips)
    return diag


# =============================================================================
# Ações Remotas (Launch, Kill, Uninstall, Install, Clear Cache, Keys)
# =============================================================================


def tizen_send_key(ip: str, key: str) -> None:
    if not re.match(r"^KEY_[A-Z0-9_]+$", key):
        raise ValueError(f"Tecla Samsung inválida: {key}")
    app_name = base64.b64encode(b"WorkstationHub").decode("ascii")
    path = f"/api/v2/channels/samsung.remote.control?name={app_name}"
    ws_key = base64.b64encode(os.urandom(16)).decode("ascii")
    with socket.create_connection((ip, 8001), timeout=4) as sock:
        handshake = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {ip}:8001\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {ws_key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n"
        )
        sock.sendall(handshake.encode("ascii"))
        resp = sock.recv(2048).decode("utf-8", errors="ignore")
        if "101" not in resp:
            raise RuntimeError(
                f"Handshake rejeitado (confirme o popup na TV ou use porta segura): {resp.splitlines()[0] if resp else ''}"
            )
        payload = json.dumps(
            {
                "method": "ms.remote.control",
                "params": {
                    "Cmd": "Click",
                    "DataOfCmd": key,
                    "Option": "false",
                    "TypeOfRemote": "SendRemoteKey",
                },
            }
        ).encode("utf-8")
        mask = os.urandom(4)
        header = bytearray([0x81])
        length = len(payload)
        if length < 126:
            header.append(0x80 | length)
        else:
            header.append(0x80 | 126)
            header.extend(struct.pack("!H", length))
        header.extend(mask)
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
        sock.sendall(bytes(header) + masked)
    print(f"[OK] Tecla {key} enviada para {ip}.")


def tizen_launch_app(ip: str, app_arg: str) -> None:
    # Se for numérico (hub_id da Samsung Store), usa REST API :8001 (funciona sem SDB!)
    if app_arg.isdigit():
        req = urllib.request.Request(
            f"http://{ip}:8001/api/v2/applications/{app_arg}", data=b"", method="POST"
        )
        with urllib.request.urlopen(req, timeout=5) as resp:
            print(f"[OK] App {app_arg} acionado via REST API ({resp.status}).")
        return

    # Caso contrário, tenta SDB `0 was_execute`
    with SdbClient(ip, timeout=8.0) as sdb:
        out = sdb.shell(f"0 was_execute {app_arg}", r"launched|spend time", 15.0).strip()
        if "failed" in out.lower():
            raise RuntimeError(f"Falha ao abrir {app_arg}: {out}")
        print(f"[OK] App {app_arg} aberto via SDB.\n{out}")


def tizen_kill_app(ip: str, pkg: str) -> None:
    with SdbClient(ip, timeout=8.0) as sdb:
        out = sdb.shell(f"0 kill {pkg}", r"spend time", 10.0).strip()
        print(f"[OK] Comando de encerramento enviado para {pkg}.\n{out}")


def tizen_uninstall_app(ip: str, pkg: str) -> None:
    with SdbClient(ip, timeout=10.0) as sdb:
        out = sdb.shell(f"0 vd_appuninstall {pkg}", r"spend time", 45.0).strip()
        if not re.search(r"uninstall completed", out, re.I):
            raise RuntimeError(
                f"O Tizen recusou desinstalar '{pkg}' via SDB (apps da Samsung Store só podem ser removidos pelo controle em Apps → Configurações).\nResposta: {out}"
            )
        print(f"[OK] App {pkg} desinstalado via SDB.")


def tizen_install_wgt(ip: str, wgt_path: str) -> None:
    if not os.path.isfile(wgt_path):
        raise FileNotFoundError(f"Arquivo .wgt não encontrado: {wgt_path}")
    with zipfile.ZipFile(wgt_path) as z:
        names = z.namelist()
        if "author-signature.xml" not in names:
            raise ValueError("O pacote .wgt não está assinado (author-signature.xml ausente).")
        manifest = z.read("config.xml").decode("utf-8", errors="replace")
    m_pkg = re.search(r'<tizen:application[^>]*\bpackage="([^"]+)"', manifest)
    m_id = re.search(r'<tizen:application[^>]*\bid="([^"]+)"', manifest)
    if not m_pkg or not m_id:
        raise ValueError("config.xml inválido dentro do pacote .wgt.")
    pkg, app_id = m_pkg.group(1), m_id.group(1)

    with open(wgt_path, "rb") as f:
        data = f.read()

    with SdbClient(ip, timeout=12.0) as sdb:
        caps = sdb.capabilities()
        default_dir = (
            "/opt/usr/apps/tmp"
            if caps.get("platform_version", "").startswith("2.")
            else "/home/owner/share/tmp/sdk_tools"
        )
        remote = caps.get("sdk_toolpath", default_dir).rstrip("/") + "/" + os.path.basename(wgt_path)
        print(f"[INFO] Enviando {os.path.basename(wgt_path)} ({len(data) // 1024} KB) para {ip}...")
        sdb.push(remote, data)
        print(f"[INFO] Instalando pacote {pkg}...")
        out = sdb.shell(f"0 vd_appinstall {pkg} {remote}", r"spend time", 120.0).strip()
        if not re.search(r"install completed", out, re.I):
            raise RuntimeError(f"Instalação falhou na TV:\n{out}")
        sdb.shell(f"0 was_execute {app_id}", r"launched|spend time", 15.0)
        print(f"[OK] Pacote {app_id} instalado e aberto na TV!")


def run_adb(ip: str, port: str, args: list, timeout: int = 30) -> str:
    adb_bin = shutil.which("adb")
    if not adb_bin:
        raise RuntimeError("Ferramenta 'adb' não instalada no sistema (sudo apt install adb).")
    serial = f"{ip}:{port or '5555'}"
    subprocess.run([adb_bin, "connect", serial], capture_output=True, text=True, timeout=5)
    proc = subprocess.run(
        [adb_bin, "-s", serial] + args, capture_output=True, text=True, timeout=timeout
    )
    if proc.returncode != 0:
        raise RuntimeError((proc.stderr or proc.stdout).strip() or "Falha na execução ADB.")
    return proc.stdout.strip()


def print_human_report(reports: list) -> None:
    for r in reports:
        status = "ONLINE" if r["online"] else ("NÃO CONFIGURADA" if not r["configured"] else "OFFLINE")
        lat = f"{r['latency_ms']:.1f} ms" if r.get("latency_ms") is not None else "—"
        print("=" * 78)
        print(f"📺 {r['label']} [{r['id']}] · {r['platform_label']} · {status} (Saúde: {r['health_score']}/100)")
        print("=" * 78)
        print(f"  IP / MAC       : {r['ip'] or '—'} / {r['mac'] or '—'} (Latência: {lat})")
        print(f"  Modelo / OS    : {r['model_name'] or '—'} · {r['os_version']} · {r['resolution'] or '—'}")
        print(f"  Energia / Dev  : {r['power_state']} · Modo Dev={'Sim' if r['developer_mode'] else 'Não'} · Portas={r['open_ports']}")
        if r.get("ram_total_mb"):
            print(f"  RAM            : {r['ram_used_mb']:.0f} / {r['ram_total_mb']:.0f} MB ({r['ram_used_percent']:.1f}%)")
        if r.get("storage_total_mb"):
            print(f"  Armazenamento  : {r['storage_used_mb']:.0f} / {r['storage_total_mb']:.0f} MB ({r['storage_used_percent']:.1f}%)")
        s = r["summary"]
        print(
            f"  Apps           : {s['total_apps']} total | {s['active_apps']} ativos | {s['unused_apps']} sem uso | "
            f"{s['dev_mode_apps']} Dev Mode | {s['total_apps_bytes'] / (1024 * 1024):.1f} MB"
        )
        if r["alerts"]:
            print("  Alertas:")
            for al in r["alerts"]:
                print(f"    - [{al['level'].upper()}] {al['title']}: {al['detail']}")
        if r["apps"]:
            print("  Top Apps:")
            for a in r["apps"][:10]:
                mb = a["size_bytes"] / (1024 * 1024)
                print(f"    • {a['title']:28s} | {mb:6.1f} MB | usos={a['use_count']:4d} | {a['source']} ({a['app_id']})")
        print()


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Diagnóstico e gerenciamento de Smart TVs (Samsung Tizen + SEMP Google/Android TV)."
    )
    parser.add_argument(
        "--target",
        choices=["tv", "projector", "semp", "all"],
        default="all",
        help="Alvo da operação (tv, projector, semp ou all).",
    )
    parser.add_argument(
        "--action",
        choices=["diagnose", "launch", "kill", "uninstall", "install", "clear-cache", "wol", "key"],
        default="diagnose",
        help="Ação a executar.",
    )
    parser.add_argument("--app", default="", help="ID/pacote do app (para launch, kill, uninstall).")
    parser.add_argument("--package", default="", help="Caminho do pacote .wgt ou .apk (para install).")
    parser.add_argument("--key", default="", help="Tecla remota (ex.: KEY_POWER, KEY_VOLUP).")
    parser.add_argument("--json", action="store_true", help="Emite saída estruturada em JSON (diagnose).")
    parser.add_argument("--env", default="", help="Caminho opcional do arquivo .env.")
    args = parser.parse_args()

    script_dir = os.path.dirname(os.path.abspath(__file__))
    env_path = args.env or os.path.abspath(os.path.join(script_dir, "..", "..", ".env"))
    env = load_env(env_path)
    targets = get_targets_from_env(env)
    local_ips = get_local_ips()

    if args.action == "diagnose":
        selected = [targets["tv"], targets["projector"], targets["semp"]] if args.target == "all" else [targets[args.target]]
        with concurrent.futures.ThreadPoolExecutor(max_workers=len(selected)) as ex:
            futs = [
                ex.submit(
                    diagnose_tizen if t["platform"] == "tizen" else diagnose_android_tv,
                    t,
                    local_ips,
                )
                for t in selected
            ]
            reports = [f.result() for f in futs]

        if args.json:
            payload = {
                "timestamp": time.strftime("%Y-%m-%d %H:%M:%S"),
                "local_ips": local_ips,
                "devices": reports,
            }
            print(json.dumps(payload, ensure_ascii=False))
        else:
            print_human_report(reports)
        return 0

    if args.target == "all":
        print("[!] Escolha um alvo específico (--target tv|projector|semp) para ações remotas.", file=sys.stderr)
        return 2

    target = targets[args.target]
    try:
        if args.action == "wol":
            send_wol(target["mac"])
            return 0

        ip = validate_ip(target["ip"])
        if target["platform"] == "tizen":
            if args.action == "key":
                tizen_send_key(ip, args.key)
            elif args.action == "launch":
                if not args.app:
                    raise ValueError("Informe --app <tizen_id ou hub_id>.")
                tizen_launch_app(ip, args.app)
            elif args.action == "kill":
                if not args.app:
                    raise ValueError("Informe --app <package_name>.")
                tizen_kill_app(ip, args.app)
            elif args.action == "uninstall":
                if not args.app:
                    raise ValueError("Informe --app <package_name>.")
                tizen_uninstall_app(ip, args.app)
            elif args.action == "install":
                if not args.package:
                    raise ValueError("Informe --package <caminho/arquivo.wgt>.")
                tizen_install_wgt(ip, args.package)
            elif args.action == "clear-cache":
                print(
                    "[INFO] O Samsung Tizen bloqueia limpeza de cache remota via SDB.\n"
                    "Use na TV: Configurações → Suporte → Assistência do Aparelho → Gerenciar Armazenamento → Limpar Cache,\n"
                    "e finalize com Cold Reboot (segurar Power no controle por ~5s)."
                )
        else:
            port = target["adb_port"] or "5555"
            if args.action == "key":
                code = ANDROID_KEYMAP.get(args.key)
                if not code:
                    raise ValueError(f"Tecla não mapeada para Android TV: {args.key}")
                run_adb(ip, port, ["shell", "input", "keyevent", code])
                print(f"[OK] Tecla {args.key} (keyevent {code}) enviada para {ip}:{port}.")
            elif args.action == "launch":
                if not args.app:
                    raise ValueError("Informe --app <package_name>.")
                out = run_adb(
                    ip,
                    port,
                    ["shell", "monkey", "-p", args.app, "-c", "android.intent.category.LAUNCHER", "1"],
                )
                print(f"[OK] App {args.app} iniciado via ADB.\n{out}")
            elif args.action == "kill":
                if not args.app:
                    raise ValueError("Informe --app <package_name>.")
                run_adb(ip, port, ["shell", "am", "force-stop", args.app])
                print(f"[OK] App {args.app} encerrado via ADB.")
            elif args.action == "uninstall":
                if not args.app:
                    raise ValueError("Informe --app <package_name>.")
                out = run_adb(ip, port, ["uninstall", args.app])
                print(f"[OK] App {args.app} desinstalado via ADB: {out}")
            elif args.action == "install":
                if not args.package or not os.path.isfile(args.package):
                    raise FileNotFoundError("Informe um caminho válido em --package <arquivo.apk>.")
                out = run_adb(ip, port, ["install", "-r", args.package], timeout=120)
                print(f"[OK] APK instalado via ADB: {out}")
            elif args.action == "clear-cache":
                out = run_adb(ip, port, ["shell", "pm", "trim-caches", "999999999999"])
                print(f"[OK] Limpeza global de cache executada via ADB na TV SEMP.\n{out}")
    except Exception as exc:
        print(f"[ERRO] {exc}", file=sys.stderr)
        return 1

    return 0


if __name__ == "__main__":
    sys.exit(main())
