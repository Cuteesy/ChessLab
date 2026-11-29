mod analysis;
mod app;
mod assets;
mod chess;
mod engine;
mod play;
mod puzzles;
mod theme;
mod ui;
mod views;

use std::borrow::Cow;

use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowOptions, px, size,
};

use assets::Assets;

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        let _ = cx.text_system().add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Medium.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Bold.ttf").as_slice()),
        ]);

        let bounds = Bounds::centered(
            None,
            size(px(theme::SIZE_WINDOW_WIDTH), px(theme::SIZE_WINDOW_HEIGHT)),
            cx,
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_decorations: Some(WindowDecorations::Client),
                window_background: WindowBackgroundAppearance::Opaque,
                titlebar: Some(TitlebarOptions {
                    title: Some("ChessLab".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                app_id: Some("org.chesslab.app".into()),
                window_min_size: Some(size(
                    px(theme::SIZE_WINDOW_MIN_WIDTH),
                    px(theme::SIZE_WINDOW_MIN_HEIGHT),
                )),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| app::ChessLab::new(window, cx)),
        )
        .unwrap();
        cx.activate(true);
    });
}
