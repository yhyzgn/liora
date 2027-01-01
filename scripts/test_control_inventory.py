"""Verify the control inventory against small synthetic inputs.

The fixtures catch parsing and drift bugs without needing a Rust toolchain.
"""

from pathlib import Path
import json
import tempfile
import unittest
from unittest.mock import patch

import control_inventory as inventory


class ControlInventoryTest(unittest.TestCase):
    def test_module_identity_survives_line_changes(self):
        source = 'pub mod input;\n#[cfg(feature = "demo")]\npub mod optional;\n'
        modules = inventory.public_modules("// inserted\n" + source)
        self.assertEqual(modules, {"input": (2, None), "optional": (4, "demo")})
        # Drift names the added and removed entries even if the count is unchanged.
        with self.assertRaisesRegex(ValueError, "missing \\['optional'\\], stale \\['deleted'\\]"):
            inventory.require_same_modules(set(modules), {"input", "deleted"})
        inventory.require_same_modules(set(modules), {"input", "optional"})

    def test_plan_marks_do_not_change_the_inventory(self):
        row = '| MARK `input` · L97 | Input states | Latency |'
        plan = '### D Input (1)\n' + row + '\n### L Deferred\n- [x] `markdown`\n'
        for mark in ("☐", "☑", "✅", "[x]", "[ ]"):
            with self.subTest(mark=mark):
                self.assertEqual(inventory.plan_sections(plan.replace("MARK", mark)), {
                    ("D", "Input"): [("input", "Input states", "Latency")],
                    ("L", "Deferred"): [("markdown", "后置", "独立计划")],
                })

    def test_current_rustdoc_resolves_linked_variants_and_inherent_methods(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            module = root / "liora_components/popover"
            core = root / "liora_core/popper"
            module.mkdir(parents=True)
            core.mkdir(parents=True)
            # Nested field and associated method anchors are not variants.
            (core / "enum.Placement.html").write_text(
                '<section id="variant.TopStart"><span id="variant.TopStart.field.offset">'
                '<section id="variant.Bottom"><h4 id="method.place">', encoding="utf-8"
            )
            (module / "sidebar-items.js").write_text(
                'window.SIDEBAR_ITEMS = ' + json.dumps({"struct": ["PopoverView"]}) + ';', encoding="utf-8"
            )
            (module / "struct.PopoverView.html").write_text(
                '<h2 id="implementations">'
                '<h4 id="method.width_sm"><h4 id="method.close_on_escape">'
                '<a href="../../liora_core/popper/enum.Placement.html">Placement</a>'
                '<h2 id="trait-implementations"><section id="impl-Render-for-PopoverView">'
                '<h4 id="method.width_lg">', encoding="utf-8"
            )
            (module / "struct.Old.html").write_text('<a href="../enum.Stale.html">', encoding="utf-8")
            self.assertEqual(inventory.module_api(module), (
                ["PopoverView"], [], ["PopoverView::width_sm"], ["PopoverView::close_on_escape"],
                [("Placement", ["TopStart", "Bottom"])],
            ))

    def test_plain_placement_in_signature_uses_core_variants_only(self):
        with tempfile.TemporaryDirectory() as temp:
            module = Path(temp) / "liora_components/tooltip"
            core = Path(temp) / "liora_core/popper"
            module.mkdir(parents=True)
            core.mkdir(parents=True)
            (core / "enum.Placement.html").write_text('<section id="variant.Right">', encoding="utf-8")
            (module / "sidebar-items.js").write_text(
                'window.SIDEBAR_ITEMS = {"struct":["Tooltip"]};', encoding="utf-8"
            )
            # Only real signature parameters count, never an example in prose.
            page = module / "struct.Tooltip.html"
            page.write_text('<h2 id="implementations"><p>example: Placement)</p>', encoding="utf-8")
            self.assertEqual(inventory.module_api(module)[-1], [])
            page.write_text(
                '<h2 id="implementations"><h4 class="code-header">pub fn '
                '<a href="#method.placement">placement</a>(self, p: Placement) -&gt; Self</h4>',
                encoding="utf-8",
            )
            self.assertEqual(inventory.module_api(module)[-1], [("Placement", ["Right"])])

    def test_gallery_compositions_and_icon_prefix(self):
        registry = '''
            pub fn registry() -> Vec<DemoEntry> {
                let entries = vec![
                    DemoEntry { name: "Icon 图标",
                        render: icon_demo::render,
                    },
                    DemoEntry { name: "Icon Libraries 图标库",
                        render: icon_libraries_demo::render,
                    },
                    DemoEntry { name: "Composer 编辑器",
                        render: |cx| composer_demo::render(cx).into(),
                    },
                ];
            }
        '''
        entries = inventory.gallery_registry(registry)
        # A composition is labelled as such and retains the real host renderer.
        self.assertEqual(inventory.scene_for("candidate_bar", entries), (
            ("Composer 编辑器", "|cx| composer_demo::render(cx).into()"), "composer", True,
        ))
        self.assertEqual(inventory.scene_for("icon", entries), (("Icon 图标", "icon_demo::render"), "icon", False))
        self.assertEqual(entries["Icon Libraries"][1], "icon_libraries_demo::render")

    def test_test_index_requires_a_real_test_attribute(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            suite = root / "suite.rs"
            suite.write_text('use liora_components::Input;\n#[gpui::test(iterations = 3)]\nfn submit() {}', encoding="utf-8")
            helper = root / "helper.rs"
            helper.write_text('use liora_components::Input; fn helper() {}', encoding="utf-8")
            self.assertEqual(inventory.test_index([suite, helper])["Input"], {suite})

    def test_standalone_comments_do_not_register_controls_or_tests(self):
        with tempfile.TemporaryDirectory() as temp:
            suite = Path(temp) / "layout.rs"
            # A mounted tree in a layout test does not imply Tree coverage.
            suite.write_text(
                '//! Layout tests\n#[test]\nfn check() {\n    // Mount the tree.\n'
                '    let url = "https://example.org"; Grid::new(); // live code\n}',
                encoding="utf-8",
            )
            helper = Path(temp) / "helper.rs"
            helper.write_text('use controls::Tree;\n    // #[test]\nfn helper() {}', encoding="utf-8")
            index = inventory.test_index([suite, helper])
            self.assertNotIn("tree", index)
            self.assertNotIn("Tree", index)
            self.assertNotIn("Layout", index)
            self.assertEqual(index["Grid"], {suite})

    def test_check_reports_drift_without_overwriting(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            report = root / "report.md"
            argv = ["control_inventory.py", "--write", "--doc-root", str(root)]
            # Exercise the CLI modes with a stand-in for generated Rustdoc data.
            with patch.object(inventory, "ROOT", root), patch.object(inventory, "REPORT", report), \
                 patch.object(inventory, "generate", return_value="current\n"), \
                 patch("sys.argv", argv), patch("builtins.print") as output:
                self.assertEqual(inventory.main(), 0)
                argv[1] = "--check"
                self.assertEqual(inventory.main(), 0)
                report.write_text("stale\n", encoding="utf-8")
                self.assertEqual(inventory.main(), 1)
                self.assertEqual(report.read_text(encoding="utf-8"), "stale\n")
                self.assertIn("has drifted", output.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
