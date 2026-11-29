//! Tactics trainer backed by the bundled puzzle set and custom FEN puzzles.

use gpui::{prelude::*, *};
use shakmaty::{Position, Square, uci::UciMove};

use crate::analysis::chessboard;
use crate::app::{ChessLab, Modal, ModalKind, PuzzleStatus};
use crate::chess;
use crate::theme;
use crate::ui;

impl ChessLab {
    fn puzzle_click(&mut self, square: Square) {
        if self.puzzle.status != PuzzleStatus::Incomplete || self.puzzle.revealed {
            return;
        }
        let position = self.puzzle.game.current().clone();
        let turn = position.turn();
        if let Some(from) = self.puzzle.selected {
            if from == square {
                self.puzzle.selected = None;
                return;
            }
            self.puzzle.hint = None;
            if let Some(mv) = chess::legal_move_between(&position, from, square) {
                let expected = self
                    .puzzle
                    .solution
                    .get(self.puzzle.step)
                    .and_then(|uci| uci.parse::<UciMove>().ok())
                    .and_then(|uci| uci.to_move(&position).ok());
                let correct = expected == Some(mv);
                let _ = self.puzzle.game.push(mv);
                self.puzzle.selected = None;
                self.puzzle.step += 1;
                if !correct {
                    self.puzzle.status = PuzzleStatus::Incorrect;
                    return;
                }
                if self.puzzle.step >= self.puzzle.solution.len() {
                    self.puzzle.status = PuzzleStatus::Correct;
                    return;
                }
                // Play the opponent's reply from the solution.
                let reply = self
                    .puzzle
                    .solution
                    .get(self.puzzle.step)
                    .and_then(|uci| uci.parse::<UciMove>().ok())
                    .and_then(|uci| uci.to_move(self.puzzle.game.current()).ok());
                if let Some(reply) = reply {
                    let _ = self.puzzle.game.push(reply);
                    self.puzzle.step += 1;
                }
                if self.puzzle.step >= self.puzzle.solution.len() {
                    self.puzzle.status = PuzzleStatus::Correct;
                }
                return;
            }
        }
        let own = position
            .board()
            .piece_at(square)
            .map(|piece| piece.color == turn)
            .unwrap_or(false);
        self.puzzle.selected = if own { Some(square) } else { None };
    }

    pub(crate) fn puzzles_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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

        let position = self.puzzle.game.current().clone();
        let flipped = self.puzzle.flipped();
        let targets = self
            .puzzle
            .selected
            .map(|square| chess::legal_targets(&position, square))
            .unwrap_or_default();
        let hint = self.puzzle.hint;
        let last_move = hint.or_else(|| self.puzzle.game.last_move());
        let board = chessboard(
            &position,
            flipped,
            self.puzzle.selected,
            last_move,
            &targets,
            board_size,
            self.settings.show_coordinates,
            self.settings.highlight_last_move,
            self.puzzle.game.anim,
            self.settings.piece_animation.duration_ms(),
            cx.listener(|this, square: &Square, _window, _cx| {
                this.puzzle_click(*square);
            }),
        );

        let puzzle = self.puzzles.get(self.puzzle.index).cloned();
        let rating = puzzle.as_ref().map(|p| p.rating).unwrap_or(0);
        let themes = puzzle
            .as_ref()
            .map(|p| p.themes.join(", "))
            .unwrap_or_default();

        let status = match self.puzzle.status {
            PuzzleStatus::Incomplete => {
                if self.puzzle.revealed {
                    "Solution shown".to_string()
                } else if let Some((from, _)) = self.puzzle.hint {
                    format!("Hint: look at the piece on {from}")
                } else {
                    "Find the best move".to_string()
                }
            }
            PuzzleStatus::Correct => "Correct! Puzzle solved.".to_string(),
            PuzzleStatus::Incorrect => "Not the best move. Try again.".to_string(),
        };
        let status_color = match self.puzzle.status {
            PuzzleStatus::Incomplete => theme::COLOR_PRIMARY_TEXT,
            PuzzleStatus::Correct => theme::COLOR_PRIMARY_TEXT,
            PuzzleStatus::Incorrect => theme::COLOR_ERROR,
        };

