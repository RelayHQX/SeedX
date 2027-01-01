# Styling Reference (Seedx + GPUI `Styled`)

Because `Column`, `Row`, and `Container` implement `gpui::Styled`, **every native GPUI Tailwind-style method** works directly alongside Seedx's short builders, and `.raw(|div| ...)` gives access to `InteractiveElement` / `StatefulInteractiveElement` methods.

## 1. Seedx Shorthand vs GPUI `Styled` Methods

| Category | Seedx Shorthand | Native GPUI `Styled` Methods |
| --- | --- | --- |
| **Layout / Flex** | `column()`, `row()`, `.fill()`, `.center()`, `.align_center()`, `.justify_between()` | `.flex()`, `.flex_col()`, `.flex_row()`, `.flex_1()`, `.flex_wrap()`, `.flex_shrink_0()`, `.items_start()`, `.items_center()`, `.items_end()`, `.items_stretch()`, `.justify_start()`, `.justify_center()`, `.justify_end()`, `.justify_between()`, `.justify_around()` |
| **Spacing** | `.gap(12)`, `.padding(16)`, `.padding_x(12)`, `.padding_y(8)` | `.p_1()`..`.p_12()`, `.px_4()`, `.py_2()`, `.pt_2()`, `.pb_2()`, `.pl_2()`, `.pr_2()`, `.m_4()`, `.mx_auto()`, `.gap_1()`..`.gap_12()`, `.p(px(16.))` |
| **Sizing** | `.width(240)`, `.height(48)`, `.fill()` | `.w(px(240.))`, `.h(px(48.))`, `.w_full()`, `.h_full()`, `.size_full()`, `.min_w(...)`, `.min_h(...)`, `.max_w(...)`, `.max_h(...)` |
| **Background & Border** | `.background(Color::BLACK)`, `.rounded(8)`, `.border(1, c.border)` | `.bg(fill)`, `.border_1()`, `.border_2()`, `.border_t_1()`, `.border_b_1()`, `.border_l_1()`, `.border_r_1()`, `.border_color(hsla)`, `.border_dashed()`, `.rounded_sm()`, `.rounded_md()`, `.rounded_lg()`, `.rounded_full()` |
| **Typography** | `text(...).size(18).bold().muted().color(c)` | `.text_xs()`, `.text_sm()`, `.text_base()`, `.text_lg()`, `.text_xl()`, `.text_2xl()`, `.text_3xl()`, `.text_size(px(14.))`, `.text_color(hsla)`, `.font_weight(FontWeight::BOLD)`, `.font_family("monospace")`, `.italic()`, `.underline()`, `.line_height(...)` |
| **Overflow & Grid** | `.raw(|d| d.overflow_hidden())` | `.overflow_hidden()`, `.grid()`, `.grid_cols(3)`, `.grid_rows(2)`, `.col_span(2)` |
| **Effects & Cursor** | `.raw(|d| d.cursor_pointer())` | `.opacity(0.8)`, `.shadow_sm()`, `.shadow_md()`, `.shadow_lg()`, `.cursor_pointer()`, `.cursor_text()`, `.hover(|style| ...)` |

## 2. Scrolling & Focus (on GPUI `Stateful<Div>`)

For scrollable lists or focusable canvases, use `div().id(...)` (or `.raw(...)`) to enter GPUI's stateful div builder:

```rust
div()
    .id("file-tree-scroll")
    .flex_1()
    .w_full()
    .overflow_y_scroll()
    .flex()
    .flex_col()
    .gap_1()
    .children(items)
```

For keyboard focus:

```rust
div()
    .id("editor-canvas")
    .track_focus(&self.focus)
    .on_click(move |_, window, cx| focus.focus(window, cx))
    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| { ... }))
```

## 3. Mixing Seedx `Color` with Raw GPUI

`seedx_theme::Color` implements `From<Color>` for `gpui::Rgba`, `gpui::Hsla`, and `gpui::Fill`, so you can pass theme tokens directly to raw GPUI methods:

```rust
let c = cx.theme().colors;
div().bg(c.bg).border_1().border_color(c.border)
```
