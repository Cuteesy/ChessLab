//! Play against the engine or a friend.

use gpui::{prelude::*, *};
use shakmaty::{Color, Position, Square};

use crate::analysis::chessboard;
use crate::app::ChessLab;
use crate::chess;
use crate::theme;
use crate::ui;

impl ChessLab {
    fn play_click(&mut self, square: Square) {
        if !self.play.started || self.play.result.is_some() || self.play.thinking {
            return;
        }
        if self.play.game.current().turn() != self.play.player && !self.play.human_opponent {
            return;
        }
        let position = self.play.game.current().clone();
        let turn = position.turn();
        if let Some(from) = self.play.selected {
            if from == square {
                self.play.selected = None;
                return;
            }
            if let Some(mv) = chess::legal_move_between(&position, from, square) {
                let _ = self.play.game.push(mv);
                self.play.selected = None;
                self.check_play_result();
                if self.play.result.is_none() && !self.play.human_opponent {
                    self.play.thinking = true;
                }
                return;
            }
        }
        let own = position
            .board()
            .piece_at(square)
            .map(|piece| piece.color == turn)
            .unwrap_or(false);
        self.play.selected = if own { Some(square) } else { None };
    }

    fn start_play(&mut self) {
        if !self.play.human_opponent && self.engine.is_none() {
            self.push_toast(
                "No engine configured. Choose Human opponent or add an engine.".to_string(),
            );
            return;
        }
        let game = self
            .play
            .start_fen
            .as_deref()
            .and_then(|fen| chess::GameState::from_fen(fen).ok())
            .unwrap_or_else(chess::GameState::new);
        self.play.game = game;
        self.play.started = true;
        self.play.result = None;
        self.play.selected = None;
        self.play.flipped = self.play.player == Color::Black;
        self.play.thinking = false;
        self.engine_fen = None;
        if !self.play.human_opponent && self.play.game.current().turn() != self.play.player {
            self.play.thinking = true;
        }
    }

    pub(crate) fn play_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let viewport = window.viewport_size();
        let rail = if self.show_sidebar {
            theme::SIZE_RAIL
        } else {
            0.0
        };
        let tabbar = if self.show_tabbar {
            theme::SIZE_TABBAR
        } else {
            0.0
        };
        let content_w = f32::from(viewport.width) - rail - theme::SIZE_PAGE_PAD * 2.0;
        let content_h =
            f32::from(viewport.height) - theme::SIZE_TITLEBAR - tabbar - theme::SIZE_PAGE_PAD * 2.0;
        let board_size = (content_w - theme::SIZE_MODAL_WIDTH - theme::SIZE_ANALYSIS_GAP)
            .min(content_h - theme::SIZE_BOARD_BAR_HEIGHT * 2.0 - theme::SPACE_SM)
            .max(theme::SIZE_EMPTY_HEIGHT);

        let position = self.play.game.current().clone();
        let flipped = self.play.flipped;
        let targets = self
            .play
            .selected
            .map(|square| chess::legal_targets(&position, square))
            .unwrap_or_default();
        let board = chessboard(
            &position,
            flipped,
            self.play.selected,
            self.play.game.last_move(),
            &targets,
            board_size,
            self.settings.show_coordinates,
            self.settings.highlight_last_move,
            self.play.game.anim,
            self.settings.piece_animation.duration_ms(),
            cx.listener(|this, square: &Square, _window, _cx| {
                this.play_click(*square);
            }),
        );

