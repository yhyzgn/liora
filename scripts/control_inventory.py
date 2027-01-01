#!/usr/bin/env python3
"""Generate or verify the source-backed inventory for control plan 001.

The default build uses stable Rustdoc so re-exports, generated items and Cargo
features follow the compiled public API. No third-party Python packages are used.
"""

import argparse
from collections import defaultdict
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "crates/liora-components/src"
TESTS = SOURCE.parent / "tests"
PLAN = ROOT / ".context/plans/001_liora_macos_controls.md"
REPORT = ROOT / ".context/research/control-inventory.md"
GALLERY = ROOT / "apps/liora-gallery/src/demos/mod.rs"
PAGES = ROOT / "apps/liora-docs/content/pages"

# Explicit exceptions point to a host or a composition that exercises the
# module. A missing direct example stays visible as a coverage gap.
COMPOSITIONS = {
    "accessible": ("Layout", "layout"),
    "button_group": ("Button", "button"),
    "candidate_bar": ("Composer", "composer"),
    "chart": ("LineChart", "line_chart"),
    "chart_scale": ("LineChart", None),
    "chart_shape": ("LineChart", None),
    "checkbox_group": ("Checkbox", "checkbox"),
    "col": ("Layout", "layout"),
    "copy_button": ("Clipboard", "clipboard"),
    "divider": ("Layout", "layout"),
    "draggable": ("HorizontalList", "horizontal_list"),
    "find_bar": ("Composer", "composer"),
    "flex": ("Layout", "card"),
    "layout_helpers": ("Layout", "dialog"),
    "markdown": ("MarkdownView", "markdown_view"),
    "motion": ("Spinner", "spinner"),
    "portal_layer": ("CommandPalette", "command_palette"),
    "radio_group": ("Radio", "radio"),
    "row": ("Layout", "layout"),
    "selectable_text": ("Transcript", "transcript"),
    "selectable_text_group": ("Paragraph", "paragraph"),
    "space": ("Layout", "layout"),
    "title": ("Typography", "typography"),
    "todo": ("TodoList", "todo"),
    "window_frame": ("Shell", "shell"),
}
DOC_ALIASES = {"diff_view": "diff"}
BASELINES = {
    "button": "样板与独立焦点路径，未隔离各按钮变体的帧开销",
    "switch": "样板有连切与提交时延数据，未测物理呈现",
    "input": "样板有焦点与输入反馈，缺长行和原生输入法细分基线",
    "segmented": "可中断底片有前后实测，缺真实硬件呈现",
    "select": "普通菜单三档稳定建行 10、6、6，缺搜索模式分档时延",
    "popover": "样板有焦点回退和 100 次开关，缺滚动跟随逐帧基线",
    "sidebar": "样板有导航焦点，缺折叠后滚动位置和失活测量",
    "virtualized_table": "样板有三档建行与十万行负载，缺单独的分数缩放基线",
}

# The fields cover common public builder names. Event enums are retained under
# the public API even when their cases describe outputs rather than style states.
SIZE = re.compile(r"^(?:xs|sm|md|lg|xl|xxl|h[1-6]|small|large|mini|compact|.*_compact|.*(?:size|width|height|radius)(?:_\w+)?)$")
STATE = re.compile(
    r"^(?:.*(?:active|busy|disabled|readonly|read_only|selected|checked|indeterminate|expanded|collapsed|focused|error|loading|wrap|open|close_on_\w+)|primary|secondary|tertiary|danger|success|info|warning|text|outline|filled|split|multiple|searchable|borderless|closable|draggable|animated)$"
)
TEST_ATTR = re.compile(r"#\[(?:\w+::)?test(?:\([^\]]*\))?\]")


def public_modules(source):
    # Restrict this list to the same public file modules tracked by the plan.
    modules = {}
    pending_feature = None
    for number, line in enumerate(source.splitlines(), 1):
        if match := re.fullmatch(r'#\[cfg\(feature = "([^"]+)"\)\]', line):
            pending_feature = match[1]
            continue
        if match := re.fullmatch(r"pub mod (\w+);", line):
            modules[match[1]] = (number, pending_feature)
        pending_feature = None
    return modules


