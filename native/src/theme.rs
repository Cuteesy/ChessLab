//! Design tokens measured from the original ChessLab UI.
//! Every constant is tagged with the token it implements; see parity/tokens.json.
//! Component code must read these values and never write its own literals.

/// token: color.bg.base
pub const COLOR_BG_BASE: u32 = 0x1a1b1eff;

/// token: color.bg.surface
pub const COLOR_BG_SURFACE: u32 = 0x25262bff;

/// token: color.bg.surface_hover
pub const COLOR_BG_SURFACE_HOVER: u32 = 0x2c2e33ff;

/// token: color.bg.surface_active
pub const COLOR_BG_SURFACE_ACTIVE: u32 = 0x373a40ff;

/// token: color.bg.input
pub const COLOR_BG_INPUT: u32 = 0x1a1b1eff;

/// token: color.bg.overlay
pub const COLOR_BG_OVERLAY: u32 = 0x00000080;

/// token: color.border.default
pub const COLOR_BORDER_DEFAULT: u32 = 0x373a40ff;

/// token: color.border.subtle
pub const COLOR_BORDER_SUBTLE: u32 = 0x2c2e33ff;

/// token: color.text.primary
pub const COLOR_TEXT_PRIMARY: u32 = 0xc1c2c5ff;

/// token: color.text.dimmed
pub const COLOR_TEXT_DIMMED: u32 = 0x909296ff;

/// token: color.text.bright
pub const COLOR_TEXT_BRIGHT: u32 = 0xffffffff;

/// token: color.text.disabled
pub const COLOR_TEXT_DISABLED: u32 = 0x5c5f66ff;

/// token: color.text.on_primary
pub const COLOR_TEXT_ON_PRIMARY: u32 = 0xffffffff;

/// token: color.primary.filled
pub const COLOR_PRIMARY_FILLED: u32 = 0x1971c2ff;

/// token: color.primary.text
pub const COLOR_PRIMARY_TEXT: u32 = 0x74c0fcff;

/// token: color.primary.light_bg
pub const COLOR_PRIMARY_LIGHT_BG: u32 = 0x243547ff;

/// token: color.primary.light_hover
pub const COLOR_PRIMARY_LIGHT_HOVER: u32 = 0x2b4159ff;

/// token: color.board.light
pub const COLOR_BOARD_LIGHT: u32 = 0xe9ecefff;

/// token: color.board.dark
pub const COLOR_BOARD_DARK: u32 = 0x868e96ff;

/// token: color.board.selected
pub const COLOR_BOARD_SELECTED: u32 = 0x339af080;

/// token: color.board.last_move
pub const COLOR_BOARD_LAST_MOVE: u32 = 0xf7d64a55;

/// token: color.board.coord_dark
pub const COLOR_BOARD_COORD_DARK: u32 = 0x484848cc;

/// token: color.board.coord_light
pub const COLOR_BOARD_COORD_LIGHT: u32 = 0xffffffcc;

/// token: color.eval.white
pub const COLOR_EVAL_WHITE: u32 = 0xced4daff;

/// token: color.eval.black
pub const COLOR_EVAL_BLACK: u32 = 0x373a40ff;

/// token: color.eval.on_dark
pub const COLOR_EVAL_ON_DARK: u32 = 0x141517ff;

/// token: color.error
pub const COLOR_ERROR: u32 = 0xfa5252ff;

/// token: color.window.close_hover
pub const COLOR_WINDOW_CLOSE_HOVER: u32 = 0xc92a2aff;

/// token: color.menu.bg
pub const COLOR_MENU_BG: u32 = 0x25262bff;

/// token: color.menu.border
pub const COLOR_MENU_BORDER: u32 = 0x373a40ff;

/// token: color.scrollbar
pub const COLOR_SCROLLBAR: u32 = 0x5c5f66ff;

/// token: color.badge.orange_bg
pub const COLOR_BADGE_ORANGE_BG: u32 = 0xff922b26;

/// token: color.badge.orange_text
pub const COLOR_BADGE_ORANGE_TEXT: u32 = 0xffa94dff;

/// token: space.xxs
pub const SPACE_XXS: f32 = 4.0;

/// token: space.xs
pub const SPACE_XS: f32 = 10.0;

/// token: space.sm
pub const SPACE_SM: f32 = 12.0;

/// token: space.md
pub const SPACE_MD: f32 = 16.0;

/// token: space.lg
pub const SPACE_LG: f32 = 20.0;

/// token: space.xl
pub const SPACE_XL: f32 = 24.0;

/// token: space.xxl
pub const SPACE_XXL: f32 = 32.0;

/// token: size.titlebar
pub const SIZE_TITLEBAR: f32 = 36.0;

/// token: size.rail
pub const SIZE_RAIL: f32 = 48.0;

/// token: size.rail_item
pub const SIZE_RAIL_ITEM: f32 = 48.0;

/// token: size.rail_active_bar
pub const SIZE_RAIL_ACTIVE_BAR: f32 = 3.0;

/// token: size.tabbar
pub const SIZE_TABBAR: f32 = 36.0;

/// token: size.tab_height
pub const SIZE_TAB_HEIGHT: f32 = 35.0;

/// token: size.tab_width
pub const SIZE_TAB_WIDTH: f32 = 148.0;

/// token: size.tab_close
pub const SIZE_TAB_CLOSE: f32 = 22.0;

/// token: size.new_tab
pub const SIZE_NEW_TAB: f32 = 35.0;

/// token: size.window_control
pub const SIZE_WINDOW_CONTROL: f32 = 46.0;

/// token: size.logo
pub const SIZE_LOGO: f32 = 20.0;

