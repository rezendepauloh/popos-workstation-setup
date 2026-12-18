# -*- coding: utf-8 -*-
"""
Testes Unitários: Integridade da Documentação (Docs as Code) & Utilitários
Garante que:
1. Todos os documentos em Docs/{guias,issues,planejamento,relatorios}/ estejam indexados em Docs/README.md e README.md.
2. O utilitário util/remote-devices/samsung_tv_remote.py valide corretamente IP, MAC, .env e Wake-on-LAN.
3. Os daemons auxiliares espanso-indicator.py e form_runner.py existam e sejam executáveis.
4. Todos os módulos (scripts/XX_*.sh), daemons (scripts/daemons/*.py), utilitários (util/) e testes (tests/) estejam documentados.
5. Não existam links Markdown relativos quebrados em README.md, AGENTS.md e Docs/**/*.md.
6. Todo arquivo .md em Docs/ possua um título H1 ('# ...') válido para o leitor Wiki do workstation-hub.
"""

import glob
import importlib.util
import os
import re
import subprocess
import tempfile
import unittest
from unittest.mock import MagicMock, patch

ROOT_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DOCS_DIR = os.path.join(ROOT_DIR, "Docs")
SCRIPTS_DIR = os.path.join(ROOT_DIR, "scripts")
DAEMONS_DIR = os.path.join(SCRIPTS_DIR, "daemons")
UTIL_DIR = os.path.join(ROOT_DIR, "util")
TESTS_DIR = os.path.join(ROOT_DIR, "tests")
SAMSUNG_REMOTE_PATH = os.path.join(
    UTIL_DIR, "remote-devices", "samsung_tv_remote.py"
)

_MD_LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")


def _load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _strip_fenced_code_blocks(text):
    """Remove blocos cercados por ``` para evitar falsos positivos em exemplos de código."""
    lines = []
    in_fence = False
    for line in text.splitlines():
        if line.strip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence:
            lines.append(line)
    return "\n".join(lines)