def plan_sections(source):
    # Module names are the join keys. Displayed line numbers can change after
    # unrelated work in the crate root and need no manual maintenance here.
    sections = {}
    seen = set()
    section = None
    for line in source.splitlines():
        if match := re.match(r"^### ([A-JL]) ([^(（]+)", line):
            section = (match[1], match[2].strip())
        if match := re.match(r"^\| (?:☐|☑|✅|\[[ xX]\]) `(\w+)`[^|]*\| ([^|]+)\| ([^|]+)\|", line):
            module, states, measurement = (field.strip() for field in match.groups())
        elif section and section[0] == "L" and (match := re.match(r"^- \[[ xX]\] `(\w+)`", line)):
            module, states, measurement = match[1], "后置", "独立计划"
        else:
            continue
        if section is None or module in seen:
            raise ValueError(f"invalid or duplicate plan entry: {module}")
        seen.add(module)
        sections.setdefault(section, []).append((module, states, measurement))
    return sections


def require_same_modules(source, plan):
    # A moved declaration is benign, but a new or deleted module needs review.
    missing = sorted(source - plan)
    stale = sorted(plan - source)
    if missing or stale:
        raise ValueError(f"plan/module mismatch: missing {missing}, stale {stale}")


def sidebar(directory):
    # Stable Rustdoc already writes a JSON array per item kind for navigation.
    match = re.fullmatch(r"window\.SIDEBAR_ITEMS\s*=\s*(\{.*\});\s*", (directory / "sidebar-items.js").read_text(encoding="utf-8"), re.S)
    if not match:
        raise ValueError(f"unrecognized Rustdoc sidebar in {directory}")
    return json.loads(match[1])


def enum_variants(html):
    # Rustdoc uses separate IDs for tuple fields and methods; only variant IDs
    # with no extra suffix describe cases of the enum itself.
    return re.findall(r'id="variant\.(\w+)"', html)


def module_api(directory):
    renderable, auxiliary, variants, sizes, states = [], [], [], [], []
    linked_enums = set()
    for kind, names in sidebar(directory).items():
        for name in names:
            html = (directory / f"{kind}.{name}.html").read_text(encoding="utf-8")
            if kind == "enum":
                cases = enum_variants(html)
                if not cases:
                    raise ValueError(f"Rustdoc has no variants for {directory.name}::{name}")
                variants.append((name, cases))
            elif re.search(r'id="impl-(?:Render(?:Once)?|IntoElement|Element)-for-', html):
                renderable.append(name)
            else:
                auxiliary.append(f"{name}()" if kind == "fn" else name)

            # The inherent-implementation section excludes blanket methods
            # and traits whose names can look like component state setters.
            inherent = html.partition('id="implementations"')[2]
            inherent = re.split(r'id="(?:trait-implementations|synthetic-implementations|blanket-implementations)"', inherent)[0]
            methods = re.findall(r'id="method\.(\w+)"', inherent)
            sizes.extend(f"{name}::{method}" for method in methods if SIZE.fullmatch(method))
            states.extend(f"{name}::{method}" for method in methods if STATE.fullmatch(method))
            # Rustdoc can leave obsolete files in an incremental build. Read
            # only enum links from pages listed in the current navigation.
            linked_enums.update(re.findall(
                r'href="(\.\./(?:\.\./liora_(?:core|theme)/)?[a-z_/]*enum\.(\w+)\.html)"', html
            ))

            # Rustdoc can leave cross-crate parameters unlinked with --no-deps.
            # Match the exact parameter type inside an inherent method signature.
            headers = re.findall(r'<h4 class="code-header">(.*?)</h4>', inherent, re.S)
            if any(re.search(r":\s*Placement\s*[,)]", header) for header in headers):
                linked_enums.add(("../../liora_core/popper/enum.Placement.html", "Placement"))

    # Linked enums in public signatures cover settings shared by multiple
    # modules, including Theme's ButtonSize and the native popper Placement.
    for href, name in sorted(linked_enums):
        if name in {"LocalizedText", "LocalesLoadError", "TextDirection"} or any(x[0] == name for x in variants):
            continue
        target = directory / href
        cases = enum_variants(target.read_text(encoding="utf-8"))
        if not cases:
            raise ValueError(f"Rustdoc has no variants for linked enum {target}")
        variants.append((name, cases))

    # Split button presets and grouped Button children are configured through
    # builders rather than a shared enum in the module's public signature.
    button_options = {
        "button_group": ("ButtonSize", "ButtonVariant"),
        "dropdown_button": ("ButtonSize",),
    }
    for name in button_options.get(directory.name, ()):
        if not any(variant == name for variant, _ in variants):
            cases = enum_variants((directory.parent / f"enum.{name}.html").read_text(encoding="utf-8"))
            if not cases:
                raise ValueError(f"Rustdoc has no variants for {name}")
            variants.append((name, cases))
    return tuple(sorted(set(group)) for group in (renderable, auxiliary, sizes, states)) + (sorted(variants),)


