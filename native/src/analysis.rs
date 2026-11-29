//! Board rendering and the analysis board screen.

use std::f32::consts::E;

use gpui::{prelude::*, *};
use shakmaty::{Chess, Color, Position, Square, uci::UciMove};

use crate::app::{AnalysisTab, ChessLab, Modal, ModalKind, Page, Panel};
use crate::chess;
use crate::theme;
use crate::ui;

const BOARD_PIECE_RATIO: f32 = 0.84;
const TARGET_RATIO: f32 = 0.28;

/// Render a chessboard with click handling. Used by analysis, play and puzzles.
pub(crate) fn chessboard(
    position: &Chess,
    flipped: bool,
    selected: Option<Square>,
    last_move: Option<(Square, Square)>,
    targets: &[Square],
    size: f32,
    show_coords: bool,
    highlight_last: bool,
    animation: Option<chess::MoveAnimation>,
    animation_ms: f32,
    on_square: impl Fn(&Square, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_square = std::rc::Rc::new(on_square);
    let square = size / 8.0;
    let piece_size = square * BOARD_PIECE_RATIO;
    let mut rows: Vec<AnyElement> = Vec::new();

    for row in 0..8u32 {
        let mut cells: Vec<AnyElement> = Vec::new();
        for col in 0..8u32 {
            let sq = chess::display_square(row, col, flipped);
            let file = sq.file().to_u32();
            let rank = sq.rank().to_u32();
            let is_light = (file + rank) % 2 == 1;
            let bg = if is_light {
                theme::COLOR_BOARD_LIGHT
            } else {
                theme::COLOR_BOARD_DARK
            };

            let mut cell = div()
                .id(ElementId::named_usize("square", (row * 8 + col) as usize))
                .relative()
                .w(px(square))
                .h(px(square))
                .flex()
                .items_center()
                .justify_center()
                .bg(ui::color(bg))
                .cursor_pointer();

            if highlight_last {
                if let Some((from, to)) = last_move {
                    if sq == from || sq == to {
                        cell = cell.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .bg(ui::color(theme::COLOR_BOARD_LAST_MOVE)),
                        );
                    }
                }
            }

            if selected == Some(sq) {
                cell = cell.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(ui::color(theme::COLOR_BOARD_SELECTED)),
                );
            }

            if let Some(piece) = position.board().piece_at(sq) {
                if piece.role == shakmaty::Role::King
                    && position.is_check()
                    && piece.color == position.turn()
                {
                    cell = cell.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .bg(ui::color(theme::COLOR_ERROR))
                            .opacity(0.45),
                    );
                }
            } else if targets.contains(&sq) {
                let dot = square * TARGET_RATIO;
                cell = cell.child(
                    div()
                        .absolute()
                        .top(px((square - dot) / 2.0))
                        .left(px((square - dot) / 2.0))
                        .size(px(dot))
                        .rounded(px(dot / 2.0))
                        .bg(ui::color(theme::COLOR_BOARD_SELECTED)),
                );
            }

            if show_coords {
                let coord_color = if is_light {
                    theme::COLOR_BOARD_COORD_DARK
                } else {
                    theme::COLOR_BOARD_COORD_LIGHT
                };
                if row == 7 {
                    let letter = (b'a' + file as u8) as char;
                    cell = cell.child(
                        div()
                            .absolute()
                            .right(px(theme::SPACE_XXS))
                            .bottom_0()
                            .text_size(px(theme::SIZE_BOARD_COORD))
                            .text_color(ui::color(coord_color))
                            .child(letter.to_string()),
                    );
                }
                if col == 0 {
                    cell = cell.child(
                        div()
                            .absolute()
                            .left(px(theme::SPACE_XXS))
                            .top_0()
                            .text_size(px(theme::SIZE_BOARD_COORD))
                            .text_color(ui::color(coord_color))
                            .child((rank + 1).to_string()),
                    );
                }
            }

            let handler = on_square.clone();
            cell = cell.on_click(move |_, window, cx| handler(&sq, window, cx));
            cells.push(cell.into_any_element());
        }
        rows.push(div().flex().flex_row().children(cells).into_any_element());
    }

    let pad = (square - piece_size) / 2.0;
    let mut pieces: Vec<AnyElement> = Vec::new();
    for row in 0..8u32 {
        for col in 0..8u32 {
            let sq = chess::display_square(row, col, flipped);
            let Some(piece) = position.board().piece_at(sq) else {
                continue;
            };
            let colour = if piece.color == Color::White {
                "white"
            } else {
                "black"
            };
            let role = match piece.role {
                shakmaty::Role::Pawn => "pawn",
                shakmaty::Role::Knight => "knight",
                shakmaty::Role::Bishop => "bishop",
                shakmaty::Role::Rook => "rook",
                shakmaty::Role::Queen => "queen",
                shakmaty::Role::King => "king",
            };
            let source = format!("pieces/{role}_{colour}.svg");
            let left = chess::file_from_left(sq, flipped) as f32 * square + pad;
            let top = chess::rank_from_top(sq, flipped) as f32 * square + pad;
            let handler = on_square.clone();
            let click_square = sq;
            let mut inner: AnyElement = div()
                .size(px(piece_size))
                .child(ui::piece_image(source.clone(), piece_size))
                .into_any_element();
            if let Some(anim) = animation {
                if anim.to == sq && anim.from != anim.to && animation_ms > 0.0 {
                    let dx = (chess::file_from_left(anim.from, flipped) as f32
                        - chess::file_from_left(anim.to, flipped) as f32)
                        * square;
                    let dy = (chess::rank_from_top(anim.from, flipped) as f32
                        - chess::rank_from_top(anim.to, flipped) as f32)
                        * square;
                    inner = div()
                        .size(px(piece_size))
                        .child(ui::piece_image(source, piece_size))
                        .with_animation(
                            ElementId::named_usize("piece-anim", anim.seq as usize),
                            Animation::new(std::time::Duration::from_millis(animation_ms as u64))
                                .with_easing(|t| {
                                    if t < 0.5 {
                                        4.0 * t * t * t
                                    } else {
                                        let rest = 1.0 - t;
                                        1.0 - 4.0 * rest * rest * rest
                                    }
                                }),
                            move |this, t| {
                                let rest = 1.0 - t;
                                this.left(px(dx * rest)).top(px(dy * rest))
                            },
                        )
                        .into_any_element();
                }
            }
            pieces.push(
                div()
                    .id(ElementId::named_usize(
                        "piece-hit",
                        (row * 8 + col) as usize,
                    ))
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .size(px(piece_size))
                    .on_click(move |_, window, cx| handler(&click_square, window, cx))
                    .child(inner)
                    .into_any_element(),
            );
        }
    }

    div()
        .relative()
        .flex()
        .flex_col()
        .w(px(size))
        .h(px(size))
        .rounded(px(theme::RADIUS_INPUT))
        .overflow_hidden()
        .children(rows)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size(px(size))
                .children(pieces),
        )
        .into_any_element()
}

