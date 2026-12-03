# -*- coding: utf-8 -*-
"""
Testes Unitários: Integridade da Documentação (Docs/) & Utilitários (Samsung TV Remote, Daemons Auxiliares)
Garante que:
1. Todos os guias e issues em Docs/guias/ e Docs/issues/ estejam indexados em Docs/README.md e README.md.
2. O utilitário util/remote-devices/samsung_tv_remote.py valide corretamente IP, MAC, .env e Wake-on-LAN.
3. Os daemons auxiliares espanso-indicator.py e form_runner.py existam, sejam executáveis e válidos.
"""

import glob
import importlib.util
import os
import tempfile
import unittest
from unittest.mock import MagicMock, patch

ROOT_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DOCS_DIR = os.path.join(ROOT_DIR, "Docs")
SAMSUNG_REMOTE_PATH = os.path.join(
    ROOT_DIR, "util", "remote-devices", "samsung_tv_remote.py"
)


def _load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class TestDocsAndUtils(unittest.TestCase):
    """Valida integridade dos índices de documentação e utilitários standalone."""

    def test_01_all_docs_guides_and_issues_indexed_in_readmes(self):
        """Todo .md em Docs/guias/ e Docs/issues/ deve estar indexado em Docs/README.md e README.md."""
        with open(os.path.join(ROOT_DIR, "README.md"), "r", encoding="utf-8") as f:
            root_readme = f.read()
        with open(os.path.join(DOCS_DIR, "README.md"), "r", encoding="utf-8") as f:
            docs_readme = f.read()

        for subdir in ("guias", "issues"):
            md_files = sorted(glob.glob(os.path.join(DOCS_DIR, subdir, "*.md")))
            self.assertGreater(len(md_files), 0, f"Nenhum .md encontrado em Docs/{subdir}/")
            for filepath in md_files:
                fname = os.path.basename(filepath)
                self.assertIn(
                    fname,
                    docs_readme,
                    f"Documento Docs/{subdir}/{fname} não está indexado em Docs/README.md",
                )
                self.assertIn(
                    fname,
                    root_readme,
                    f"Documento Docs/{subdir}/{fname} não está indexado no README.md raiz",
                )

    def test_02_samsung_tv_remote_validators_and_env_loader(self):
        """samsung_tv_remote.py deve validar IP/MAC corretamente e ignorar symlinks no load_env."""
        mod = _load_module("samsung_tv_remote", SAMSUNG_REMOTE_PATH)

        self.assertEqual(mod.validate_ip("192.168.0.50"), "192.168.0.50")
        self.assertEqual(mod.validate_ip("tv-sala.pk.local"), "tv-sala.pk.local")
        with self.assertRaises(ValueError):
            mod.validate_ip("192.168.0.50; rm -rf /")

        self.assertEqual(mod.validate_mac("AA:BB:CC:DD:EE:FF"), "AA:BB:CC:DD:EE:FF")
        self.assertEqual(mod.validate_mac("aa-bb-cc-dd-ee-ff"), "aa-bb-cc-dd-ee-ff")
        with self.assertRaises(ValueError):
            mod.validate_mac("INVALID-MAC")

        with tempfile.TemporaryDirectory() as tmpdir:
            env_file = os.path.join(tmpdir, ".env")
            with open(env_file, "w", encoding="utf-8") as f:
                f.write('# Comentário\nTV_IP="192.168.0.55"\nTV_MAC=\'AA:BB:CC:DD:EE:FF\'\n')
            parsed = mod.load_env(env_file)
            self.assertEqual(parsed["TV_IP"], "192.168.0.55")
            self.assertEqual(parsed["TV_MAC"], "AA:BB:CC:DD:EE:FF")

            link_path = os.path.join(tmpdir, "link.env")
            os.symlink(env_file, link_path)
            self.assertEqual(mod.load_env(link_path), {})

    def test_03_samsung_tv_remote_wol_magic_packet_format(self):
        """send_wol deve montar o Magic Packet de 102 bytes (6x 0xFF + 16x MAC) e enviar na porta 9."""
        mod = _load_module("samsung_tv_remote", SAMSUNG_REMOTE_PATH)
        mock_sock = MagicMock()
        mock_sock.__enter__.return_value = mock_sock

        with patch("socket.socket", return_value=mock_sock):
            mod.send_wol("AA:BB:CC:DD:EE:FF")

        self.assertTrue(mock_sock.sendto.called)
        payload, addr = mock_sock.sendto.call_args[0]
        self.assertEqual(len(payload), 102)
        self.assertEqual(payload[:6], b"\xff" * 6)
        self.assertEqual(payload[6:], bytes.fromhex("AABBCCDDEEFF") * 16)
        self.assertEqual(addr, ("255.255.255.255", 9))

    def test_04_auxiliary_daemons_exist_and_are_executable(self):
        """espanso-indicator.py e form_runner.py devem existir com permissão executável."""
        for daemon_name in ("espanso-indicator.py", "form_runner.py"):
            path = os.path.join(ROOT_DIR, "scripts", "daemons", daemon_name)
            self.assertTrue(os.path.isfile(path), f"Daemon ausente: {daemon_name}")
            self.assertTrue(os.access(path, os.X_OK), f"Daemon sem permissão +x: {daemon_name}")


if __name__ == "__main__":
    unittest.main()
