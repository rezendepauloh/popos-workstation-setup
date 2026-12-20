import os
import unittest


REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
PRINTER_SERVICE = os.path.join(
    REPO_ROOT, "workstation-hub", "src", "services", "printer_service.rs"
)
PRINTER_VIEW = os.path.join(
    REPO_ROOT, "workstation-hub", "src", "views", "printer.rs"
)
APP_RS = os.path.join(REPO_ROOT, "workstation-hub", "src", "app.rs")
ENV_EXAMPLE = os.path.join(REPO_ROOT, ".env.example")


class TestPrinterIntegration(unittest.TestCase):
    def test_printer_files_exist(self):
        self.assertTrue(os.path.isfile(PRINTER_SERVICE), "printer_service.rs deve existir")
        self.assertTrue(os.path.isfile(PRINTER_VIEW), "views/printer.rs deve existir")

    def test_printer_service_has_no_hardcoded_ip(self):
        with open(PRINTER_SERVICE, "r", encoding="utf-8") as f:
            content = f.read()
        self.assertNotIn("192.168.0.54", content)
        self.assertIn("PRINTER_HOST", content)
        self.assertIn("PRINTER_QUEUE", content)
        self.assertIn("PRINTER_IPP_URI", content)
        self.assertIn("parse_ipptool_attributes", content)
        self.assertIn("parse_scanimage_devices", content)

    def test_app_rs_registers_printer_tab(self):
        with open(APP_RS, "r", encoding="utf-8") as f:
            content = f.read()
        self.assertIn("Page::Printer", content)
        self.assertIn("Message::PrinterRefresh", content)
        self.assertIn("views::printer::view", content)

    def test_env_example_documents_printer_vars(self):
        with open(ENV_EXAMPLE, "r", encoding="utf-8") as f:
            content = f.read()
        for key in ("PRINTER_LABEL", "PRINTER_QUEUE", "PRINTER_HOST", "PRINTER_IPP_URI"):
            self.assertIn(f"{key}=", content)


if __name__ == "__main__":
    unittest.main()