fn eval_bar(height: f32, progress: f32, label: &str, flipped: bool) -> AnyElement {
    let white = (height * ui::unit(progress)).max(0.0);
    let black = height - white;
    let white_block = div()
        .w_full()
        .h(px(white))
        .bg(ui::color(theme::COLOR_EVAL_WHITE))
        .flex()
        .justify_center()
        .items_end()
        .child(
            div()
                .pb(px(theme::SPACE_XS))
                .text_size(px(theme::FONT_SIZE_XS))
                .text_color(ui::color(theme::COLOR_EVAL_ON_DARK))
                .child(label.to_string()),
        );
    let black_block = div()
        .w_full()
        .h(px(black))
        .bg(ui::color(theme::COLOR_EVAL_BLACK))
        .flex()
        .justify_center()
        .items_start();
    let mut column = div()
        .w(px(theme::SIZE_EVAL_WIDTH))
        .h(px(height))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(theme::RADIUS_INPUT));
    if flipped {
        column = column.child(white_block).child(black_block);
    } else {
        column = column.child(black_block).child(white_block);
    }
    column.into_any_element()
}

fn score_progress(cp: i32, mate: Option<i32>) -> f32 {
    if mate.is_some() {
        return if mate.unwrap_or(0) > 0 { 1.0 } else { 0.0 };
    }
    let chance = 1.0 / (1.0 + E.powf(-0.00368208 * cp as f32));
    ui::unit(chance)
}

fn white_pov(cp: Option<i32>, mate: Option<i32>, turn: Color) -> (i32, Option<i32>) {
    let sign = if turn == Color::White { 1 } else { -1 };
    (cp.unwrap_or(0) * sign, mate.map(|value| value * sign))
}

fn score_label(cp: i32, mate: Option<i32>) -> String {
    if let Some(mate) = mate {
        return if mate > 0 {
            format!("M{mate}")
        } else {
            format!("-M{}", mate.abs())
        };
    }
    format!("{:+.2}", cp as f32 / 100.0)
}