def gallery_registry(source):
    entries = {}
    registry = source.partition("pub fn registry()")[2].split("pub fn render_doc_demo", 1)[0]
    for match in re.finditer(r'DemoEntry\s*\{\s*name:\s*"([^"]+)".*?\n\s*render:\s*([^\n]+)', registry, re.S):
        name, renderer = match.groups()
        # The Icon and Icon Libraries entries share the first word.
        key = "Icon Libraries" if name.startswith("Icon Libraries ") else name.split()[0]
        if key in entries:
            raise ValueError(f"ambiguous Gallery name: {key}")
        entries[key] = (name, renderer.rstrip(","))
    return entries


def scene_for(module, entries):
    if module in COMPOSITIONS:
        gallery, page = COMPOSITIONS[module]
        return entries[gallery], page, True
    identifiers = {name.replace("_", "").lower(): value for name, value in entries.items()}
    return identifiers[module.replace("_", "")], DOC_ALIASES.get(module, module), False


def inline(values, fallback="—"):
    return "、".join(f"`{value}`" for value in values) or fallback


def link(path, label=None, line=None):
    relative = path.relative_to(ROOT).as_posix()
    suffix = f"#L{line}" if line else ""
    return f"[{label or path.name}](../../{relative}{suffix})"


def test_source(path):
    # Exclude prose and commented-out attributes without splitting URLs or
    # dropping Rust statements followed by an end-of-line comment.
    source = path.read_text(encoding="utf-8")
    return "\n".join(line for line in source.splitlines() if not line.lstrip().startswith("//"))


def test_index(tests):
    # Integration tests import many controls together. Track the suite as a
    # candidate if it mentions the module or one of its exported item names.
    words = defaultdict(set)
    for path in tests:
        source = test_source(path)
        if TEST_ATTR.search(source):
            for token in set(re.findall(r"\b[a-zA-Z_]\w*\b", source)):
                words[token].add(path)
    return words


def tests_for(module, paths, api, index):
    local = SOURCE / f"{module}.rs"
    paths = [p for p in paths if p == local or p.is_relative_to(SOURCE / module) or p.stem.startswith(f"{module}_") and p.stem.endswith("tests")]
    regression = [p for p in paths if TEST_ATTR.search(test_source(p))]
    related = index[module].copy()
    # Ignore short and ubiquitous symbols such as Text or common element
    # helpers. Full-name imports remain searchable in the linked suite root.
    for name in api:
        if len(name) > 4 and name not in {"Button", "Theme", "Space", "Input", "Select", "Divider", "Sidebar", "PortalLayer"}:
            related.update(index[name])
    refs = [link(p, p.stem) for p in sorted(related)]
    # Link directly to the test file when regression cases live outside the
    # component implementation.
    refs[0:0] = [link(p, f"{p.stem} 单元测试") for p in regression]
    return "、".join(refs) or "未定位专项入口"


