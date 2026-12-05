#!/usr/bin/env python3
"""Testes de padronização de versionamento (SemVer), manifestos e working tree."""

import pathlib
import re
import subprocess
import unittest


REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+$")


class TestVersioning(unittest.TestCase):
    """Valida VERSION (SemVer), sincronização com manifestos e alterações no git."""

    def test_01_version_file_exists_and_is_semver(self):
        version_file = REPO_ROOT / "VERSION"
        self.assertTrue(version_file.is_file(), "Arquivo VERSION não encontrado na raiz.")
        version = version_file.read_text(encoding="utf-8").strip()
        self.assertRegex(
            version,
            SEMVER_RE,
            f"VERSION ('{version}') deve seguir estritamente o formato SemVer X.Y.Z.",
        )

    def test_02_language_manifests_match_version(self):
        version = (REPO_ROOT / "VERSION").read_text(encoding="utf-8").strip()
        cargo_toml = REPO_ROOT / "workstation-hub" / "Cargo.toml"
        self.assertTrue(cargo_toml.is_file(), "workstation-hub/Cargo.toml não encontrado.")

        cargo_text = cargo_toml.read_text(encoding="utf-8")
        match = re.search(r'^version\s*=\s*"([^"]+)"', cargo_text, re.MULTILINE)
        self.assertIsNotNone(match, "Campo version não encontrado em workstation-hub/Cargo.toml.")
        self.assertEqual(
            match.group(1),
            version,
            f"workstation-hub/Cargo.toml ({match.group(1)}) está dessincronizado de VERSION ({version}).",
        )

    def test_03_functional_changes_require_version_bump(self):
        """Se houver alterações funcionais no working tree, VERSION deve estar modificada."""
        git_dir = REPO_ROOT / ".git"
        if not git_dir.exists():
            self.skipTest("Diretório .git ausente; pulando verificação de working tree.")

        res = subprocess.run(
            ["git", "status", "--porcelain"],
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        if res.returncode != 0:
            self.skipTest("git status indisponível.")

        changed_files = []
        for line in res.stdout.splitlines():
            if not line.strip():
                continue
            path = line[3:].strip().strip('"')
            if " -> " in path:
                path = path.split(" -> ", 1)[1]
            changed_files.append(path)

        functional_prefixes = ("scripts/", "workstation-hub/src/", "util/")
        functional_files = {"setup_popos.sh", "Dockerfile"}
        has_functional_change = any(
            f in functional_files or f.startswith(functional_prefixes)
            for f in changed_files
        )

        if has_functional_change:
            self.assertIn(
                "VERSION",
                changed_files,
                "Alterações funcionais detectadas no working tree sem atualização em VERSION.",
            )


if __name__ == "__main__":
    unittest.main()