impl ChessLab {
    fn analysis_click(&mut self, square: Square) {
        let Some(tab) = self.active_analysis_mut() else {
            return;
        };
        let position = tab.game.current().clone();
        let turn = position.turn();
        if let Some(from) = tab.selected {
            if from == square {
                tab.selected = None;
                return;
            }
            if let Some(mv) = chess::legal_move_between(&position, from, square) {
                let _ = tab.game.push(mv);
                tab.selected = None;
                self.engine_fen = None;
                return;
            }
        }
        let own = position
            .board()
            .piece_at(square)
            .map(|piece| piece.color == turn)
            .unwrap_or(false);
        tab.selected = if own { Some(square) } else { None };
    }

    pub(crate) fn analysis_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(tab) = self.active_analysis().cloned() else {
            return div().into_any_element();
        };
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
        let gap = theme::SIZE_ANALYSIS_GAP;
        let left_w = (content_w - gap) * theme::LAYOUT_ANALYSIS_LEFT;
        let right_w = content_w - gap - left_w;
        let board_size = (left_w - theme::SIZE_EVAL_WIDTH - theme::SPACE_MD)
            .min(content_h - theme::SIZE_BOARD_BAR_HEIGHT * 2.0 - theme::SPACE_SM);

        let position = tab.game.current().clone();
        let flipped = tab.flipped;
        let last_move = tab.game.last_move();
        let targets = tab
            .selected
            .map(|square| chess::legal_targets(&position, square))
            .unwrap_or_default();
        let turn = position.turn();
        let info = self
            .engine
            .as_ref()
            .map(|engine| (engine.info.clone(), engine.best.clone()));
        let (cp, mate) = info
            .as_ref()
            .map(|(info, _)| white_pov(info.cp, info.mate, turn))
            .unwrap_or((0, None));
        let progress = score_progress(cp, mate);
        let label = score_label(cp, mate);

        let board = chessboard(
            &position,
            flipped,
            tab.selected,
            last_move,
            &targets,
            board_size,
            self.settings.show_coordinates,
            self.settings.highlight_last_move,
            tab.game.anim,
            self.settings.piece_animation.duration_ms(),
            cx.listener(|this, square: &Square, _window, _cx| {
                this.analysis_click(*square);
            }),
        );

        let top_name = if flipped {
            tab.game.headers.get("White").unwrap_or("?")
        } else {
            tab.game.headers.get("Black").unwrap_or("?")
        };
        let bottom_name = if flipped {
            tab.game.headers.get("Black").unwrap_or("?")
        } else {
            tab.game.headers.get("White").unwrap_or("?")
        };
        let top_rating = if flipped {
            tab.game.headers.get("WhiteElo").unwrap_or("")
        } else {
            tab.game.headers.get("BlackElo").unwrap_or("")
        };
        let bottom_rating = if flipped {
            tab.game.headers.get("BlackElo").unwrap_or("")
        } else {
            tab.game.headers.get("WhiteElo").unwrap_or("")
        };
        let bar = |name: &str, rating: &str| {
            div()
                .ml(px(theme::SIZE_EVAL_WIDTH + theme::SPACE_SM))
                .mr(px(theme::SPACE_SM))
                .h(px(theme::SIZE_BOARD_BAR_HEIGHT))
                .flex()
                .items_center()
                .gap(px(theme::SPACE_XXS))
                .child(ui::bold(
                    if name == "?" {
                        "".to_string()
                    } else {
                        name.to_string()
                    },
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .child(ui::dimmed(
                    if rating.is_empty() {
                        String::new()
                    } else {
                        format!("({rating})")
                    },
                    theme::FONT_SIZE_XS,
                ))
                .into_any_element()
        };

        let board_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(theme::SPACE_SM))
            .child(eval_bar(board_size, progress, &label, flipped))
            .child(board);

        let left = div()
            .w(px(left_w))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(theme::SPACE_XXS))
            .child(bar(top_name, top_rating))
            .child(board_row)
            .child(bar(bottom_name, bottom_rating));

        let panel_header = self.panel_tabs(tab.panel, cx);
        let panel_body = self.panel_body(&tab, info.as_ref().map(|(info, _)| info), cx);
        let panel_h = content_h - theme::SIZE_BUTTON_HEIGHT - theme::SPACE_XS;
        let top_panel = div()
            .w_full()
            .h(px((panel_h - gap) * theme::LAYOUT_ANALYSIS_LEFT))
            .flex()
            .flex_col()
            .bg(ui::color(theme::COLOR_BG_SURFACE))
            .border_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .rounded(px(theme::RADIUS_INPUT))
            .overflow_hidden()
            .child(panel_header)
            .child(
                div()
                    .id("panel-scroll")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .p(px(theme::SIZE_DETAIL_PAD))
                    .child(panel_body),
            );

