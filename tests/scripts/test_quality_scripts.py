import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))

import check_monochrome as mono
import check_offline as offline


class MonochromeRule(unittest.TestCase):
    def test_pure_black_and_white_are_allowed(self):
        css = "a { color: #000; background: #FFFFFF; border: 1px solid rgba(255, 255, 255, 0.1); }"
        self.assertEqual(mono.scan_text(css, "t.css"), [])

    def test_opacity_variants_of_black_and_white_are_allowed(self):
        css = "x { color: rgba(0,0,0,.4); background: rgb(255 255 255 / 0.2); }"
        self.assertEqual(mono.scan_text(css, "t.css"), [])

    def test_coloured_hex_is_rejected(self):
        self.assertTrue(mono.scan_text("a { color: #3366ff; }", "t.css"))
        self.assertTrue(mono.scan_text("a { color: #f00; }", "t.css"))

    def test_grey_hex_is_rejected_because_only_black_and_white_are_theme_colours(self):
        self.assertTrue(mono.scan_text("a { color: #808080; }", "t.css"))

    def test_rgb_with_hue_is_rejected(self):
        self.assertTrue(mono.scan_text("a { color: rgb(10, 20, 30); }", "t.css"))
        self.assertTrue(mono.scan_text("a { color: rgba(255, 0, 0, .5); }", "t.css"))

    def test_other_colour_functions_are_rejected(self):
        self.assertTrue(mono.scan_text("a { color: hsl(200 50% 50%); }", "t.css"))
        self.assertTrue(mono.scan_text("a { color: oklch(0.7 0.1 200); }", "t.css"))

    def test_named_colours_are_rejected_in_colour_properties(self):
        self.assertTrue(mono.scan_text("a { color: red; }", "t.css"))
        self.assertTrue(mono.scan_text('<rect fill="blue"/>', "t.svg"))

    def test_the_real_project_passes(self):
        self.assertEqual(mono.main(), 0)


class OfflineRule(unittest.TestCase):
    def test_remote_urls_are_flagged(self):
        self.assertTrue(offline.find_urls("fetch('https://example.com/x')", "a.ts"))
        self.assertTrue(offline.find_urls("@import url(https://fonts.googleapis.com/css)", "a.css"))
        self.assertTrue(offline.find_urls("new WebSocket('wss://x.example')", "a.ts"))

    def test_local_and_namespace_urls_are_allowed(self):
        self.assertEqual(offline.find_urls('xmlns="http://www.w3.org/2000/svg"', "a.svg"), [])
        self.assertEqual(offline.find_urls("connect-src ipc: http://ipc.localhost", "a.json"), [])

    def test_the_real_project_has_no_remote_urls(self):
        scanned, problems = offline.scan_files()
        self.assertGreater(scanned, 10)
        self.assertEqual(problems, [])


if __name__ == "__main__":
    unittest.main()
