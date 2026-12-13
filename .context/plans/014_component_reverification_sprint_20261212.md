# 014 Component reverification sprint — 2026-12-12

## Status

- 进行中
- Canonical checklist: `.context/tasks/014_component_reverification_sprint_20261212.md`
- Published delivery baseline: `170ecf1da720d2099db1c6bcd77d5e09c5223aee`
- Primary worktree baseline at checklist creation: `8f8527a9320cd0acc801b58c1104a7922bb94645`
- Primary worktree changes remain user-owned and must not be reset, cleaned or overwritten

## Objective

Finish the remaining Liora component and system audit through evidence-backed behavior, interaction, animation, reduced-motion, accessibility and platform verification while keeping the SDK pure Rust plus native GPUI

## Phase order

1. Close the bounded CommandPalette and Transfer public GPUI regressions
2. Diagnose the consumed Statistic/Kbd/Layout native run without repeating the unchanged failing observer
3. Rebuild or revise only the necessary native observer contract, then execute one complete paired Gallery and Docs run
4. Continue component-by-component caller, keyboard, pointer, focus, state, animation and reduced-motion verification
5. Close cross-platform, IME, screen-reader, HiDPI, multi-monitor and strict-lint evidence gaps where the environment supports them
6. Record each result in the task checklist and the independent reverification ledger

### Current execution order adjustment — 2026-12-13

The user explicitly requested “继续 下一批” after the raster3 native run reached 20 PASS / 2 FAILED / 8 NOT_EXECUTED and failed the first Layout scene's sidebar-spacing observer
Continue with the independent Input/Textarea caller and editing regression batch while retaining the Statistic/Kbd/Layout coupled gate as incomplete in task Appendix F
Do not independently accept the coupled components, merge passes across runs, or repeat the consumed raster3 payload; a future Layout observer correction requires its own reviewed candidate and fresh run

## Non-goals and holds

- Markdown, MarkdownView, MarkdownEditor and PDFReader development stays paused
- WebView polish stays lower priority and must not enter the default SDK, Gallery or Docs runtime path
- Signing, notarization, system installation, trust-store changes, public release and tag publication stay protected
- No physical native, screen-reader, cross-platform or whole-SDK coverage claim may be inferred from a GPUI test window, CI package job or compile result
- No warning suppression, source-string self-test, weakened assertion, unchecked Rust exit or unchanged failed native retry

## Completion gate

The sprint is complete only when every non-held checklist item has passed its own acceptance criteria and is marked `✅ 已完成` with its actual completion timestamp and evidence path; any `⬜ 未做` or `🔄 正在做` item means the sprint is not complete. Paused and protected items must remain explicitly marked as held and are not counted as completed work.