        let mut children: Vec<AnyElement> = Vec::new();
        children.push(ui::page_title("Puzzles").into_any_element());
        children.push(
            div()
                .flex()
                .items_center()
                .gap(px(theme::SPACE_XS))
                .child(ui::dimmed(
                    format!("Puzzle {} of {}", self.puzzle.index + 1, self.puzzles.len()),
                    theme::FONT_SIZE_SM,
                ))
                .child(ui::text(
                    format!("Rating {rating}"),
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .into_any_element(),
        );
        if !themes.is_empty() {
            children.push(
                div()
                    .flex()
                    .items_center()
                    .px(px(theme::SPACE_XS))
                    .py(px(theme::SPACE_XXS))
                    .rounded(px(theme::RADIUS_INPUT))
                    .bg(ui::color(theme::COLOR_PRIMARY_LIGHT_BG))
                    .text_size(px(theme::FONT_SIZE_XS))
                    .text_color(ui::color(theme::COLOR_PRIMARY_TEXT))
                    .child(themes.clone())
                    .into_any_element(),
            );
        }
        children.push(ui::divider().into_any_element());
        children.push(
            div()
                .rounded(px(theme::RADIUS_INPUT))
                .bg(ui::color(match self.puzzle.status {
                    PuzzleStatus::Incorrect => theme::COLOR_BG_SURFACE_ACTIVE,
                    _ => theme::COLOR_BG_SURFACE_ACTIVE,
                }))
                .p(px(theme::SPACE_SM))
                .text_size(px(theme::FONT_SIZE_SM))
                .text_color(ui::color(status_color))
                .child(status)
                .into_any_element(),
        );
        children.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .child(ui::dimmed("Themes", theme::FONT_SIZE_XS))
                .child(ui::text(
                    if themes.is_empty() {
                        "custom".to_string()
                    } else {
                        themes
                    },
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .into_any_element(),
        );
        children.push(ui::divider().into_any_element());
        children.push(div().flex_1().into_any_element());
        children.push(
            div()
                .flex()
                .justify_end()
                .gap(px(theme::SPACE_XXS))
                .child(ui::icon_button(
                    "puzzle-new",
                    "icons/plus.svg",
                    theme::SIZE_ICON_SM,
                    theme::COLOR_TEXT_DIMMED,
                    cx.listener(|this, _, _, _| this.next_puzzle()),
                ))
                .child(ui::icon_button(
                    "puzzle-analyze",
                    "icons/zoom-check.svg",
                    theme::SIZE_ICON_SM,
                    theme::COLOR_TEXT_DIMMED,
                    cx.listener(|this, _, _, _| this.analyse_puzzle()),
                ))
                .child(ui::icon_button(
                    "puzzle-clear",
                    "icons/x.svg",
                    theme::SIZE_ICON_SM,
                    theme::COLOR_TEXT_DIMMED,
                    cx.listener(|this, _, _, _| this.clear_puzzle_session()),
                ))
                .into_any_element(),
        );
        if self.puzzle.status == PuzzleStatus::Incomplete && !self.puzzle.revealed {
            children.push(
                ui::button(
                    "puzzle-hint",
                    "Get a hint",
                    false,
                    cx.listener(|this, _, _, _| this.puzzle_hint()),
                )
                .into_any_element(),
            );
            children.push(
                ui::button(
                    "puzzle-solution",
                    "View solution",
                    false,
                    cx.listener(|this, _, _, _| {
                        this.puzzle.reveal();
                    }),
                )
                .into_any_element(),
            );
        } else {
            children.push(
                ui::button(
                    "puzzle-retry",
                    "Retry puzzle",
                    true,
                    cx.listener(|this, _, _, _| {
                        let puzzle = this.puzzles.get(this.puzzle.index).cloned();
                        if let Some(puzzle) = puzzle {
                            this.puzzle.load(puzzle);
                        }
                    }),
                )
                .into_any_element(),
            );
            children.push(
                ui::button(
                    "puzzle-next",
                    "Next puzzle",
                    false,
                    cx.listener(|this, _, _, _| this.next_puzzle()),
                )
                .into_any_element(),
            );
        }
        children.push(
            ui::small_button(
                "puzzle-add",
                "Add puzzle",
                false,
                cx.listener(|this, _, _, _| {
                    this.open_modal(Modal::with_fields(
                        ModalKind::NewPuzzle,
                        "Add puzzle",
                        &["FEN", "Solution moves (UCI, space separated)"],
                    ));
                }),
            )
            .into_any_element(),
        );

        let side = div()
            .w(px(theme::SIZE_MODAL_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_MD))
            .bg(ui::color(theme::COLOR_BG_SURFACE))
            .border_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .rounded(px(theme::RADIUS_CARD))
            .p(px(theme::SPACE_XL))
            .children(children);

        div()
            .flex()
            .flex_row()
            .w_full()
            .h_full()
            .gap(px(theme::SIZE_ANALYSIS_GAP))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(board),
            )
            .child(side)
            .into_any_element()
    }
}
