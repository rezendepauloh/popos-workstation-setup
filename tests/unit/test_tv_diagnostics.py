#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Testes Unitários: util/remote-devices/tv_diagnostics.py e variáveis SEMP_REMOTE_TV_* no .env.example.
Valida parsing do `vd_applist` (Tizen SDB), cálculo de score de saúde, detecção de apps duplicados,
host PC IP divergente, suporte multiplataforma (Samsung Tizen + SEMP Google/Android TV) e validações.
"""

import importlib.util
import os
import unittest

BASE_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
TV_DIAG_PATH = os.path.join(BASE_DIR, "util", "remote-devices", "tv_diagnostics.py")
ENV_EXAMPLE_PATH = os.path.join(BASE_DIR, ".env.example")

spec = importlib.util.spec_from_file_location("tv_diagnostics", TV_DIAG_PATH)
tv_diag = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tv_diag)


SAMPLE_VD_APPLIST = """
get app list...
apps count: 3
---------------------------------------------------------------------------------------------
--------------app_id                                =3201907018807-------------
--------------app_title                             =HBO Max-------------
--------------app_version                           =5.0.0-------------
--------------install_date                          =2024-01-10 10:00:00-------------
--------------app_tizen_id                          =5b8c3eb16b.BeamCTVDev-------------
--------------app_package_name                      =5b8c3eb16b-------------
--------------app_size                              =20971520-------------
--------------use_count                             =42-------------
--------------is_removable                          =1-------------
---------------------------------------------------------------------------------------------
--------------app_id                                =3201601007230-------------
--------------app_title                             =HBO Max-------------
--------------app_version                           =1.0.0-------------
--------------install_date                          =2023-05-01 09:00:00-------------
--------------app_tizen_id                          =cj37Ni3qXM.HBONow-------------
--------------app_package_name                      =cj37Ni3qXM-------------
--------------app_size                              =10485760-------------
--------------use_count                             =0-------------
--------------is_removable                          =1-------------
---------------------------------------------------------------------------------------------
--------------app_id                                =AprZAARz4r.Jellyfin-------------
--------------app_title                             =Jellyfin-------------
--------------app_version                           =10.8.0-------------
--------------install_date                          =2025-02-01 12:00:00-------------
--------------app_tizen_id                          =AprZAARz4r.Jellyfin-------------
--------------app_package_name                      =AprZAARz4r-------------
--------------app_size                              =15728640-------------
--------------use_count                             =8-------------
--------------is_removable                          =1-------------
---------------------------------------------------------------------------------------------
"""


class TestTvDiagnostics(unittest.TestCase):
    """Testes unitários do motor de diagnóstico de TVs (Tizen + Android/Google TV)."""

    def test_01_script_exists_and_is_executable(self):
        self.assertTrue(os.path.isfile(TV_DIAG_PATH))
        self.assertTrue(os.access(TV_DIAG_PATH, os.X_OK), "tv_diagnostics.py deve ter chmod +x")

    def test_02_env_example_has_semp_remote_tv_keys(self):
        with open(ENV_EXAMPLE_PATH, "r", encoding="utf-8") as f:
            content = f.read()
        for key in (
            "SEMP_REMOTE_TV_LABEL",
            "SEMP_REMOTE_TV_IP",
            "SEMP_REMOTE_TV_MAC",
            "SEMP_REMOTE_TV_ADB_PORT",
        ):
            self.assertIn(key, content, f"Variável {key} ausente em .env.example")

    def test_03_get_targets_from_env_and_fallback(self):
        env = {
            "REMOTE_TV_LABEL": "Sala TV",
            "REMOTE_TV_IP": "10.0.0.10",
            "REMOTE_PROJECTOR_IP": "10.0.0.11",
            "SEMP_REMOTE_TV_LABEL": "SEMP Monitor",
            "SEMP_REMOTE_TV_IP": "10.0.0.12",
            "SEMP_REMOTE_TV_MAC": "aa:bb:cc:dd:ee:ff",
            "SEMP_REMOTE_TV_ADB_PORT": "5555",
        }
        targets = tv_diag.get_targets_from_env(env)
        self.assertEqual(targets["tv"]["platform"], "tizen")
        self.assertEqual(targets["projector"]["ip"], "10.0.0.11")
        self.assertEqual(targets["semp"]["platform"], "android_tv")
        self.assertEqual(targets["semp"]["label"], "SEMP Monitor")
        self.assertEqual(targets["semp"]["ip"], "10.0.0.12")

        # Fallback para eventual grafia SEMP_REMORTE_TV_*
        fallback_targets = tv_diag.get_targets_from_env({"SEMP_REMORTE_TV_IP": "10.0.0.99"})
        self.assertEqual(fallback_targets["semp"]["ip"], "10.0.0.99")

    def test_04_parse_vd_applist_extracts_store_and_dev_mode_apps(self):
        apps = tv_diag.parse_vd_applist(SAMPLE_VD_APPLIST)
        self.assertEqual(len(apps), 3)

        hbo_new = next(a for a in apps if a["app_id"] == "5b8c3eb16b.BeamCTVDev")
        self.assertEqual(hbo_new["title"], "HBO Max")
        self.assertEqual(hbo_new["use_count"], 42)
        self.assertFalse(hbo_new["is_dev_mode"])
        self.assertEqual(hbo_new["source"], "Samsung Store")

        jellyfin = next(a for a in apps if a["app_id"] == "AprZAARz4r.Jellyfin")
        self.assertTrue(jellyfin["is_dev_mode"])
        self.assertEqual(jellyfin["source"], "Dev Mode (SDB)")
        self.assertEqual(jellyfin["package_name"], "AprZAARz4r")

    def test_05_compute_health_detects_duplicates_and_host_ip_mismatch(self):
        apps = tv_diag.parse_vd_applist(SAMPLE_VD_APPLIST)
        diag = {
            "id": "projector",
            "platform": "tizen",
            "configured": True,
            "online": True,
            "latency_ms": 12.0,
            "developer_mode": True,
            "developer_ip": "10.0.0.200",
            "sdb_connected": True,
            "apps": apps,
        }
        tv_diag.compute_health_and_alerts(diag, ["10.0.0.50"])
        self.assertIn("HBO Max", diag["summary"]["duplicate_titles"])
        self.assertEqual(diag["summary"]["dev_mode_apps"], 1)
        self.assertEqual(diag["summary"]["unused_apps"], 1)
        self.assertLess(diag["health_score"], 90)
        titles = " | ".join(a["title"] for a in diag["alerts"])
        self.assertIn("duplicados", titles.lower())
        self.assertIn("host pc ip", titles.lower())

    def test_06_compute_health_android_tv_without_adb_and_offline(self):
        diag_semp = {
            "id": "semp",
            "platform": "android_tv",
            "configured": True,
            "online": True,
            "latency_ms": 10.0,
            "adb_connected": False,
            "apps": [],
        }
        tv_diag.compute_health_and_alerts(diag_semp, [])
        self.assertEqual(diag_semp["health_score"], 100)
        self.assertTrue(any("ADB" in a["title"] for a in diag_semp["alerts"]))

        diag_off = {
            "id": "tv",
            "platform": "tizen",
            "configured": True,
            "online": False,
            "apps": [],
        }
        tv_diag.compute_health_and_alerts(diag_off, [])
        self.assertEqual(diag_off["health_score"], 0)
        self.assertEqual(diag_off["alerts"][0]["level"], "err")

    def test_07_validators_reject_invalid_inputs(self):
        self.assertEqual(tv_diag.validate_ip("192.168.1.10"), "192.168.1.10")
        with self.assertRaises(ValueError):
            tv_diag.validate_ip("192.168.1.10; rm -rf /")
        self.assertEqual(tv_diag.validate_mac("AA:BB:CC:DD:EE:FF"), "AA:BB:CC:DD:EE:FF")
        with self.assertRaises(ValueError):
            tv_diag.validate_mac("invalid-mac")


if __name__ == "__main__":
    unittest.main()