        let top_name = if flipped { "White" } else { "Black" };
        let bottom_name = if flipped { "Black" } else { "White" };
        let bar = |name: &str| {
            div()
                .h(px(theme::SIZE_BOARD_BAR_HEIGHT))
                .w_full()
                .px(px(theme::SPACE_SM))
                .flex()
                .items_center()
                .child(ui::bold(
                    name.to_string(),
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .into_any_element()
        };

        let board_column = div()
            .w(px(board_size + theme::SPACE_SM * 2.0))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(bar(top_name))
            .child(
                div()
                    .p(px(theme::SPACE_XXS))
                    .rounded(px(theme::RADIUS_INPUT))
                    .child(board),
            )
            .child(bar(bottom_name));

        let side = self.play_sidebar(cx);
        let layout = div()
            .flex()
            .flex_row()
            .w_full()
            .h_full()
            .gap(px(theme::SIZE_ANALYSIS_GAP))
            .child(board_column)
            .child(
                div()
                    .w(px(theme::SIZE_MODAL_WIDTH))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                    .rounded(px(theme::RADIUS_CARD))
                    .p(px(theme::SPACE_XL))
                    .child(side),
            );
        layout.into_any_element()
    }

    fn play_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut children: Vec<AnyElement> = Vec::new();
        children.push(ui::page_title("Play").into_any_element());

        if !self.play.started {
            children.push(
                ui::dimmed(
                    "Choose a colour and an opponent, then start a game.",
                    theme::FONT_SIZE_SM,
                )
                .into_any_element(),
            );
            if self.play.start_fen.is_some() {
                children.push(
                    ui::dimmed(
                        "Starting from the position on the analysis board.",
                        theme::FONT_SIZE_XS,
                    )
                    .into_any_element(),
                );
                children.push(
                    ui::small_button(
                        "play-standard-start",
                        "Use standard start",
                        false,
                        cx.listener(|this, _, _, _| this.play.start_fen = None),
                    )
                    .into_any_element(),
                );
            }
            children.push(ui::divider().into_any_element());

            let mut colours: Vec<AnyElement> = Vec::new();
            for (color, label) in [(Color::White, "White"), (Color::Black, "Black")] {
                let active = self.play.player == color;
                colours.push(
                    div()
                        .id(if color == Color::Black {
                            "play-colour-black"
                        } else {
                            "play-colour-white"
                        })
                        .flex_1()
                        .h(px(theme::SIZE_BUTTON_HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::RADIUS_INPUT))
                        .cursor_pointer()
                        .bg(ui::color(if active {
                            theme::COLOR_PRIMARY_LIGHT_BG
                        } else {
                            theme::COLOR_BG_SURFACE_ACTIVE
                        }))
                        .text_color(ui::color(if active {
                            theme::COLOR_PRIMARY_TEXT
                        } else {
                            theme::COLOR_TEXT_PRIMARY
                        }))
                        .text_size(px(theme::FONT_SIZE_SM))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.play.player = color;
                            this.play.flipped = color == Color::Black;
                        }))
                        .into_any_element(),
                );
            }
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XXS))
                    .child(ui::dimmed("Your colour", theme::FONT_SIZE_XS))
                    .child(div().flex().gap(px(theme::SPACE_XXS)).children(colours))
                    .into_any_element(),
            );

            let mut opponents: Vec<AnyElement> = Vec::new();
            for (human, label) in [(false, "Engine"), (true, "Human")] {
                let active = self.play.human_opponent == human;
                opponents.push(
                    div()
                        .id(if human {
                            "play-opponent-human"
                        } else {
                            "play-opponent-engine"
                        })
                        .flex_1()
                        .h(px(theme::SIZE_BUTTON_HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(theme::RADIUS_INPUT))
                        .cursor_pointer()
                        .bg(ui::color(if active {
                            theme::COLOR_PRIMARY_LIGHT_BG
                        } else {
                            theme::COLOR_BG_SURFACE_ACTIVE
                        }))
                        .text_color(ui::color(if active {
                            theme::COLOR_PRIMARY_TEXT
                        } else {
                            theme::COLOR_TEXT_PRIMARY
                        }))
                        .text_size(px(theme::FONT_SIZE_SM))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, _| {
                            this.play.human_opponent = human;
                        }))
                        .into_any_element(),
                );
            }
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XXS))
                    .child(ui::dimmed("Opponent", theme::FONT_SIZE_XS))
                    .child(div().flex().gap(px(theme::SPACE_XXS)).children(opponents))
                    .into_any_element(),
            );

            if !self.play.human_opponent {
                children.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_XXS))
                        .child(ui::dimmed("Engine strength", theme::FONT_SIZE_XS))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .h(px(theme::SIZE_BUTTON_HEIGHT))
                                .px(px(theme::SPACE_SM))
                                .rounded(px(theme::RADIUS_INPUT))
                                .bg(ui::color(theme::COLOR_BG_BASE))
                                .border_1()
                                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                                .child(ui::medium(
                                    format!(
                                        "Level {} · {}",
                                        self.play.level + 1,
                                        self.play.level_name()
                                    ),
                                    theme::FONT_SIZE_SM,
                                    theme::COLOR_TEXT_PRIMARY,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(theme::SPACE_XXS))
                                        .child(ui::icon_button(
                                            "level-down",
                                            "icons/chevron-left.svg",
                                            theme::SIZE_ICON_SM,
                                            theme::COLOR_TEXT_DIMMED,
                                            cx.listener(|this, _, _, _| {
                                                this.play.level = this.play.level.saturating_sub(1);
                                            }),
                                        ))
                                        .child(ui::icon_button(
                                            "level-up",
                                            "icons/chevron-right.svg",
                                            theme::SIZE_ICON_SM,
                                            theme::COLOR_TEXT_DIMMED,
                                            cx.listener(|this, _, _, _| {
                                                this.play.level = (this.play.level + 1).min(7);
                                            }),
                                        )),
                                ),
                        )
                        .into_any_element(),
                );
            }

            if !self.play.human_opponent && self.engine.is_none() {
                children.push(
                    ui::text(
                        "No UCI engine configured. Add one in Settings or choose Human.",
                        theme::FONT_SIZE_XS,
                        theme::COLOR_ERROR,
                    )
                    .into_any_element(),
                );
            }

            children.push(
                ui::button(
                    "start-game",
                    "Start game",
                    true,
                    cx.listener(|this, _, _, _| this.start_play()),
                )
                .into_any_element(),
            );
        } else {
            let side = if self.play.player == Color::White {
                "White"
            } else {
                "Black"
            };
            children.push(
                ui::dimmed(format!("You are playing {side}"), theme::FONT_SIZE_SM)
                    .into_any_element(),
            );
            children.push(ui::divider().into_any_element());
            let status = if let Some(result) = &self.play.result {
                result.clone()
            } else if self.play.thinking {
                "Engine is thinking...".to_string()
            } else if self.play.game.current().turn() == self.play.player
                || self.play.human_opponent
            {
                "Your move".to_string()
            } else {
                "Opponent's move".to_string()
            };
            children.push(
                div()
                    .rounded(px(theme::RADIUS_INPUT))
                    .bg(ui::color(if self.play.result.is_some() {
                        theme::COLOR_BG_SURFACE_ACTIVE
                    } else {
                        theme::COLOR_PRIMARY_LIGHT_BG
                    }))
                    .p(px(theme::SPACE_SM))
                    .text_size(px(theme::FONT_SIZE_SM))
                    .text_color(ui::color(if self.play.result.is_some() {
                        theme::COLOR_TEXT_PRIMARY
                    } else {
                        theme::COLOR_PRIMARY_TEXT
                    }))
                    .child(status)
                    .into_any_element(),
            );

            let mut moves: Vec<AnyElement> = Vec::new();
            let sans = &self.play.game.sans;
            let start = sans.len().saturating_sub(8);
            for (index, san) in sans.iter().enumerate().skip(start) {
                moves.push(
                    div()
                        .flex()
                        .gap(px(theme::SPACE_XXS))
                        .child(ui::dimmed(
                            format!("{}.", index / 2 + 1),
                            theme::FONT_SIZE_XS,
                        ))
                        .child(ui::text(
                            san.clone(),
                            theme::FONT_SIZE_SM,
                            theme::COLOR_TEXT_PRIMARY,
                        ))
                        .into_any_element(),
                );
            }
            if moves.is_empty() {
                moves.push(ui::dimmed("No moves yet", theme::FONT_SIZE_XS).into_any_element());
            }
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XXS))
                    .child(ui::dimmed("Moves", theme::FONT_SIZE_XS))
                    .children(moves)
                    .into_any_element(),
            );

            children.push(div().flex_1().into_any_element());
            if self.play.result.is_none() {
                children.push(
                    div()
                        .flex()
                        .gap(px(theme::SPACE_XS))
                        .child(div().flex_1().child(ui::small_button(
                            "resign",
                            "Resign",
                            false,
                            cx.listener(|this, _, _, _| {
                                this.play.result = Some("You resigned".to_string());
                                this.play.thinking = false;
                                this.engine_fen = None;
                            }),
                        )))
                        .child(div().flex_1().child(ui::small_button(
                            "analyze-play",
                            "Analyze",
                            false,
                            cx.listener(|this, _, _, _| this.analyse_play()),
                        )))
                        .into_any_element(),
                );
            } else {
                children.push(
                    ui::small_button(
                        "analyze-play",
                        "Analyze",
                        false,
                        cx.listener(|this, _, _, _| this.analyse_play()),
                    )
                    .into_any_element(),
                );
            }
            children.push(
                ui::button(
                    "new-game",
                    "New game",
                    true,
                    cx.listener(|this, _, _, _| {
                        this.play.started = false;
                        this.play.result = None;
                        this.play.start_fen = None;
                        this.engine_fen = None;
                    }),
                )
                .into_any_element(),
            );
            children.push(
                ui::small_button(
                    "flip-play",
                    "Flip board",
                    false,
                    cx.listener(|this, _, _, _| this.play.flipped = !this.play.flipped),
                )
                .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_MD))
            .h_full()
            .children(children)
            .into_any_element()
    }
}
