use seedx::prelude::*;

#[derive(Default)]
pub struct CounterPage {
    count: State<i32>,
}

impl View for CounterPage {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let count = self.count.get();

        card()
            .title("Interactive Counter")
            .subtitle("State<i32> updates automatically refresh the view.")
            .child(
                row()
                    .align_center()
                    .gap(12)
                    .child(text(count).size(32).bold())
                    .child(badge(if count == 0 {
                        "Zero"
                    } else if count > 0 {
                        "Positive"
                    } else {
                        "Negative"
                    })),
            )
            .child(
                row()
                    .gap(8)
                    .child(button("- 1").secondary().on_click(cx, |this| {
                        this.count.update(|n| *n -= 1);
                    }))
                    .child(button("+ 1").primary().on_click(cx, |this| {
                        this.count.update(|n| *n += 1);
                    }))
                    .child(button("Reset").danger().on_click(cx, |this| {
                        this.count.set(0);
                    })),
            )
    }
}
