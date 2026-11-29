//! Window shell, home screen and the management pages.

use std::process::Command;

use gpui::{prelude::*, *};

use crate::app::{ChessLab, MenuAction, MenuKind, Modal, ModalKind, Page, PieceAnimation, TabKind};
use crate::engine::Engine;
use crate::theme;
use crate::ui;

impl Render for ChessLab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick(window);
        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(ui::color(theme::COLOR_BG_BASE))
            .font_family(theme::FONT_FAMILY)
            .text_size(px(theme::FONT_SIZE_BODY))
            .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.on_key(event, window, cx);
            }));

        root = root.child(self.titlebar(cx));
        root = root.child(self.body(window, cx));
        if let Some(menu) = self.menu {
            root = root.child(self.menu_dropdown(menu, cx));
        }
        if self.modal.is_some() {
            root = root.child(self.modal_view(cx));
        }
        if let Some((message, _)) = self.toast.clone() {
            root = root.child(
                div()
                    .absolute()
                    .bottom(px(theme::SPACE_XL))
                    .right(px(theme::SPACE_XL))
                    .px(px(theme::SPACE_MD))
                    .py(px(theme::SPACE_SM))
                    .rounded(px(theme::RADIUS_BUTTON))
                    .bg(ui::color(theme::COLOR_BG_SURFACE_ACTIVE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                    .text_size(px(theme::FONT_SIZE_SM))
                    .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                    .child(message),
            );
        }
        root
    }
}

impl ChessLab {
    fn titlebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let menu_button = |label: &'static str, kind: MenuKind, cx: &mut Context<Self>| {
            div()
                .id(label)
                .h(px(theme::SIZE_ICON_NAV))
                .px(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .rounded(px(theme::RADIUS_INPUT))
                .cursor_pointer()
                .text_size(px(theme::FONT_SIZE_MENUBAR))
                .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(label)
                .on_click(cx.listener(move |this, _, _, _| {
                    this.menu = if this.menu == Some(kind) {
                        None
                    } else {
                        Some(kind)
                    };
                }))
                .into_any_element()
        };

