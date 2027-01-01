use seedx::prelude::*;

#[derive(Default)]
struct Home {
    count: State<u32>,
}

impl View for Home {
    fn view(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        let c = cx.theme().colors;

        column()
            .fill()
            .center()
            .gap(16)
            .background(c.bg)
            .child(text("Welcome to Seedx").size(28).bold())
            .child(text(format!("Count: {}", self.count.get())).muted())
            .child(button("Get started").on_click(cx, |this| {
                this.count.update(|n| *n += 1);
            }))
    }
}

fn main() {
    App::new()
        .title("Seedx — Hello World")
        .size(640.0, 420.0)
        .window::<Home>()
        .run();
}