/// token: size.icon_nav
pub const SIZE_ICON_NAV: f32 = 24.0;

/// token: size.icon_card
pub const SIZE_ICON_CARD: f32 = 60.0;

/// token: size.icon_sm
pub const SIZE_ICON_SM: f32 = 16.0;

/// token: size.icon_xs
pub const SIZE_ICON_XS: f32 = 14.0;

/// token: size.icon_lg
pub const SIZE_ICON_LG: f32 = 48.0;

/// token: size.home_card_height
pub const SIZE_HOME_CARD_HEIGHT: f32 = 250.0;

/// token: size.home_card_gap
pub const SIZE_HOME_CARD_GAP: f32 = 16.0;

/// token: size.button_height
pub const SIZE_BUTTON_HEIGHT: f32 = 36.0;

/// token: size.input_height
pub const SIZE_INPUT_HEIGHT: f32 = 36.0;

/// token: size.empty_height
pub const SIZE_EMPTY_HEIGHT: f32 = 200.0;

/// token: size.page_pad
pub const SIZE_PAGE_PAD: f32 = 10.0;

/// token: size.detail_pad
pub const SIZE_DETAIL_PAD: f32 = 12.0;

/// token: size.analysis_gap
pub const SIZE_ANALYSIS_GAP: f32 = 8.0;

/// token: size.panel_header
pub const SIZE_PANEL_HEADER: f32 = 36.0;

/// token: size.notation_row
pub const SIZE_NOTATION_ROW: f32 = 28.0;

/// token: size.modal_width
pub const SIZE_MODAL_WIDTH: f32 = 520.0;

/// token: size.modal_pad
pub const SIZE_MODAL_PAD: f32 = 24.0;

/// token: size.scrollbar
pub const SIZE_SCROLLBAR: f32 = 6.0;

/// token: size.board_coord
pub const SIZE_BOARD_COORD: f32 = 12.0;

/// token: size.board_bar_height
pub const SIZE_BOARD_BAR_HEIGHT: f32 = 24.0;

/// token: size.eval_width
pub const SIZE_EVAL_WIDTH: f32 = 25.0;

/// token: size.controls_width
pub const SIZE_CONTROLS_WIDTH: f32 = 32.0;

/// token: size.button_radius_pad
pub const SIZE_BUTTON_RADIUS_PAD: f32 = 0.0;

/// token: size.header_line
pub const SIZE_HEADER_LINE: f32 = 1.0;

/// token: size.titlebar_divider
pub const SIZE_TITLEBAR_DIVIDER: f32 = 1.0;

/// token: size.divider
pub const SIZE_DIVIDER: f32 = 1.0;

/// token: radius.card
pub const RADIUS_CARD: f32 = 8.0;

/// token: radius.button
pub const RADIUS_BUTTON: f32 = 8.0;

/// token: radius.input
pub const RADIUS_INPUT: f32 = 4.0;

/// token: radius.tab
pub const RADIUS_TAB: f32 = 0.0;

/// token: radius.modal
pub const RADIUS_MODAL: f32 = 8.0;

/// token: radius.scrollbar
pub const RADIUS_SCROLLBAR: f32 = 4.0;

/// token: font.family
pub const FONT_FAMILY: &str = "Roboto";

/// token: font.size.body
pub const FONT_SIZE_BODY: f32 = 16.0;

/// token: font.size.sm
pub const FONT_SIZE_SM: f32 = 14.0;

/// token: font.size.xs
pub const FONT_SIZE_XS: f32 = 12.0;

/// token: font.size.lg
pub const FONT_SIZE_LG: f32 = 18.0;

/// token: font.size.xl
pub const FONT_SIZE_XL: f32 = 20.0;

/// token: font.size.title
pub const FONT_SIZE_TITLE: f32 = 24.0;

/// token: font.size.menubar
pub const FONT_SIZE_MENUBAR: f32 = 12.8;

/// token: font.size.tab
pub const FONT_SIZE_TAB: f32 = 12.8;

/// token: font.line_height
pub const FONT_LINE_HEIGHT: f32 = 1.55;

/// token: font.weight.regular
pub const FONT_WEIGHT_REGULAR: f32 = 400.0;

/// token: font.weight.medium
pub const FONT_WEIGHT_MEDIUM: f32 = 500.0;

/// token: font.weight.bold
pub const FONT_WEIGHT_BOLD: f32 = 700.0;

/// token: layout.analysis_left
pub const LAYOUT_ANALYSIS_LEFT: f32 = 0.55;

/// token: motion.fast
pub const MOTION_FAST: f32 = 100.0;

/// token: motion.piece_animation.fast
pub const MOTION_PIECE_FAST: f32 = 120.0;

/// token: motion.piece_animation.normal
pub const MOTION_PIECE_NORMAL: f32 = 200.0;

/// token: motion.piece_animation.slow
pub const MOTION_PIECE_SLOW: f32 = 400.0;

/// token: size.window_width
pub const SIZE_WINDOW_WIDTH: f32 = 1240.0;

/// token: size.window_height
pub const SIZE_WINDOW_HEIGHT: f32 = 830.0;

/// token: size.window_min_width
pub const SIZE_WINDOW_MIN_WIDTH: f32 = 900.0;

/// token: size.window_min_height
pub const SIZE_WINDOW_MIN_HEIGHT: f32 = 620.0;

/// token: size.float_window_width
pub const SIZE_FLOAT_WINDOW_WIDTH: f32 = 520.0;

/// token: size.float_window_height
pub const SIZE_FLOAT_WINDOW_HEIGHT: f32 = 600.0;
