# Mention

`Mention` 复用 Liora `Input` 作为输入内核，在触发符后显示候选项。适合 @成员、#事项、命令引用等场景。

候选弹层支持鼠标和键盘两种选择方式：移动鼠标会同步高亮当前候选，点击候选会把当前触发符查询（例如 `@al`）替换为候选 `value`（例如 `@alice `）并触发 `on_select`；键盘可以用 `Up` / `Down` 在候选中循环移动，用 `Enter` 选择当前高亮项并完成同样的回填。

候选查询取自内层 `Input` 当前光标（有选区时为选区起点）之前最近的触发符，而不是全文最后一个触发符。选区须位于同一个查询词内；跨空白或触发符的选区不显示候选。选择候选只替换当前查询词（包含光标后的词内余文），保留后续空白、文本和其他提及，并把光标放在新插入的 `@value ` 后。`Mention::query_for_text` 不接收选区，仍按光标位于传入文本末尾解析。

## @ 成员提及

### 效果

::Demo{component="MentionPeople"}::

### 代码

```rust src="mention/people.rs"
```

## 自定义触发符

### 效果

::Demo{component="MentionIssues"}::

### 代码

```rust src="mention/issues.rs"
```

## 禁用状态

### 效果

::Demo{component="MentionDisabled"}::

### 代码

```rust src="mention/disabled.rs"
```