class TestDocsAndUtils(unittest.TestCase):
    """Valida integridade da documentação (Docs as Code) e utilitários standalone."""

    def test_01_all_docs_guides_and_issues_indexed_in_readmes(self):
        """Todo .md e .pt-BR.md em Docs/{guias,issues,planejamento,relatorios}/ deve estar indexado nos READMEs."""
        with open(os.path.join(ROOT_DIR, "README.md"), "r", encoding="utf-8") as f:
            root_readme_en = f.read()
        with open(os.path.join(ROOT_DIR, "README.pt-BR.md"), "r", encoding="utf-8") as f:
            root_readme_pt = f.read()
        with open(os.path.join(DOCS_DIR, "README.md"), "r", encoding="utf-8") as f:
            docs_readme_en = f.read()
        with open(os.path.join(DOCS_DIR, "README.pt-BR.md"), "r", encoding="utf-8") as f:
            docs_readme_pt = f.read()

        for subdir in ("guias", "issues", "planejamento", "relatorios"):
            md_files = sorted(glob.glob(os.path.join(DOCS_DIR, subdir, "*.md")))
            self.assertGreater(len(md_files), 0, f"Nenhum .md encontrado em Docs/{subdir}/")
            for filepath in md_files:
                fname = os.path.basename(filepath)
                if fname.endswith(".pt-BR.md"):
                    en_fname = fname[: -len(".pt-BR.md")] + ".md"
                    self.assertIn(
                        fname,
                        docs_readme_pt,
                        f"Documento Docs/{subdir}/{fname} não está indexado em Docs/README.pt-BR.md",
                    )
                    self.assertTrue(
                        fname in root_readme_pt or en_fname in root_readme_pt,
                        f"Documento Docs/{subdir}/{fname} não está indexado no README.pt-BR.md raiz",
                    )
                else:
                    self.assertIn(
                        fname,
                        docs_readme_en,
                        f"Documento Docs/{subdir}/{fname} não está indexado em Docs/README.md",
                    )
                    self.assertIn(
                        fname,
                        root_readme_en,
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
            path = os.path.join(DAEMONS_DIR, daemon_name)
            self.assertTrue(os.path.isfile(path), f"Daemon ausente: {daemon_name}")
            self.assertTrue(os.access(path, os.X_OK), f"Daemon sem permissão +x: {daemon_name}")

    def test_05_all_modules_daemons_utils_and_tests_documented(self):
        """Todo módulo, daemon, utilitário e arquivo de teste deve estar documentado."""
        with open(os.path.join(ROOT_DIR, "README.md"), "r", encoding="utf-8") as f:
            root_readme = f.read()
        with open(os.path.join(ROOT_DIR, "AGENTS.md"), "r", encoding="utf-8") as f:
            agents_md = f.read()
        with open(
            os.path.join(DOCS_DIR, "guias", "guia_testes_automatizados.md"),
            "r",
            encoding="utf-8",
        ) as f:
            tests_guide = f.read()

        # 1. Módulos scripts/XX_*.sh
        for mod_path in sorted(glob.glob(os.path.join(SCRIPTS_DIR, "[0-9][0-9]_*.sh"))):
            fname = os.path.basename(mod_path)
            self.assertIn(fname, root_readme, f"Módulo scripts/{fname} ausente no README.md")
            self.assertIn(fname, agents_md, f"Módulo scripts/{fname} ausente no AGENTS.md")

        # 2. Daemons scripts/daemons/*.py
        for daemon_path in sorted(glob.glob(os.path.join(DAEMONS_DIR, "*.py"))):
            fname = os.path.basename(daemon_path)
            self.assertIn(fname, root_readme, f"Daemon scripts/daemons/{fname} ausente no README.md")
            self.assertIn(fname, agents_md, f"Daemon scripts/daemons/{fname} ausente no AGENTS.md")

        # 3. Utilitários util/<subdir>/<script>
        for subdir in sorted(os.listdir(UTIL_DIR)):
            sub_path = os.path.join(UTIL_DIR, subdir)
            if not os.path.isdir(sub_path):
                continue
            self.assertIn(f"{subdir}/", agents_md, f"Pasta util/{subdir}/ ausente no AGENTS.md")
            for ext in ("*.sh", "*.py"):
                for util_script in sorted(glob.glob(os.path.join(sub_path, ext))):
                    fname = os.path.basename(util_script)
                    self.assertIn(
                        fname,
                        root_readme,
                        f"Utilitário util/{subdir}/{fname} ausente no README.md",
                    )

        # 4. Arquivos de teste tests/{unit,integration}/test_*.py
        for suite in ("unit", "integration"):
            for test_path in sorted(glob.glob(os.path.join(TESTS_DIR, suite, "test_*.py"))):
                fname = os.path.basename(test_path)
                self.assertIn(
                    fname,
                    tests_guide,
                    f"Teste tests/{suite}/{fname} ausente em Docs/guias/guia_testes_automatizados.md",
                )

    def test_06_no_broken_relative_markdown_links(self):
        """Links Markdown relativos e imagens em README.md, README.pt-BR.md, AGENTS.md e Docs/**/*.md devem existir."""
        md_files = [
            os.path.join(ROOT_DIR, "README.md"),
            os.path.join(ROOT_DIR, "README.pt-BR.md"),
            os.path.join(ROOT_DIR, "AGENTS.md"),
        ] + sorted(glob.glob(os.path.join(DOCS_DIR, "**", "*.md"), recursive=True))

        broken = []
        for md_path in md_files:
            base_dir = os.path.dirname(md_path)
            with open(md_path, "r", encoding="utf-8") as f:
                cleaned = _strip_fenced_code_blocks(f.read())

            for match in _MD_LINK_RE.finditer(cleaned):
                target = match.group(1).strip()
                if (
                    not target
                    or target.startswith(("http://", "https://", "mailto:", "#", "file://"))
                ):
                    continue
                target_path = target.split("#", 1)[0].split("?", 1)[0]
                if not target_path:
                    continue
                resolved = os.path.normpath(os.path.join(base_dir, target_path))
                rel_resolved = os.path.relpath(resolved, ROOT_DIR)
                # Ignora artefatos gitignored/runtime (Logs/, temp/, config/ssl/) ausentes em clones limpos
                if (
                    rel_resolved == "Logs"
                    or rel_resolved.startswith(("Logs/", "Docs/temp/", "temp/", "config/ssl/"))
                    or target_path in ("Logs",)
                ):
                    continue
                if not os.path.exists(resolved):
                    rel_md = os.path.relpath(md_path, ROOT_DIR)
                    broken.append(f"{rel_md} -> {target}")

        self.assertEqual(
            broken,
            [],
            "Links Markdown relativos quebrados encontrados:\n  - " + "\n  - ".join(broken),
        )

    def test_07_all_docs_have_valid_h1_title(self):
        """Todo .md em Docs/ deve conter um título H1 ('# ...') para indexação no Wiki do workstation-hub."""
        md_files = sorted(glob.glob(os.path.join(DOCS_DIR, "**", "*.md"), recursive=True))
        self.assertGreater(len(md_files), 0)
        for md_path in md_files:
            with open(md_path, "r", encoding="utf-8") as f:
                has_h1 = any(line.startswith("# ") and len(line.strip()) > 2 for line in f)
            rel_md = os.path.relpath(md_path, ROOT_DIR)
            self.assertTrue(has_h1, f"Documento sem título H1 ('# ...'): {rel_md}")

    def test_08_env_example_documents_daemon_and_remote_env_vars(self):
        """Variáveis de configuração lidas via os.environ.get() em daemons/utilitários devem constar no .env.example."""
        env_example_path = os.path.join(ROOT_DIR, ".env.example")
        self.assertTrue(os.path.isfile(env_example_path), ".env.example ausente na raiz do repositório.")
        with open(env_example_path, "r", encoding="utf-8") as f:
            env_example = f.read()

        # Ignora variáveis padrão de sistema operacional / XDG / desktop
        system_vars = {
            "HOME", "USER", "PATH", "DISPLAY", "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR", "XDG_CONFIG_HOME", "XDG_DATA_HOME",
            "XDG_CURRENT_DESKTOP", "DBUS_SESSION_BUS_ADDRESS",
            "SUDO_USER", "PKEXEC_UID", "LANG", "LC_ALL", "SHELL",
            "PWD", "TERM", "TZ", "TMPDIR",
        }
        env_get_re = re.compile(r'os\.environ\.get\(\s*["\']([A-Z][A-Z0-9_]+)["\']')

        py_files = sorted(
            glob.glob(os.path.join(DAEMONS_DIR, "*.py"))
            + glob.glob(os.path.join(UTIL_DIR, "**", "*.py"), recursive=True)
        )
        missing = []
        for py_path in py_files:
            with open(py_path, "r", encoding="utf-8") as f:
                content = f.read()
            for var in sorted(set(env_get_re.findall(content))):
                if var in system_vars:
                    continue
                if not re.search(rf"^\s*#?\s*{re.escape(var)}\s*=", env_example, re.MULTILINE):
                    rel_py = os.path.relpath(py_path, ROOT_DIR)
                    missing.append(f"{var} (usada em {rel_py})")

        self.assertEqual(
            missing,
            [],
            "Variáveis de ambiente ausentes no .env.example:\n  - " + "\n  - ".join(missing),
        )

    def test_09_doc_ref_symbols_exist_in_code(self):
        """Referências <!-- doc-ref: arquivo::simbolo --> nos Markdowns devem apontar para símbolos reais."""
        import ast

        doc_ref_re = re.compile(r"<!--\s*doc-ref:\s*([^\s>]+?)\s*-->")
        md_files = [
            os.path.join(ROOT_DIR, "README.md"),
            os.path.join(ROOT_DIR, "AGENTS.md"),
        ] + sorted(glob.glob(os.path.join(DOCS_DIR, "**", "*.md"), recursive=True))

        errors = []
        refs_found = 0
        for md_path in md_files:
            with open(md_path, "r", encoding="utf-8") as f:
                content = re.sub(r"`[^`]+`", "", _strip_fenced_code_blocks(f.read()))
            rel_md = os.path.relpath(md_path, ROOT_DIR)
            for ref in doc_ref_re.findall(content):
                refs_found += 1
                if "::" in ref:
                    rel_file, symbol = ref.split("::", 1)
                else:
                    rel_file, symbol = ref, None
                abs_file = os.path.normpath(os.path.join(ROOT_DIR, rel_file))
                if not os.path.isfile(abs_file):
                    errors.append(f"{rel_md}: arquivo não encontrado em doc-ref '{ref}'")
                    continue
                if not symbol:
                    continue

                with open(abs_file, "r", encoding="utf-8") as sf:
                    src = sf.read()
                if abs_file.endswith(".py"):
                    tree = ast.parse(src, filename=abs_file)
                    defined = {
                        node.name
                        for node in ast.walk(tree)
                        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))
                    }
                    if symbol not in defined:
                        errors.append(f"{rel_md}: símbolo Python '{symbol}' não encontrado em {rel_file}")
                elif abs_file.endswith(".rs"):
                    if not re.search(rf"\b(?:fn|struct|enum|trait|mod|const|type)\s+{re.escape(symbol)}\b", src):
                        errors.append(f"{rel_md}: símbolo Rust '{symbol}' não encontrado em {rel_file}")
                elif abs_file.endswith(".sh"):
                    if not re.search(rf"(?:^|\s)(?:function\s+)?{re.escape(symbol)}\s*\(\)|^{re.escape(symbol)}=", src, re.MULTILINE):
                        errors.append(f"{rel_md}: símbolo Bash '{symbol}' não encontrado em {rel_file}")

        self.assertGreater(refs_found, 0, "Nenhuma referência <!-- doc-ref: ... --> encontrada nos Markdowns.")
        self.assertEqual(
            errors,
            [],
            "Referências doc-ref quebradas:\n  - " + "\n  - ".join(errors),
        )

    def test_10_orchestrator_cli_flags_documented_in_readme(self):
        """Flags CLI (--flag) do setup_popos.sh devem estar documentadas no README.md."""
        with open(os.path.join(ROOT_DIR, "setup_popos.sh"), "r", encoding="utf-8") as f:
            orchestrator = f.read()
        with open(os.path.join(ROOT_DIR, "README.md"), "r", encoding="utf-8") as f:
            readme = f.read()

        # Extrai flags --nome usadas em cases/condicionais do orquestrador
        flags = set(re.findall(r'(?<!\w)(--[a-z][a-z0-9-]+)\b', orchestrator))
        ignored = {"--help"}
        missing = sorted(flag for flag in flags if flag not in ignored and flag not in readme)
        self.assertEqual(
            missing,
            [],
            f"Flags CLI do setup_popos.sh não documentadas no README.md: {missing}",
        )

    def test_11_bilingual_docs_i18n_script_passes(self):
        """scripts/docs/check-docs-i18n.sh deve existir, ser executável e aprovar 100% dos pares EN/PT-BR."""
        script_path = os.path.join(SCRIPTS_DIR, "docs", "check-docs-i18n.sh")
        self.assertTrue(os.path.isfile(script_path), "Script scripts/docs/check-docs-i18n.sh ausente.")
        self.assertTrue(os.access(script_path, os.X_OK), "Script scripts/docs/check-docs-i18n.sh sem permissão +x.")
        res = subprocess.run(
            [script_path],
            cwd=ROOT_DIR,
            capture_output=True,
            text=True,
        )
        self.assertEqual(
            res.returncode,
            0,
            f"Falha em scripts/docs/check-docs-i18n.sh:\n{res.stdout}\n{res.stderr}",
        )


if __name__ == "__main__":
    unittest.main()