        let control = |id: &'static str, close: bool, icon: AnyElement, cx: &mut Context<Self>| {
            div()
                .id(id)
                .w(px(theme::SIZE_WINDOW_CONTROL))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |this| {
                    this.bg(ui::color(if close {
                        theme::COLOR_WINDOW_CLOSE_HOVER
                    } else {
                        theme::COLOR_BG_SURFACE_HOVER
                    }))
                })
                .child(icon)
                .on_click(cx.listener(move |_, _, window, cx| {
                    if close {
                        cx.quit();
                    } else if id == "title-min" {
                        window.minimize_window();
                    } else {
                        window.zoom_window();
                    }
                }))
                .into_any_element()
        };

        div()
            .w_full()
            .h(px(theme::SIZE_TITLEBAR))
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(ui::color(theme::COLOR_BORDER_SUBTLE))
            .child(
                div()
                    .pl(px(theme::SPACE_SM))
                    .pr(px(theme::SPACE_XS))
                    .flex()
                    .items_center()
                    .gap(px(theme::SIZE_BUTTON_RADIUS_PAD))
                    .child(
                        div().w(px(theme::SIZE_LOGO)).h(px(theme::SIZE_LOGO)).child(
                            img("icons/logo.svg")
                                .w(px(theme::SIZE_LOGO))
                                .h(px(theme::SIZE_LOGO)),
                        ),
                    )
                    .child(menu_button("File", MenuKind::File, cx))
                    .child(menu_button("View", MenuKind::View, cx))
                    .child(menu_button("Help", MenuKind::Help, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .h_full()
                    .child(control(
                        "title-min",
                        false,
                        div()
                            .w(px(theme::SIZE_ICON_XS))
                            .h(px(theme::SIZE_DIVIDER))
                            .bg(ui::color(theme::COLOR_TEXT_PRIMARY))
                            .into_any_element(),
                        cx,
                    ))
                    .child(control(
                        "title-max",
                        false,
                        div()
                            .w(px(theme::SIZE_ICON_XS))
                            .h(px(theme::SIZE_ICON_XS))
                            .border_1()
                            .border_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                            .into_any_element(),
                        cx,
                    ))
                    .child(control(
                        "title-close",
                        true,
                        ui::icon(
                            "icons/x.svg",
                            theme::SIZE_ICON_XS,
                            theme::COLOR_TEXT_PRIMARY,
                        )
                        .into_any_element(),
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn menu_items(menu: MenuKind) -> Vec<MenuAction> {
        match menu {
            MenuKind::File => vec![MenuAction::NewTab, MenuAction::OpenFile, MenuAction::Quit],
            MenuKind::View => vec![
                MenuAction::ToggleSidebar,
                MenuAction::ToggleTabBar,
                MenuAction::FloatingBoard,
                MenuAction::Reload,
                MenuAction::Fullscreen,
            ],
            MenuKind::Help => vec![
                MenuAction::UpstreamProject,
                MenuAction::ClearSavedData,
                MenuAction::OpenLogs,
                MenuAction::About,
            ],
        }
    }

    fn menu_dropdown(&mut self, menu: MenuKind, cx: &mut Context<Self>) -> AnyElement {
        let left = match menu {
            MenuKind::File => theme::SIZE_LOGO + theme::SPACE_XS,
            MenuKind::View => theme::SIZE_LOGO + theme::SPACE_XL * 2.0,
            MenuKind::Help => theme::SIZE_LOGO + theme::SPACE_XXL * 2.0 + theme::SPACE_LG,
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, action) in Self::menu_items(menu).into_iter().enumerate() {
            let separator = match menu {
                MenuKind::File => action == MenuAction::Quit,
                MenuKind::Help => action == MenuAction::About,
                MenuKind::View => false,
            };
            if separator && index > 0 {
                rows.push(ui::divider().into_any_element());
            }
            let shortcut = action.shortcut();
            let active = matches!(
                action,
                MenuAction::ToggleCoordinates
                    | MenuAction::ToggleLastMove
                    | MenuAction::ToggleDestinations
            );
            let mut row = div()
                .id(ElementId::named_usize("menu-item", index))
                .w_full()
                .h(px(theme::SIZE_INPUT_HEIGHT))
                .px(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .rounded(px(theme::RADIUS_INPUT))
                .text_size(px(theme::FONT_SIZE_SM))
                .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(action.label())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.run_menu(action, window, cx);
                }));
            let suffix = if active {
                let on = match action {
                    MenuAction::ToggleCoordinates => self.settings.show_coordinates,
                    MenuAction::ToggleLastMove => self.settings.highlight_last_move,
                    _ => self.settings.show_destinations,
                };
                if on { "✓" } else { "" }
            } else {
                shortcut
            };
            row = row.child(ui::dimmed(suffix, theme::FONT_SIZE_XS));
            rows.push(row.into_any_element());
        }

        div()
            .absolute()
            .top(px(theme::SIZE_TITLEBAR + theme::SPACE_XXS))
            .left(px(left))
            .w(px(theme::SIZE_TAB_WIDTH * 2.0))
            .p(px(theme::SPACE_XXS))
            .flex()
            .flex_col()
            .bg(ui::color(theme::COLOR_MENU_BG))
            .border_1()
            .border_color(ui::color(theme::COLOR_MENU_BORDER))
            .rounded(px(theme::RADIUS_BUTTON))
            .children(rows)
            .into_any_element()
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let item = |id: &'static str,
                    icon: &'static str,
                    active: bool,
                    page: Page,
                    cx: &mut Context<Self>| {
            div()
                .id(id)
                .relative()
                .w(px(theme::SIZE_RAIL))
                .h(px(theme::SIZE_RAIL_ITEM))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(ui::icon(
                    icon,
                    theme::SIZE_ICON_NAV,
                    if active {
                        theme::COLOR_TEXT_BRIGHT
                    } else {
                        theme::COLOR_TEXT_DIMMED
                    },
                ))
                .when(active, |this| {
                    this.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(theme::SIZE_RAIL_ACTIVE_BAR))
                            .h_full()
                            .bg(ui::color(theme::COLOR_PRIMARY_FILLED)),
                    )
                })
                .on_click(cx.listener(move |this, _, _, _| this.set_page(page)))
                .into_any_element()
        };

        div()
            .w(px(theme::SIZE_RAIL))
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .border_r_1()
            .border_color(ui::color(theme::COLOR_BORDER_SUBTLE))
            .child(item(
                "nav-board",
                "icons/chess.svg",
                self.page == Page::Home,
                Page::Home,
                cx,
            ))
            .child(item(
                "nav-accounts",
                "icons/user.svg",
                self.page == Page::Accounts,
                Page::Accounts,
                cx,
            ))
            .child(item(
                "nav-files",
                "icons/files.svg",
                self.page == Page::Files,
                Page::Files,
                cx,
            ))
            .child(item(
                "nav-databases",
                "icons/database.svg",
                self.page == Page::Databases,
                Page::Databases,
                cx,
            ))
            .child(item(
                "nav-engines",
                "icons/cpu.svg",
                self.page == Page::Engines,
                Page::Engines,
                cx,
            ))
            .child(div().flex_1())
            .child(item(
                "nav-settings",
                "icons/settings.svg",
                self.page == Page::Settings,
                Page::Settings,
                cx,
            ))
            .into_any_element()
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content: AnyElement = if self.page == Page::Home {
            let mut column = div().flex_1().min_w(px(0.0)).h_full().flex().flex_col();
            if self.show_tabbar {
                column = column.child(self.tab_strip(cx));
            }
            column = column.child(self.tab_content(window, cx));
            column.into_any_element()
        } else {
            div()
                .id("page-scroll")
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_y_scroll()
                .p(px(theme::SIZE_PAGE_PAD))
                .child(self.page_content(cx))
                .into_any_element()
        };

        let mut row = div().flex_1().min_h(px(0.0)).flex().flex_row();
        if self.show_sidebar {
            row = row.child(self.sidebar(cx));
        }
        row.child(content).into_any_element()
    }

    fn tab_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let home = matches!(self.active_kind(), Some(TabKind::Home) | None);
        let view = match self.active_kind() {
            Some(TabKind::Home) | None => self.home_view(cx),
            Some(TabKind::Analysis(_)) => self.analysis_view(window, cx),
            Some(TabKind::Play) => self.play_view(window, cx),
            Some(TabKind::Puzzles) => self.puzzles_view(window, cx),
        };
        let mut wrapper = div()
            .id("tab-view")
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .p(px(theme::SIZE_PAGE_PAD));
        if home {
            wrapper = wrapper
                .pt(px(
                    theme::SIZE_PAGE_PAD + theme::SPACE_XS - theme::SIZE_DIVIDER
                ))
                .overflow_y_scroll();
        }
        wrapper.child(view).into_any_element()
    }

    fn page_content(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match self.page {
            Page::Files => self.files_view(cx),
            Page::Databases => self.databases_view(cx),
            Page::Engines => self.engines_view(cx),
            Page::Accounts => self.accounts_view(cx),
            Page::Settings => self.settings_view(cx),
            Page::Home => self.home_view(cx),
        }
    }

    fn tab_strip(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut tabs: Vec<AnyElement> = Vec::new();
        for (index, tab) in self.tabs.iter().enumerate() {
            let active = index == self.active_tab;
            let title = tab.title.clone();
            let mut element = div()
                .id(ElementId::named_usize("tab", index))
                .relative()
                .w(px(theme::SIZE_TAB_WIDTH))
                .h(px(theme::SIZE_TAB_HEIGHT))
                .pl(px(theme::SPACE_LG))
                .pr(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_XXS))
                .cursor_pointer()
                .border_r_1()
                .border_color(ui::color(theme::COLOR_BORDER_SUBTLE))
                .text_size(px(theme::FONT_SIZE_TAB))
                .text_color(ui::color(if active {
                    theme::COLOR_TEXT_PRIMARY
                } else {
                    theme::COLOR_TEXT_DIMMED
                }))
                .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                .child(div().truncate().child(title))
                .on_click(cx.listener(move |this, _, _, _| this.select_tab(index)));
            if active {
                element = element.bg(ui::color(theme::COLOR_BG_BASE)).child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(theme::SIZE_RAIL_ACTIVE_BAR))
                        .bg(ui::color(theme::COLOR_PRIMARY_FILLED)),
                );
            }
            element = element.child(
                div()
                    .id(ElementId::named_usize("tab-close", index))
                    .size(px(theme::SIZE_TAB_CLOSE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(theme::RADIUS_INPUT))
                    .cursor_pointer()
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_ACTIVE)))
                    .child(ui::icon(
                        "icons/x.svg",
                        theme::SIZE_ICON_XS - theme::SPACE_XXS,
                        theme::COLOR_TEXT_DIMMED,
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.close_tab(index);
                    })),
            );
            tabs.push(element.into_any_element());
        }

        div()
            .w_full()
            .h(px(theme::SIZE_TABBAR))
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .children(tabs)
            .child(
                div()
                    .id("new-tab")
                    .w(px(theme::SIZE_NEW_TAB))
                    .h(px(theme::SIZE_TAB_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                    .child(ui::icon(
                        "icons/plus.svg",
                        theme::SIZE_ICON_SM,
                        theme::COLOR_TEXT_DIMMED,
                    ))
                    .on_click(cx.listener(|this, _, _, _| this.new_home_tab())),
            )
            .into_any_element()
    }

    fn home_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut cards: Vec<AnyElement> = Vec::new();
        let card_data: [(&str, &str, &str, &str); 5] = [
            (
                "icons/chess.svg",
                "Play Chess",
                "Play against an engine or a friend",
                "Play",
            ),
            (
                "icons/chessboard.svg",
                "Analysis Board",
                "Analyze a game or position",
                "Open",
            ),
            (
                "icons/target-arrow.svg",
                "New Repertoire",
                "Build and practice your opening repertoire",
                "Create",
            ),
            (
                "icons/file-import.svg",
                "Import Game",
                "Import a game from a PGN",
                "Import",
            ),
            (
                "icons/puzzle.svg",
                "Puzzles",
                "Train your chess skills",
                "Train",
            ),
        ];
        for (index, (icon, title, description, action_label)) in card_data.iter().enumerate() {
            let mut card = ui::card(ElementId::named_usize("home-card", index))
                .flex_1()
                .min_w(px(0.0))
                .h(px(theme::SIZE_HOME_CARD_HEIGHT))
                .pt(px(theme::SPACE_LG))
                .px(px(theme::SPACE_XL))
                .pb(px(theme::SPACE_XL
                    - theme::SIZE_DIVIDER
                    - theme::SIZE_DIVIDER
                    - theme::SIZE_DIVIDER))
                .flex()
                .flex_col()
                .items_center();
            card = card
                .child(div().w_full().flex().justify_center().child(ui::icon(
                    *icon,
                    theme::SIZE_ICON_CARD,
                    theme::COLOR_TEXT_PRIMARY,
                )))
                .child(
                    div()
                        .mt(px(theme::SPACE_MD
                            + theme::SIZE_DIVIDER
                            + theme::SIZE_DIVIDER))
                        .text_size(px(theme::FONT_SIZE_BODY))
                        .line_height(px(theme::SPACE_LG))
                        .text_center()
                        .font_weight(ui::font(theme::FONT_WEIGHT_MEDIUM))
                        .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                        .child(*title),
                )
                .child(
                    div()
                        .mt(px(theme::SIZE_DIVIDER + theme::SIZE_DIVIDER))
                        .text_size(px(theme::FONT_SIZE_SM))
                        .line_height(px(theme::SPACE_LG
                            + theme::SIZE_DIVIDER
                            + theme::SIZE_DIVIDER
                            + theme::SIZE_DIVIDER))
                        .text_center()
                        .text_color(ui::color(theme::COLOR_TEXT_DIMMED))
                        .child(*description),
                )
                .child(div().flex_1());

            let handler = cx.listener(move |this, _, _, _| match index {
                0 => this.open_play(),
                1 => this.new_analysis(),
                2 => this.new_repertoire(),
                3 => this.open_modal(Modal::with_fields(
                    ModalKind::ImportPgn,
                    "Import PGN",
                    &["/path/to/game.pgn", "or paste PGN text with Ctrl+V"],
                )),
                _ => this.open_puzzles(),
            });
            card = card.child(ui::button(
                ElementId::named_usize("home-action", index),
                *action_label,
                true,
                handler,
            ));
            cards.push(card.into_any_element());
        }

        let mut recent_rows: Vec<AnyElement> = Vec::new();
        if self.recent.is_empty() {
            recent_rows.push(
                div()
                    .h(px(theme::SIZE_EMPTY_HEIGHT))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(theme::SPACE_XL))
                    .pb(px(theme::SPACE_SM))
                    .child(ui::icon(
                        "icons/clock.svg",
                        theme::SIZE_ICON_LG,
                        theme::COLOR_TEXT_DISABLED,
                    ))
                    .child(ui::dimmed("No files open recently", theme::FONT_SIZE_SM))
                    .into_any_element(),
            );
        } else {
            for (index, path) in self.recent.clone().into_iter().enumerate() {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.to_string_lossy().into_owned());
                recent_rows.push(
                    div()
                        .id(ElementId::named_usize("recent-file", index))
                        .w_full()
                        .h(px(theme::SIZE_INPUT_HEIGHT))
                        .px(px(theme::SPACE_SM))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(theme::SPACE_SM))
                        .rounded(px(theme::RADIUS_INPUT))
                        .cursor_pointer()
                        .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(theme::SPACE_SM))
                                .child(ui::icon(
                                    "icons/file-text.svg",
                                    theme::SIZE_ICON_SM,
                                    theme::COLOR_TEXT_DIMMED,
                                ))
                                .child(ui::text(
                                    name,
                                    theme::FONT_SIZE_SM,
                                    theme::COLOR_TEXT_PRIMARY,
                                )),
                        )
                        .child(ui::dimmed("PGN", theme::FONT_SIZE_XS))
                        .on_click(cx.listener(move |this, _, _, _| {
                            if let Err(err) = this.open_pgn_path(&path) {
                                this.push_toast(err);
                            }
                        }))
                        .into_any_element(),
                );
            }
        }

        let recent = div()
            .mt(px(theme::SPACE_LG))
            .w_full()
            .h(px(
                theme::SIZE_HOME_CARD_HEIGHT + theme::SPACE_XL - theme::SPACE_XXS
            ))
            .p(px(theme::SPACE_MD))
            .flex()
            .flex_col()
            .bg(ui::color(theme::COLOR_BG_SURFACE))
            .border_1()
            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
            .rounded(px(theme::RADIUS_CARD))
            .child(
                div()
                    .h(px(theme::SIZE_TITLEBAR))
                    .flex()
                    .items_start()
                    .pt(px(theme::SIZE_DIVIDER + theme::SIZE_DIVIDER))
                    .gap(px(theme::SPACE_XXS))
                    .text_size(px(theme::FONT_SIZE_LG))
                    .font_weight(ui::font(theme::FONT_WEIGHT_MEDIUM))
                    .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                    .child("Recent Files"),
            )
            .children(recent_rows);

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(theme::SIZE_BUTTON_RADIUS_PAD))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(theme::SIZE_HOME_CARD_GAP))
                    .children(cards),
            )
            .child(recent)
            .into_any_element()
    }

    fn files_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut header_actions: Vec<AnyElement> = Vec::new();
        header_actions.push(
            ui::small_button(
                "files-refresh",
                "Refresh",
                false,
                cx.listener(|this, _, _, _| this.refresh_files()),
            )
            .into_any_element(),
        );
        header_actions.push(
            ui::small_button(
                "files-open",
                "Open file",
                true,
                cx.listener(|this, _, _, _| {
                    this.open_modal(Modal::with_fields(
                        ModalKind::OpenFile,
                        "Open file",
                        &["/path/to/game.pgn"],
                    ));
                }),
            )
            .into_any_element(),
        );

        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, file) in self.files.iter().enumerate() {
            let path = file.path.clone();
            let name = file.name.clone();
            let size = file.size;
            rows.push(
                div()
                    .id(ElementId::named_usize("file-row", index))
                    .w_full()
                    .h(px(theme::SIZE_INPUT_HEIGHT + theme::SPACE_XXS))
                    .px(px(theme::SPACE_SM))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE_SM))
                    .rounded(px(theme::RADIUS_INPUT))
                    .cursor_pointer()
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(theme::SPACE_SM))
                            .child(ui::icon(
                                "icons/file-text.svg",
                                theme::SIZE_ICON_SM,
                                theme::COLOR_TEXT_DIMMED,
                            ))
                            .child(ui::text(
                                name,
                                theme::FONT_SIZE_SM,
                                theme::COLOR_TEXT_PRIMARY,
                            )),
                    )
                    .child(ui::dimmed(
                        format!("{} KB", (size / 1024).max(1)),
                        theme::FONT_SIZE_XS,
                    ))
                    .on_click(cx.listener(move |this, _, _, _| {
                        if let Err(err) = this.open_pgn_path(&path) {
                            this.push_toast(err);
                        }
                    }))
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            rows.push(
                div()
                    .h(px(theme::SIZE_EMPTY_HEIGHT))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(theme::SPACE_SM))
                    .child(ui::icon(
                        "icons/files.svg",
                        theme::SIZE_ICON_LG,
                        theme::COLOR_TEXT_DISABLED,
                    ))
                    .child(ui::dimmed(
                        "No PGN files in the documents folder",
                        theme::FONT_SIZE_SM,
                    ))
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .gap(px(theme::SPACE_LG))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(theme::SPACE_XXS))
                            .child(ui::page_title("Files"))
                            .child(ui::dimmed(
                                self.documents_dir.to_string_lossy().into_owned(),
                                theme::FONT_SIZE_SM,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(theme::SPACE_XS))
                            .children(header_actions),
                    ),
            )
            .child(
                div()
                    .id("files-list")
                    .flex_1()
                    .min_h(px(theme::SIZE_DIVIDER))
                    .overflow_y_scroll()
                    .w_full()
                    .p(px(theme::SPACE_SM))
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XXS))
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                    .rounded(px(theme::RADIUS_CARD))
                    .children(rows),
            )
            .into_any_element()
    }

    fn databases_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(index) = self.db_open {
            if let Some(database) = self.databases.get(index) {
                let name = database.name.clone();
                let mut rows: Vec<AnyElement> = Vec::new();
                for (game_index, game) in database.games.iter().enumerate() {
                    let title = format!("{} - {}", game.white, game.black);
                    let meta = format!("{} · {}", game.result, game.date);
                    let pgn = game.pgn.clone();
                    rows.push(
                        div()
                            .id(ElementId::named_usize("db-game", game_index))
                            .w_full()
                            .h(px(theme::SIZE_INPUT_HEIGHT + theme::SPACE_XXS))
                            .px(px(theme::SPACE_SM))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(theme::SPACE_SM))
                            .rounded(px(theme::RADIUS_INPUT))
                            .cursor_pointer()
                            .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                            .child(ui::text(
                                title,
                                theme::FONT_SIZE_SM,
                                theme::COLOR_TEXT_PRIMARY,
                            ))
                            .child(ui::dimmed(meta, theme::FONT_SIZE_XS))
                            .on_click(cx.listener(move |this, _, _, _| {
                                this.open_summary(&pgn);
                            }))
                            .into_any_element(),
                    );
                }
                if rows.is_empty() {
                    rows.push(
                        ui::dimmed("No games loaded", theme::FONT_SIZE_SM).into_any_element(),
                    );
                }
                return div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .h_full()
                    .gap(px(theme::SPACE_LG))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(theme::SPACE_SM))
                            .child(ui::icon_button(
                                "db-back",
                                "icons/chevron-left.svg",
                                theme::SIZE_ICON_SM,
                                theme::COLOR_TEXT_DIMMED,
                                cx.listener(|this, _, _, _| this.db_open = None),
                            ))
                            .child(ui::page_title(&name))
                            .child(ui::dimmed(
                                format!("{} games", database.games.len()),
                                theme::FONT_SIZE_SM,
                            )),
                    )
                    .child(
                        div()
                            .id("db-games")
                            .flex_1()
                            .min_h(px(theme::SIZE_DIVIDER))
                            .overflow_y_scroll()
                            .w_full()
                            .p(px(theme::SPACE_SM))
                            .flex()
                            .flex_col()
                            .gap(px(theme::SPACE_XXS))
                            .bg(ui::color(theme::COLOR_BG_SURFACE))
                            .border_1()
                            .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                            .rounded(px(theme::RADIUS_CARD))
                            .children(rows),
                    )
                    .into_any_element();
            }
        }

        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, database) in self.databases.iter().enumerate() {
            let name = database.name.clone();
            let path = database.path.to_string_lossy().into_owned();
            let detail = if let Some(error) = &database.error {
                error.clone()
            } else if database.games.is_empty() {
                "Open to load games".to_string()
            } else {
                format!("{} games", database.games.len())
            };
            rows.push(
                div()
                    .id(ElementId::named_usize("db-row", index))
                    .w_full()
                    .px(px(theme::SPACE_SM))
                    .py(px(theme::SPACE_XS))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE_SM))
                    .rounded(px(theme::RADIUS_INPUT))
                    .cursor_pointer()
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.0))
                            .child(ui::text(
                                name,
                                theme::FONT_SIZE_SM,
                                theme::COLOR_TEXT_PRIMARY,
                            ))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(theme::FONT_SIZE_XS))
                                    .text_color(ui::color(theme::COLOR_TEXT_DISABLED))
                                    .child(path),
                            ),
                    )
                    .child(ui::dimmed(detail, theme::FONT_SIZE_XS))
                    .on_click(cx.listener(move |this, _, _, _| this.load_database(index)))
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            rows.push(
                div()
                    .h(px(theme::SIZE_EMPTY_HEIGHT))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(theme::SPACE_SM))
                    .child(ui::icon(
                        "icons/database.svg",
                        theme::SIZE_ICON_LG,
                        theme::COLOR_TEXT_DISABLED,
                    ))
                    .child(ui::dimmed("No databases yet", theme::FONT_SIZE_SM))
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .gap(px(theme::SPACE_LG))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(theme::SPACE_XXS))
                            .child(ui::page_title("Databases"))
                            .child(ui::dimmed(
                                "PGN collections from the ChessLab data folder",
                                theme::FONT_SIZE_SM,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(theme::SPACE_XS))
                            .child(ui::small_button(
                                "db-refresh",
                                "Refresh",
                                false,
                                cx.listener(|this, _, _, _| this.refresh_databases()),
                            ))
                            .child(ui::small_button(
                                "db-add",
                                "Add database",
                                true,
                                cx.listener(|this, _, _, _| {
                                    this.open_modal(Modal::with_fields(
                                        ModalKind::NewDatabase,
                                        "Add database",
                                        &["/path/to/database.pgn"],
                                    ));
                                }),
                            )),
                    ),
            )
            .child(ui::text(
                "DuckDB databases from the original app cannot be read yet; PGN collections are supported.",
                theme::FONT_SIZE_XS,
                theme::COLOR_TEXT_DISABLED,
            ))
            .child(
                div()
                    .id("db-list")
                    .flex_1()
                    .min_h(px(theme::SIZE_DIVIDER))
                    .overflow_y_scroll()
                    .w_full()
                    .p(px(theme::SPACE_SM))
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XXS))
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                    .rounded(px(theme::RADIUS_CARD))
                    .children(rows),
            )
            .into_any_element()
    }

    fn engines_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let path = self.settings.engine_path.clone();
        let running = self.engine.is_some();
        let status = if running {
            "Running"
        } else if path.is_empty() {
            "Not configured"
        } else {
            "Stopped"
        };
        let status_color = if running {
            theme::COLOR_PRIMARY_TEXT
        } else {
            theme::COLOR_TEXT_DIMMED
        };
        let mut children: Vec<AnyElement> = Vec::new();
        children.push(ui::page_title("Engines").into_any_element());
        children.push(
            ui::dimmed(
                "UCI engines provide analysis and computer opponents.",
                theme::FONT_SIZE_SM,
            )
            .into_any_element(),
        );
        children.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_SM))
                .p(px(theme::SPACE_XL))
                .bg(ui::color(theme::COLOR_BG_SURFACE))
                .border_1()
                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                .rounded(px(theme::RADIUS_CARD))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(ui::medium(
                            "Stockfish",
                            theme::FONT_SIZE_LG,
                            theme::COLOR_TEXT_PRIMARY,
                        ))
                        .child(ui::text(status, theme::FONT_SIZE_SM, status_color)),
                )
                .child(ui::text(
                    if path.is_empty() {
                        "No engine found. Install Stockfish or set an explicit path.".to_string()
                    } else {
                        path
                    },
                    theme::FONT_SIZE_XS,
                    theme::COLOR_TEXT_DIMMED,
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(theme::SPACE_XS))
                        .child(ui::small_button(
                            "engine-discover",
                            "Find engine",
                            false,
                            cx.listener(|this, _, _, _| {
                                if let Some(path) = Engine::discover() {
                                    this.settings.engine_path = path.clone();
                                    this.persist_settings();
                                    this.restart_engine();
                                    this.push_toast(format!("Using {path}"));
                                } else {
                                    this.push_toast(
                                        "No Stockfish binary found on PATH".to_string(),
                                    );
                                }
                            }),
                        ))
                        .child(ui::small_button(
                            "engine-set",
                            "Set path",
                            true,
                            cx.listener(|this, _, _, _| {
                                this.open_modal(Modal::with_fields(
                                    ModalKind::EnginePath,
                                    "Engine path",
                                    &["/usr/bin/stockfish"],
                                ));
                            }),
                        )),
                )
                .into_any_element(),
        );
        children.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_SM))
                .p(px(theme::SPACE_XL))
                .bg(ui::color(theme::COLOR_BG_SURFACE))
                .border_1()
                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                .rounded(px(theme::RADIUS_CARD))
                .child(ui::medium(
                    "Analysis limits",
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .child(ui::dimmed(
                    "Analysis depth 20 · Threads 2 · Hash 128 MB · Play levels 1-8",
                    theme::FONT_SIZE_SM,
                ))
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .gap(px(theme::SPACE_LG))
            .children(children)
            .into_any_element()
    }

    fn accounts_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(theme::SPACE_MD))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .p(px(theme::SPACE_XXL))
                    .w(px(theme::SIZE_MODAL_WIDTH))
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                    .rounded(px(theme::RADIUS_CARD))
                    .child(ui::icon(
                        "icons/user.svg",
                        theme::SIZE_ICON_LG,
                        theme::COLOR_TEXT_DISABLED,
                    ))
                    .child(ui::page_title("Accounts"))
                    .child(ui::dimmed(
                        "Sign in to sync your games, studies and puzzle history.",
                        theme::FONT_SIZE_SM,
                    ))
                    .child(ui::button(
                        "account-lichess",
                        "Sign in with Lichess",
                        true,
                        cx.listener(|this, _, _, _| {
                            this.push_toast(
                                "OAuth sign-in is not implemented in the native rewrite"
                                    .to_string(),
                            );
                        }),
                    ))
                    .child(ui::button(
                        "account-chesscom",
                        "Sign in with Chess.com",
                        false,
                        cx.listener(|this, _, _, _| {
                            this.push_toast(
                                "Chess.com sign-in is not implemented in the native rewrite"
                                    .to_string(),
                            );
                        }),
                    )),
            )
            .child(ui::dimmed(
                "Accounts are marked as not ported in PARITY.md.",
                theme::FONT_SIZE_XS,
            ))
            .into_any_element()
    }

    fn switch(&self, on: bool) -> AnyElement {
        let knob = theme::SIZE_ICON_XS + theme::SPACE_XXS;
        div()
            .w(px(theme::SIZE_CONTROLS_WIDTH))
            .h(px(theme::SIZE_INPUT_HEIGHT / 2.0))
            .p(px(theme::SIZE_DIVIDER))
            .flex()
            .items_center()
            .justify_end()
            .when(!on, |this| this.justify_start())
            .rounded(px(theme::SIZE_INPUT_HEIGHT / 4.0))
            .bg(ui::color(if on {
                theme::COLOR_PRIMARY_FILLED
            } else {
                theme::COLOR_BG_SURFACE_ACTIVE
            }))
            .child(
                div()
                    .size(px(knob))
                    .rounded(px(knob / 2.0))
                    .bg(ui::color(theme::COLOR_TEXT_BRIGHT)),
            )
            .into_any_element()
    }

    fn settings_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let row = |label: &'static str,
                   detail: &'static str,
                   switch: AnyElement,
                   id: &'static str,
                   cx: &mut Context<Self>,
                   action: fn(&mut ChessLab)| {
            div()
                .id(id)
                .w_full()
                .min_h(px(theme::SIZE_INPUT_HEIGHT + theme::SPACE_SM))
                .py(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_MD))
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(ui::text(
                            label,
                            theme::FONT_SIZE_SM,
                            theme::COLOR_TEXT_PRIMARY,
                        ))
                        .child(ui::dimmed(detail, theme::FONT_SIZE_XS)),
                )
                .child(switch)
                .on_click(cx.listener(move |this, _, _, _| action(this)))
                .into_any_element()
        };

        let section = |title: &'static str, children: Vec<AnyElement>| {
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .p(px(theme::SPACE_XL))
                .bg(ui::color(theme::COLOR_BG_SURFACE))
                .border_1()
                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                .rounded(px(theme::RADIUS_CARD))
                .child(ui::medium(
                    title,
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .children(children)
                .into_any_element()
        };

        let mut appearance: Vec<AnyElement> = Vec::new();
        appearance.push(row(
            "Show coordinates",
            "File and rank labels on the board",
            self.switch(self.settings.show_coordinates),
            "settings-coords",
            cx,
            |this| this.toggle_coordinates(),
        ));
        appearance.push(row(
            "Highlight last move",
            "Tint the from- and to-squares",
            self.switch(self.settings.highlight_last_move),
            "settings-last",
            cx,
            |this| this.toggle_last_move(),
        ));
        appearance.push(row(
            "Show legal moves",
            "Mark destinations for the selected piece",
            self.switch(self.settings.show_destinations),
            "settings-dests",
            cx,
            |this| this.toggle_destinations(),
        ));

        let animation_open = self.piece_animation_menu;
        let animation = self.settings.piece_animation;
        let mut animation_options: Vec<AnyElement> = Vec::new();
        for (index, option) in PieceAnimation::ALL.into_iter().enumerate() {
            animation_options.push(
                div()
                    .id(ElementId::named_usize("animation-option", index))
                    .h(px(theme::SIZE_INPUT_HEIGHT))
                    .px(px(theme::SPACE_XS))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .rounded(px(theme::RADIUS_INPUT))
                    .text_size(px(theme::FONT_SIZE_SM))
                    .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                    .child(option.label())
                    .on_click(cx.listener(move |this, _, _, _| {
                        this.settings.piece_animation = option;
                        this.piece_animation_menu = false;
                        this.persist_settings();
                    }))
                    .into_any_element(),
            );
        }
        appearance.push(
            div()
                .w_full()
                .py(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_MD))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(ui::text(
                            "Piece Animation",
                            theme::FONT_SIZE_SM,
                            theme::COLOR_TEXT_PRIMARY,
                        ))
                        .child(ui::dimmed(
                            "How fast pieces move on the board",
                            theme::FONT_SIZE_XS,
                        )),
                )
                .child(
                    div()
                        .relative()
                        .w(px(theme::SIZE_TAB_WIDTH))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .id("settings-animation")
                                .h(px(theme::SIZE_BUTTON_HEIGHT))
                                .px(px(theme::SPACE_SM))
                                .flex()
                                .items_center()
                                .justify_between()
                                .cursor_pointer()
                                .rounded(px(theme::RADIUS_INPUT))
                                .bg(ui::color(theme::COLOR_BG_BASE))
                                .border_1()
                                .border_color(ui::color(theme::COLOR_BORDER_DEFAULT))
                                .text_size(px(theme::FONT_SIZE_SM))
                                .child(animation.label())
                                .child(ui::icon(
                                    "icons/chevron-down.svg",
                                    theme::SIZE_ICON_SM,
                                    theme::COLOR_TEXT_DIMMED,
                                ))
                                .on_click(cx.listener(|this, _, _, _| {
                                    this.piece_animation_menu = !this.piece_animation_menu;
                                })),
                        )
                        .when(animation_open, |this| {
                            this.child(
                                div()
                                    .absolute()
                                    .top(px(theme::SIZE_BUTTON_HEIGHT + theme::SPACE_XXS))
                                    .w_full()
                                    .p(px(theme::SPACE_XXS))
                                    .flex()
                                    .flex_col()
                                    .bg(ui::color(theme::COLOR_MENU_BG))
                                    .border_1()
                                    .border_color(ui::color(theme::COLOR_MENU_BORDER))
                                    .rounded(px(theme::RADIUS_BUTTON))
                                    .children(animation_options),
                            )
                        }),
                )
                .into_any_element(),
        );
        appearance.push(
            div()
                .w_full()
                .py(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .justify_between()
                .child(ui::text(
                    "Color scheme",
                    theme::FONT_SIZE_SM,
                    theme::COLOR_TEXT_PRIMARY,
                ))
                .child(ui::dimmed(
                    "Dark (light theme not ported)",
                    theme::FONT_SIZE_XS,
                ))
                .into_any_element(),
        );

        let mut game: Vec<AnyElement> = Vec::new();
        game.push(row(
            "Auto-save",
            "Write edited games back to their files",
            self.switch(self.settings.auto_save),
            "settings-autosave",
            cx,
            |this| {
                this.settings.auto_save = !this.settings.auto_save;
                this.persist_settings();
            },
        ));

        let mut engine_children: Vec<AnyElement> = Vec::new();
        engine_children.push(
            ui::text(
                if self.settings.engine_path.is_empty() {
                    "No engine configured".to_string()
                } else {
                    self.settings.engine_path.clone()
                },
                theme::FONT_SIZE_SM,
                theme::COLOR_TEXT_PRIMARY,
            )
            .into_any_element(),
        );
        engine_children.push(
            div()
                .flex()
                .gap(px(theme::SPACE_XS))
                .child(ui::small_button(
                    "settings-engine",
                    "Set engine path",
                    false,
                    cx.listener(|this, _, _, _| {
                        this.open_modal(Modal::with_fields(
                            ModalKind::EnginePath,
                            "Engine path",
                            &["/usr/bin/stockfish"],
                        ));
                    }),
                ))
                .child(ui::small_button(
                    "settings-engine-find",
                    "Find engine",
                    false,
                    cx.listener(|this, _, _, _| {
                        if let Some(path) = Engine::discover() {
                            this.settings.engine_path = path.clone();
                            this.persist_settings();
                            this.restart_engine();
                            this.push_toast(format!("Using {path}"));
                        } else {
                            this.push_toast("No Stockfish binary found".to_string());
                        }
                    }),
                ))
                .into_any_element(),
        );

        let mut data_children: Vec<AnyElement> = Vec::new();
        data_children.push(
            ui::dimmed(
                format!("Games: {}", self.documents_dir.display()),
                theme::FONT_SIZE_XS,
            )
            .into_any_element(),
        );
        data_children.push(
            ui::dimmed(
                format!("Data: {}", self.data_dir.display()),
                theme::FONT_SIZE_XS,
            )
            .into_any_element(),
        );
        data_children.push(
            ui::small_button("settings-open-folder", "Open documents folder", false, {
                let dir = self.documents_dir.clone();
                move |_, _, _| {
                    let _ = Command::new("xdg-open").arg(&dir).spawn();
                }
            })
            .into_any_element(),
        );

        let mut content: Vec<AnyElement> = Vec::new();
        content.push(
            div()
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_XXS))
                .child(ui::page_title("Settings"))
                .child(ui::dimmed(
                    "Persisted to ~/.config/org.chesslab.app/settings.conf",
                    theme::FONT_SIZE_SM,
                ))
                .into_any_element(),
        );
        content.push(section("Appearance", appearance));
        content.push(section("Game behaviour", game));
        content.push(section("Engine", engine_children));
        content.push(section("Data", data_children));

        div()
            .id("settings-scroll")
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_LG))
            .pb(px(theme::SPACE_XXL))
            .children(content)
            .into_any_element()
    }

    fn modal_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(modal) = self.modal.clone() else {
            return div().into_any_element();
        };
        let mut children: Vec<AnyElement> = Vec::new();
        children.push(ui::page_title(&modal.title).into_any_element());

        if modal.kind == ModalKind::About {
            children.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(ui::icon(
                        "icons/chess.svg",
                        theme::SIZE_ICON_LG,
                        theme::COLOR_PRIMARY_TEXT,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(ui::medium(
                                format!("ChessLab {}", env!("CARGO_PKG_VERSION")),
                                theme::FONT_SIZE_SM,
                                theme::COLOR_TEXT_PRIMARY,
                            ))
                            .child(ui::dimmed("Native GPUI rewrite", theme::FONT_SIZE_XS)),
                    )
                    .into_any_element(),
            );
            children.push(ui::text(
                "A native Rust port of the ChessLab desktop app. Analysis, play, PGN import/export and puzzles run locally. OAuth accounts and DuckDB databases are not ported.",
                theme::FONT_SIZE_SM,
                theme::COLOR_TEXT_PRIMARY,
            ).into_any_element());
            let close = cx.listener(|this, _, _, _| this.close_modal());
            children.push(ui::button("about-close", "Close", true, close).into_any_element());
        } else {
            if modal.kind == ModalKind::ClearSavedData {
                children.push(
                    ui::text(
                        "Are you sure you want to clear all saved data?",
                        theme::FONT_SIZE_SM,
                        theme::COLOR_TEXT_PRIMARY,
                    )
                    .into_any_element(),
                );
            }
            let field_width = theme::SIZE_MODAL_WIDTH - theme::SIZE_MODAL_PAD * 2.0;
            for (index, placeholder) in modal.placeholders.iter().enumerate() {
                let value = modal.fields.get(index).cloned().unwrap_or_default();
                let focused = modal.focus == index;
                let mut field = div()
                    .w_full()
                    .id(("modal-field", index))
                    .cursor_text()
                    .child(ui::field(&value, placeholder, focused, field_width))
                    .on_click(cx.listener(move |this, _, _, _| {
                        if let Some(modal) = &mut this.modal {
                            modal.focus = index;
                        }
                    }));
                if modal.kind == ModalKind::ImportPgn && index == 1 {
                    field = field.h(px(theme::SIZE_BUTTON_HEIGHT));
                }
                children.push(field.into_any_element());
            }
            if let Some(error) = &modal.error {
                children.push(
                    ui::text(error.clone(), theme::FONT_SIZE_XS, theme::COLOR_ERROR)
                        .into_any_element(),
                );
            }
            let submit_label = match modal.kind {
                ModalKind::ImportPgn => "Import",
                ModalKind::OpenFile => "Open",
                ModalKind::EnginePath => "Start engine",
                ModalKind::LoadFen => "Load",
                ModalKind::EditPosition => "Apply",
                ModalKind::NewPuzzle => "Add puzzle",
                ModalKind::NewDatabase => "Add database",
                ModalKind::Annotate => "Save comment",
                ModalKind::ClearSavedData => "Clear data",
                _ => "Confirm",
            };
            children.push(
                div()
                    .flex()
                    .gap(px(theme::SPACE_XS))
                    .justify_end()
                    .child(ui::small_button(
                        "modal-cancel",
                        "Cancel",
                        false,
                        cx.listener(|this, _, _, _| this.close_modal()),
                    ))
                    .child(ui::small_button(
                        "modal-submit",
                        submit_label,
                        true,
                        cx.listener(|this, _, window, cx| {
                            this.submit_modal(window, cx);
                        }),
                    ))
                    .into_any_element(),
            );
        }

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(ui::color(theme::COLOR_BG_OVERLAY))
            .child(
                div()
                    .w(px(theme::SIZE_MODAL_WIDTH))
                    .p(px(theme::SIZE_MODAL_PAD))
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_MD))
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_1()
                    .border_color(ui::color(theme::COLOR_BORDER_SUBTLE))
                    .rounded(px(theme::RADIUS_MODAL))
                    .children(children),
            )
            .into_any_element()
    }
}