        let notation = self.notation_view(&tab, cx);
        let notation_controls = self.notation_controls(cx);
        let bottom_panel = div()
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .flex()
            .flex_row()
            .bg(ui::color(theme::COLOR_BG_SURFACE))
            .border_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .rounded(px(theme::RADIUS_INPUT))
            .overflow_hidden()
            .child(
                div()
                    .w(px(theme::SIZE_CONTROLS_WIDTH))
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(theme::SPACE_XXS))
                    .children(notation_controls),
            )
            .child(
                div()
                    .w(px(theme::SIZE_DIVIDER))
                    .h_full()
                    .bg(ui::color(theme::COLOR_BORDER_DEFAULT)),
            )
            .child(div().flex_1().min_w(px(0.0)).h_full().child(notation));

        let move_controls = self.move_controls_row(cx);
        let right = div()
            .w(px(right_w))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(gap))
            .child(top_panel)
            .child(bottom_panel)
            .child(move_controls);

        div()
            .flex()
            .flex_row()
            .w_full()
            .h_full()
            .gap(px(gap))
            .child(left)
            .child(right)
            .into_any_element()
    }

    fn notation_controls(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        vec![
            ui::icon_button(
                "ctl-play-here",
                "icons/target.svg",
                theme::SIZE_ICON_SM,
                theme::COLOR_TEXT_DIMMED,
                cx.listener(|this, _, _, _| this.play_from_current()),
            ),
            ui::icon_button(
                "ctl-edit",
                "icons/edit.svg",
                theme::SIZE_ICON_SM,
                theme::COLOR_TEXT_DIMMED,
                cx.listener(|this, _, _, _| this.edit_position()),
            ),
            ui::icon_button(
                "ctl-side",
                "icons/user.svg",
                theme::SIZE_ICON_SM,
                theme::COLOR_TEXT_DIMMED,
                cx.listener(|this, _, _, _| {
                    if let Some(tab) = this.active_analysis_mut() {
                        tab.human_side = if tab.human_side == Color::White {
                            Color::Black
                        } else {
                            Color::White
                        };
                    }
                }),
            ),
            ui::icon_button(
                "ctl-save",
                "icons/device-floppy.svg",
                theme::SIZE_ICON_SM,
                theme::COLOR_TEXT_DIMMED,
                cx.listener(|this, _, _, _| match this.save_active(false) {
                    Ok(path) => this.push_toast(format!("Saved {}", path.display())),
                    Err(err) => this.push_toast(err),
                }),
            ),
            ui::icon_button(
                "ctl-flip",
                "icons/switch-vertical.svg",
                theme::SIZE_ICON_SM,
                theme::COLOR_TEXT_DIMMED,
                cx.listener(|this, _, _, _| this.flip_active()),
            ),
        ]
    }

    fn move_controls_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let button = |id: &'static str,
                      icon: &'static str,
                      cx: &mut Context<Self>,
                      action: fn(&mut ChessLab)|
         -> AnyElement {
            div()
                .id(id)
                .flex_1()
                .h(px(theme::SIZE_BUTTON_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(theme::RADIUS_INPUT))
                .bg(ui::color(theme::COLOR_BG_SURFACE))
                .border_1()
                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                .cursor_pointer()
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(ui::icon(
                    icon,
                    theme::SIZE_ICON_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .on_click(cx.listener(move |this, _, _, _| action(this)))
                .into_any_element()
        };
        div()
            .w_full()
            .flex()
            .gap(px(theme::SPACE_XXS))
            .child(button(
                "nav-start",
                "icons/player-skip-back.svg",
                cx,
                |this| this.step_start(),
            ))
            .child(button("nav-back", "icons/chevron-left.svg", cx, |this| {
                this.step_back()
            }))
            .child(button(
                "nav-forward",
                "icons/chevron-right.svg",
                cx,
                |this| this.step_forward(),
            ))
            .child(button(
                "nav-end",
                "icons/player-skip-forward.svg",
                cx,
                |this| this.step_end(),
            ))
            .into_any_element()
    }

    fn panel_tabs(&self, current: Panel, cx: &mut Context<Self>) -> AnyElement {
        let mut tabs = Vec::new();
        for panel in Panel::ALL {
            let active = panel == current;
            let mut tab = div()
                .id(ElementId::named_usize("panel-tab", panel as usize))
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(theme::SPACE_XXS))
                .cursor_pointer()
                .text_size(px(theme::FONT_SIZE_SM))
                .text_color(ui::color(if active {
                    theme::COLOR_TEXT_PRIMARY
                } else {
                    theme::COLOR_TEXT_DIMMED
                }))
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(ui::icon(
                    panel.icon(),
                    theme::SIZE_ICON_SM,
                    if active {
                        theme::COLOR_TEXT_PRIMARY
                    } else {
                        theme::COLOR_TEXT_DIMMED
                    },
                ))
                .child(panel.label())
                .on_click(cx.listener(move |this, _, _, _| {
                    if let Some(tab) = this.active_analysis_mut() {
                        tab.panel = panel;
                    }
                }));
            if active {
                tab = tab
                    .border_b_1()
                    .border_color(ui::color(theme::COLOR_PRIMARY_FILLED));
            }
            tabs.push(tab.into_any_element());
        }

        div()
            .w_full()
            .h(px(theme::SIZE_PANEL_HEADER))
            .flex()
            .flex_row()
            .border_b_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .children(tabs)
            .into_any_element()
    }

    fn panel_body(
        &self,
        tab: &AnalysisTab,
        info: Option<&crate::engine::Info>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match tab.panel {
            Panel::Analysis => self.analysis_panel(tab, info, cx),
            Panel::Database => self.database_panel(tab),
            Panel::Annotate => self.annotate_panel(tab, cx),
            Panel::Info => self.info_panel(tab, cx),
        }
    }

    fn analysis_panel(
        &self,
        tab: &AnalysisTab,
        info: Option<&crate::engine::Info>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let turn = tab.game.current().turn();
        let (cp, mate) = info
            .map(|info| white_pov(info.cp, info.mate, turn))
            .unwrap_or((0, None));
        let label = score_label(cp, mate);
        let depth = info.map(|info| info.depth).unwrap_or(0);
        let nodes = info.map(|info| info.nodes).unwrap_or(0);
        let pv = info
            .map(|info| chess::pv_san(&tab.game.current_fen(), &info.pv))
            .unwrap_or_default();
        let engine_name = if self.engine.is_some() {
            "Stockfish"
        } else {
            "Engine not configured"
        };
        let engine_path = self.settings.engine_path.clone();
        let engine_on = tab.engine_on;

        let mut children: Vec<AnyElement> = Vec::new();
        children.push(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_SM))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(ui::dimmed("Evaluation", theme::FONT_SIZE_XS))
                        .child(
                            div()
                                .text_size(px(theme::FONT_SIZE_XL))
                                .font_weight(ui::font(theme::FONT_WEIGHT_BOLD))
                                .text_color(ui::color(if cp >= 0 {
                                    theme::COLOR_TEXT_BRIGHT
                                } else {
                                    theme::COLOR_TEXT_DIMMED
                                }))
                                .child(label),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .child(ui::medium(
                            engine_name,
                            theme::FONT_SIZE_SM,
                            theme::COLOR_TEXT_PRIMARY,
                        ))
                        .child(ui::dimmed(
                            format!("depth {depth} · {nodes} nodes"),
                            theme::FONT_SIZE_XS,
                        )),
                )
                .into_any_element(),
        );
        children.push(ui::divider().into_any_element());
        children.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .child(ui::dimmed("Principal variation", theme::FONT_SIZE_XS))
                .child(ui::text(
                    if pv.is_empty() {
                        "Waiting for the engine...".to_string()
                    } else {
                        pv
                    },
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .into_any_element(),
        );
        children.push(ui::divider().into_any_element());
        children.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(theme::SPACE_XXS))
                                .child(ui::text(
                                    "Engine analysis",
                                    theme::FONT_SIZE_SM,
                                    theme::COLOR_TEXT_PRIMARY,
                                ))
                                .child(ui::text(
                                    if engine_on { "On" } else { "Off" },
                                    theme::FONT_SIZE_SM,
                                    if engine_on {
                                        theme::COLOR_PRIMARY_TEXT
                                    } else {
                                        theme::COLOR_TEXT_DIMMED
                                    },
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(theme::SPACE_XXS))
                                .child(ui::icon_button(
                                    "toggle-engine",
                                    if engine_on {
                                        "icons/player-pause.svg"
                                    } else {
                                        "icons/player-play.svg"
                                    },
                                    theme::SIZE_ICON_SM,
                                    theme::COLOR_TEXT_DIMMED,
                                    cx.listener(|this, _, _, _| {
                                        if let Some(tab) = this.active_analysis_mut() {
                                            tab.engine_on = !tab.engine_on;
                                        }
                                        this.engine_fen = None;
                                    }),
                                ))
                                .child(ui::icon_button(
                                    "engine-settings",
                                    "icons/settings.svg",
                                    theme::SIZE_ICON_SM,
                                    theme::COLOR_TEXT_DIMMED,
                                    cx.listener(|this, _, _, _| {
                                        if let Some(tab) = this.active_analysis_mut() {
                                            tab.settings_open = !tab.settings_open;
                                        }
                                    }),
                                )),
                        ),
                )
                .child(ui::small_button(
                    "manage-engines",
                    "Manage engines",
                    false,
                    cx.listener(|this, _, _, _| this.set_page(Page::Engines)),
                ))
                .when(tab.settings_open, |this| {
                    this.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(theme::SPACE_SM))
                            .py(px(theme::SPACE_XS))
                            .rounded(px(theme::RADIUS_INPUT))
                            .bg(ui::color(theme::COLOR_BG_BASE))
                            .child(ui::dimmed("Analysis depth", theme::FONT_SIZE_XS))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(theme::SPACE_XXS))
                                    .child(ui::icon_button(
                                        "depth-down",
                                        "icons/chevron-left.svg",
                                        theme::SIZE_ICON_SM,
                                        theme::COLOR_TEXT_DIMMED,
                                        cx.listener(|this, _, _, _| {
                                            if let Some(tab) = this.active_analysis_mut() {
                                                tab.depth = tab.depth.max(6).saturating_sub(2);
                                            }
                                            this.engine_fen = None;
                                        }),
                                    ))
                                    .child(ui::text(
                                        tab.depth.to_string(),
                                        theme::FONT_SIZE_SM,
                                        theme::COLOR_TEXT_PRIMARY,
                                    ))
                                    .child(ui::icon_button(
                                        "depth-up",
                                        "icons/chevron-right.svg",
                                        theme::SIZE_ICON_SM,
                                        theme::COLOR_TEXT_DIMMED,
                                        cx.listener(|this, _, _, _| {
                                            if let Some(tab) = this.active_analysis_mut() {
                                                tab.depth = (tab.depth + 2).min(40);
                                            }
                                            this.engine_fen = None;
                                        }),
                                    )),
                            ),
                    )
                })
                .into_any_element(),
        );
        if engine_path.is_empty() {
            children.push(
                ui::dimmed(
                    "No UCI engine found. Set a path in Settings.",
                    theme::FONT_SIZE_XS,
                )
                .into_any_element(),
            );
        } else {
            children.push(
                div()
                    .truncate()
                    .text_size(px(theme::FONT_SIZE_XS))
                    .text_color(ui::color(theme::COLOR_TEXT_DISABLED))
                    .child(engine_path)
                    .into_any_element(),
            );
        }
        if let Some(mate) = mate {
            children.push(
                ui::text(
                    if mate > 0 {
                        format!("White mates in {mate}")
                    } else {
                        format!("Black mates in {}", mate.abs())
                    },
                    theme::FONT_SIZE_XS,
                    theme::COLOR_TEXT_DIMMED,
                )
                .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_SM))
            .children(children)
            .into_any_element()
    }

    fn database_panel(&self, tab: &AnalysisTab) -> AnyElement {
        let fen_key = chess::fen_of(tab.game.current());
        let mut matches: Vec<AnyElement> = Vec::new();
        let mut total = 0;
        for database in &self.databases {
            for game in &database.games {
                if total >= 20 {
                    break;
                }
                if game_contains(&game.pgn, &fen_key) {
                    total += 1;
                    matches.push(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(theme::SPACE_XXS))
                            .py(px(theme::SPACE_XXS))
                            .child(ui::text(
                                format!("{} - {}", game.white, game.black),
                                theme::FONT_SIZE_SM,
                                theme::COLOR_TEXT_PRIMARY,
                            ))
                            .child(ui::dimmed(
                                format!("{} · {} · {}", game.result, game.date, database.name),
                                theme::FONT_SIZE_XS,
                            ))
                            .into_any_element(),
                    );
                }
            }
        }
        if matches.is_empty() {
            matches.push(ui::dimmed(
                "No positions found. Add a PGN database in Databases and open it to load its games.",
                theme::FONT_SIZE_SM,
            )
            .into_any_element());
        }
        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XS))
            .child(ui::medium(
                format!("{} games in loaded databases", total),
                theme::FONT_SIZE_SM,
                theme::COLOR_TEXT_PRIMARY,
            ))
            .child(ui::dimmed(
                "Matching the current position",
                theme::FONT_SIZE_XS,
            ))
            .child(ui::divider())
            .children(matches)
            .into_any_element()
    }

    fn annotate_panel(&self, tab: &AnalysisTab, cx: &mut Context<Self>) -> AnyElement {
        let comment = tab
            .comments
            .iter()
            .find(|(ply, _)| *ply == tab.game.index)
            .map(|(_, text)| text.clone())
            .unwrap_or_default();
        let mut rows: Vec<AnyElement> = Vec::new();
        for (ply, text) in tab.comments.iter().rev().take(12) {
            rows.push(
                div()
                    .flex()
                    .gap(px(theme::SPACE_SM))
                    .py(px(theme::SPACE_XXS))
                    .child(ui::dimmed(format!("{ply}."), theme::FONT_SIZE_XS))
                    .child(ui::text(
                        text.clone(),
                        theme::FONT_SIZE_SM,
                        theme::COLOR_TEXT_PRIMARY,
                    ))
                    .into_any_element(),
            );
        }
        let mut children: Vec<AnyElement> = Vec::new();
        children.push(
            ui::medium(
                format!("Move {}", tab.game.index),
                theme::FONT_SIZE_SM,
                theme::COLOR_TEXT_PRIMARY,
            )
            .into_any_element(),
        );
        children.push(
            ui::dimmed(
                if comment.is_empty() {
                    "No comment on this move".to_string()
                } else {
                    comment.clone()
                },
                theme::FONT_SIZE_SM,
            )
            .into_any_element(),
        );
        let current = comment.clone();
        children.push(
            ui::small_button(
                "edit-comment",
                "Edit comment",
                false,
                cx.listener(move |this, _, _, _| {
                    let mut modal =
                        Modal::with_fields(ModalKind::Annotate, "Annotate move", &["Comment"]);
                    modal.fields[0] = current.clone();
                    this.open_modal(modal);
                }),
            )
            .into_any_element(),
        );
        children.push(ui::divider().into_any_element());
        children.extend(rows);
        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XS))
            .children(children)
            .into_any_element()
    }

    fn info_panel(&self, tab: &AnalysisTab, cx: &mut Context<Self>) -> AnyElement {
        let mut rows: Vec<AnyElement> = Vec::new();
        for (key, value) in tab.game.headers.entries() {
            rows.push(
                div()
                    .flex()
                    .justify_between()
                    .gap(px(theme::SPACE_SM))
                    .py(px(theme::SPACE_XXS))
                    .child(ui::dimmed(key.clone(), theme::FONT_SIZE_SM))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(theme::FONT_SIZE_SM))
                            .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                            .text_ellipsis()
                            .child(value.clone()),
                    )
                    .into_any_element(),
            );
        }
        rows.push(ui::divider().into_any_element());
        let fen = tab.game.current_fen();
        let copy = fen.clone();
        rows.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .child(ui::dimmed("FEN", theme::FONT_SIZE_XS))
                .child(ui::text(
                    fen,
                    theme::FONT_SIZE_XS,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(theme::SPACE_XS))
                        .child(ui::small_button(
                            "info-edit-fen",
                            "Edit position",
                            false,
                            cx.listener(|this, _, _, _| this.edit_position()),
                        ))
                        .child(ui::small_button(
                            "info-copy-fen",
                            "Copy FEN",
                            false,
                            cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    copy.clone(),
                                ));
                                this.push_toast("FEN copied".to_string());
                            }),
                        )),
                )
                .into_any_element(),
        );
        rows.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .child(ui::dimmed("Moves", theme::FONT_SIZE_XS))
                .child(ui::text(
                    format!("{} plies", tab.game.sans.len()),
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XXS))
            .children(rows)
            .into_any_element()
    }

    fn notation_view(&self, tab: &AnalysisTab, cx: &mut Context<Self>) -> AnyElement {
        let start_black = tab.game.positions[0].turn() == Color::Black;
        let offset = if start_black { 1 } else { 0 };
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut row: Vec<AnyElement> = Vec::new();

        for (index, san) in tab.game.sans.iter().enumerate() {
            let white_ply = (index + offset) % 2 == 0;
            if white_ply {
                let number = (index + offset) / 2 + 1;
                row.push(
                    div()
                        .w(px(theme::SIZE_CONTROLS_WIDTH))
                        .text_size(px(theme::FONT_SIZE_SM))
                        .text_color(ui::color(theme::COLOR_TEXT_DISABLED))
                        .child(format!("{number}."))
                        .into_any_element(),
                );
            }
            let active = tab.game.index == index + 1;
            row.push(
                div()
                    .id(ElementId::named_usize("notation-ply", index))
                    .flex_1()
                    .px(px(theme::SPACE_XXS))
                    .h(px(theme::SIZE_NOTATION_ROW))
                    .flex()
                    .items_center()
                    .rounded(px(theme::RADIUS_INPUT))
                    .cursor_pointer()
                    .bg(ui::color(if active {
                        theme::COLOR_PRIMARY_LIGHT_BG
                    } else {
                        theme::COLOR_BG_SURFACE
                    }))
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                    .text_size(px(theme::FONT_SIZE_SM))
                    .text_color(ui::color(if active {
                        theme::COLOR_PRIMARY_TEXT
                    } else {
                        theme::COLOR_TEXT_PRIMARY
                    }))
                    .child(san.clone())
                    .on_click(cx.listener(move |this, _, _, _| {
                        if let Some(tab) = this.active_analysis_mut() {
                            tab.game.index = index + 1;
                            tab.selected = None;
                            tab.comment = tab
                                .comments
                                .iter()
                                .find(|(ply, _)| *ply == index + 1)
                                .map(|(_, text)| text.clone())
                                .unwrap_or_default();
                        }
                        this.engine_fen = None;
                    }))
                    .into_any_element(),
            );
            if !white_ply {
                rows.push(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(theme::SPACE_XXS))
                        .children(std::mem::take(&mut row))
                        .into_any_element(),
                );
            }
        }
        if !row.is_empty() {
            rows.push(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(theme::SPACE_XXS))
                    .children(row)
                    .into_any_element(),
            );
        }

        let title = if tab.game.headers.get("Event").unwrap_or("?") == "?" {
            tab.title.clone()
        } else {
            tab.game
                .headers
                .get("Event")
                .unwrap_or("?")
                .to_string()
                .into()
        };

        let header = div()
            .w_full()
            .h(px(theme::SIZE_PANEL_HEADER))
            .px(px(theme::SIZE_DETAIL_PAD))
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .child(ui::medium(
                title,
                theme::FONT_SIZE_SM,
                theme::COLOR_TEXT_PRIMARY,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(theme::SPACE_XXS))
                    .child(ui::icon_button(
                        "notation-eye",
                        if tab.notation_hidden {
                            "icons/eye-off.svg"
                        } else {
                            "icons/eye.svg"
                        },
                        theme::SIZE_ICON_SM,
                        theme::COLOR_TEXT_DIMMED,
                        cx.listener(|this, _, _, _| {
                            if let Some(tab) = this.active_analysis_mut() {
                                tab.notation_hidden = !tab.notation_hidden;
                            }
                        }),
                    ))
                    .child(ui::dimmed(
                        if tab.game.sans.is_empty() {
                            "No moves".to_string()
                        } else {
                            format!("{} moves", tab.game.sans.len())
                        },
                        theme::FONT_SIZE_XS,
                    ))
                    .child(ui::small_button(
                        "copy-pgn",
                        "Copy PGN",
                        false,
                        cx.listener(|this, _, _, cx| {
                            if let Some(tab) = this.active_analysis() {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    tab.game.to_pgn(),
                                ));
                                this.push_toast("PGN copied".to_string());
                            }
                        }),
                    )),
            );

        let body = div()
            .id("notation-list")
            .flex_1()
            .min_h(px(theme::SIZE_DIVIDER))
            .overflow_y_scroll()
            .p(px(theme::SIZE_DETAIL_PAD))
            .flex()
            .flex_col()
            .when(tab.notation_hidden, |this| {
                this.items_center()
                    .justify_center()
                    .child(ui::dimmed("Moves hidden", theme::FONT_SIZE_SM))
            })
            .when(!tab.notation_hidden, |this| this.children(rows));

        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .into_any_element()
    }
}

fn game_contains(pgn: &str, fen: &str) -> bool {
    let Ok(mut game) = chess::GameState::from_pgn(pgn) else {
        return false;
    };
    let key = fen.split(' ').take(4).collect::<Vec<_>>().join(" ");
    loop {
        let current = game.current_fen();
        let current_key = current.split(' ').take(4).collect::<Vec<_>>().join(" ");
        if current_key == key {
            return true;
        }
        if game.index + 1 >= game.positions.len() {
            return false;
        }
        game.forward();
    }
}

#[allow(dead_code)]
fn uci_of(pgn_fen: &str, uci: &str) -> Option<shakmaty::Move> {
    let position = chess::parse_fen(pgn_fen).ok()?;
    let parsed: UciMove = uci.parse().ok()?;
    parsed.to_move(&position).ok()
}