def generate(doc_root):
    library = SOURCE / "lib.rs"
    public = public_modules(library.read_text(encoding="utf-8"))
    sections = plan_sections(PLAN.read_text(encoding="utf-8"))
    require_same_modules(set(public), {name for rows in sections.values() for name, *_ in rows})
    documented = set(sidebar(doc_root).get("mod", []))
    if set(public) - documented:
        raise ValueError(f"public modules missing from Rustdoc: {sorted(set(public) - documented)}")
    entries = gallery_registry(GALLERY.read_text(encoding="utf-8"))
    sources = sorted(SOURCE.rglob("*.rs"))
    tests = test_index(TESTS.glob("*.rs"))
    deferred = sum(len(rows) for (phase, _), rows in sections.items() if phase == "L")
    lines = [
        "# 计划 001 控件盘点", "",
        f"[计划 001](../plans/001_liora_macos_controls.md)覆盖 {len(public)} 个公开文件模块。本轮 {len(public) - deferred} 个，后置 {deferred} 个。",
        "本表用于复现和定位。公开接口、示例和测试入口的静态发现不证明交互、外观、性能或平台验收。",
        "", "## 复现", "",
        "```bash",
        "python3 scripts/control_inventory.py --write",
        "python3 scripts/control_inventory.py --check",
        "python3 -m unittest discover -s scripts -p test_control_inventory.py",
        "```", "",
        "脚本默认调用 `cargo doc --locked -p liora-components -p liora-core -p liora-theme --no-deps`，按默认功能集合读取稳定版 Rustdoc。",
        "公开类型包含宏生成的 Action 和子模块重导出。渲染列列出 Rustdoc 中实现 `Render`、`RenderOnce`、`Element` 或 `IntoElement` 的类型。静态宿主与函数入口列在其余 API。",
        "尺寸与状态方法按公开方法名定位，包含枚举和共享设置。控件内部状态、默认逻辑像素和宿主组合仍需读源码与运行时复核。",
        "在 Gallery 搜索栏搜索表中名称，选择对应注册项，按状态路径操作。组合项的覆盖仅限涉及该模块的子场景。Docs 列给出对照文档，测试列提供定位线索。",
        "全部实操应复核浅色、深色、窗口失活与适用缩放。对无输入能力的绘制原语，通过宿主观察布局和绘制，无需单独测试 Tab 或激活。",
        "以下注明过[三组样板报告](gallery-pilot-performance.md)的已有证据。其他行缺逐控件明暗与交互实测、性能前后对照和三平台验收。",
    ]
    for (phase, title), rows in sections.items():
        lines += ["", f"## {phase} {title}", "", "| 模块 | 渲染类型 | 其他公开 API | 枚举与变体 | 尺寸方法 | 状态方法 |",
                  "| --- | --- | --- | --- | --- | --- |"]
        details = []
        for module, scenario, measurement in rows:
            number, feature = public[module]
            renderable, api, sizes, states, variants = module_api(doc_root / module)
            features = f"（`{feature}`）" if feature else ""
            value_sets = "<br>".join(f"`{name}`（{inline(values)}）" for name, values in variants) or "—"
            lines.append(f"| {link(library, module, number)}{features} | {inline(renderable)} | {inline(api)} | {value_sets} | {inline(sizes)} | {inline(states)} |")
            (demo, renderer), page, embedded = scene_for(module, entries)
            doc = PAGES / f"{page}.md" if page else None
            if doc and not doc.is_file():
                raise ValueError(f"missing Docs page for {module}: {doc}")
            caption = demo + ("（组合）" if embedded else "")
            location = f"{caption} · `{renderer.replace('|', '&#124;')}`"
            docs = link(doc, doc.stem) if doc else "仅宿主或算法测试"
            checks = tests_for(module, sources, renderable + api, tests)
            baseline = BASELINES.get(module, "缺逐控件对照" if phase != "L" else "后置，未验收")
            details.append(f"| `{module}` | {location} | {docs} | {scenario} | {measurement} | {checks} | {baseline} |")
        lines += ["", "| 模块 | Gallery 场景 | Docs | 交互与状态路径 | 验证目标 | 现有测试入口 | 基线缺口 |",
                  "| --- | --- | --- | --- | --- | --- | --- |", *details]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", action="store_true", help="refresh the tracked Markdown inventory")
    action.add_argument("--check", action="store_true", help="fail if the tracked inventory differs")
    parser.add_argument("--doc-root", type=Path, help="use an already built liora_components Rustdoc directory")
    args = parser.parse_args()
    try:
        if args.doc_root is None:
            subprocess.run(["cargo", "doc", "--locked", "-p", "liora-components", "-p", "liora-core", "-p", "liora-theme", "--no-deps"], cwd=ROOT, check=True)
            metadata = subprocess.check_output(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT)
            args.doc_root = Path(json.loads(metadata)["target_directory"]) / "doc/liora_components"
        current = generate(args.doc_root)
        if args.write:
            REPORT.write_text(current, encoding="utf-8")
        elif REPORT.read_text(encoding="utf-8") != current:
            print("Control inventory has drifted. Run scripts/control_inventory.py --write with Python.", file=sys.stderr)
            return 1
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as exc:
        print(f"Control inventory failed: {exc}", file=sys.stderr)
        return 1
    print(f"Control inventory {('updated' if args.write else 'verified')}: {REPORT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
