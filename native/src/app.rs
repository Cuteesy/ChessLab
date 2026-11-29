//! Application state, navigation, persistence and non-visual behaviour.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use gpui::{prelude::*, *};
use shakmaty::{Color, Position, Square};

use crate::chess::GameState;
use crate::engine::Engine;
use crate::theme;
use crate::ui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Files,
    Databases,
    Engines,
    Accounts,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    Home,
    Analysis(u64),
    Play,
    Puzzles,
}

pub struct Tab {
    pub kind: TabKind,
    pub title: SharedString,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Analysis,
    Database,
    Annotate,
    Info,
}

impl Panel {
    pub fn label(self) -> &'static str {
        match self {
            Panel::Analysis => "Analysis",
            Panel::Database => "Database",
            Panel::Annotate => "Annotate",
            Panel::Info => "Info",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Panel::Analysis => "icons/zoom-check.svg",
            Panel::Database => "icons/database.svg",
            Panel::Annotate => "icons/notes.svg",
            Panel::Info => "icons/info-circle.svg",
        }
    }

    pub const ALL: [Panel; 4] = [
        Panel::Analysis,
        Panel::Database,
        Panel::Annotate,
        Panel::Info,
    ];
}

#[derive(Clone)]
pub struct AnalysisTab {
    pub id: u64,
    pub game: GameState,
    pub title: SharedString,
    pub flipped: bool,
    pub selected: Option<Square>,
    pub panel: Panel,
    pub engine_on: bool,
    pub settings_open: bool,
    pub depth: u32,
    pub human_side: Color,
    pub notation_hidden: bool,
    pub comment: String,
    pub comments: Vec<(usize, String)>,
    pub origin: Option<PathBuf>,
}

pub struct FloatingBoard {
    position: shakmaty::Chess,
    orientation: bool,
    last: Option<(Square, Square)>,
    score: Option<String>,
    depth: Option<u32>,
}

impl FloatingBoard {
    pub fn new(
        position: shakmaty::Chess,
        orientation: bool,
        last: Option<(Square, Square)>,
        score: Option<String>,
        depth: Option<u32>,
    ) -> Self {
        Self {
            position,
            orientation,
            last,
            score,
            depth,
        }
    }
}

impl Render for FloatingBoard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let board = (f32::from(viewport.width) - theme::SPACE_SM * 2.0)
            .min(f32::from(viewport.height) - theme::SIZE_TITLEBAR - theme::SPACE_SM * 2.0);
        let turn = if self.position.turn() == Color::White {
            "White to move"
        } else {
            "Black to move"
        };
        let score = self.score.clone().unwrap_or_default();
        let depth = self
            .depth
            .map(|depth| format!("d{depth}"))
            .unwrap_or_default();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(ui::color(theme::COLOR_BG_BASE))
            .font_family(theme::FONT_FAMILY)
            .text_size(px(theme::FONT_SIZE_BODY))
            .text_color(ui::color(theme::COLOR_TEXT_PRIMARY))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .h(px(theme::SIZE_TITLEBAR))
                    .px(px(theme::SPACE_XS))
                    .bg(ui::color(theme::COLOR_BG_SURFACE))
                    .border_b_1()
                    .border_color(ui::color(theme::COLOR_BORDER_SUBTLE))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(theme::SPACE_XS))
                            .window_control_area(WindowControlArea::Drag)
                            .child(
                                div()
                                    .text_size(px(theme::FONT_SIZE_XS))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child("ChessLab Float"),
                            )
                            .child(ui::dimmed(turn, theme::FONT_SIZE_XS)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(theme::SPACE_XS))
                            .when(!score.is_empty(), |this| {
                                this.child(
                                    div()
                                        .text_size(px(theme::FONT_SIZE_XS))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .child(score),
                                )
                            })
                            .when(!depth.is_empty(), |this| {
                                this.child(ui::dimmed(depth, theme::FONT_SIZE_XS))
                            })
                            .child(
                                div()
                                    .id("float-close")
                                    .size(px(theme::SIZE_ICON_SM))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .rounded(px(theme::RADIUS_INPUT))
                                    .hover(|this| this.bg(ui::color(theme::COLOR_BG_SURFACE_HOVER)))
                                    .on_click(|_, window, _| window.remove_window())
                                    .child("×"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(theme::SPACE_SM))
                    .child(crate::analysis::chessboard(
                        &self.position,
                        self.orientation,
                        None,
                        self.last,
                        &[],
                        board,
                        true,
                        true,
                        None,
                        0.0,
                        |_, _, _| {},
                    )),
            )
    }
}

pub struct PlayTab {
    pub game: GameState,
    pub player: Color,
    pub started: bool,
    pub level: usize,
    pub flipped: bool,
    pub selected: Option<Square>,
    pub result: Option<String>,
    pub thinking: bool,
    pub human_opponent: bool,
    pub start_fen: Option<String>,
}

impl PlayTab {
    pub fn new() -> Self {
        Self {
            game: GameState::new(),
            player: Color::White,
            started: false,
            level: 4,
            flipped: false,
            selected: None,
            result: None,
            thinking: false,
            human_opponent: false,
            start_fen: None,
        }
    }

    pub fn depth(&self) -> u32 {
        match self.level {
            0 => 2,
            1 => 4,
            2 => 6,
            3 => 9,
            4 => 12,
            5 => 15,
            6 => 18,
            _ => 22,
        }
    }

    pub fn level_name(&self) -> &'static str {
        match self.level {
            0 => "Beginner",
            1 => "Casual",
            2 => "Club",
            3 => "Intermediate",
            4 => "Advanced",
            5 => "Strong",
            6 => "Expert",
            _ => "Maximum",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PuzzleStatus {
    Incomplete,
    Correct,
    Incorrect,
}

#[derive(Clone)]
pub struct Puzzle {
    pub id: u32,
    pub fen: String,
    pub moves: Vec<String>,
    pub rating: u32,
    pub themes: Vec<&'static str>,
}

pub struct PuzzleTab {
    pub game: GameState,
    pub index: usize,
    pub solution: Vec<String>,
    pub step: usize,
    pub selected: Option<Square>,
    pub status: PuzzleStatus,
    pub revealed: bool,
    pub hint: Option<(Square, Square)>,
    pub flipped_override: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PieceAnimation {
    None,
    Fast,
    Normal,
    Slow,
}

impl PieceAnimation {
    pub const ALL: [PieceAnimation; 4] = [
        PieceAnimation::None,
        PieceAnimation::Fast,
        PieceAnimation::Normal,
        PieceAnimation::Slow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PieceAnimation::None => "None",
            PieceAnimation::Fast => "Fast",
            PieceAnimation::Normal => "Normal",
            PieceAnimation::Slow => "Slow",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            PieceAnimation::None => "none",
            PieceAnimation::Fast => "fast",
            PieceAnimation::Normal => "normal",
            PieceAnimation::Slow => "slow",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "none" => PieceAnimation::None,
            "fast" => PieceAnimation::Fast,
            "slow" => PieceAnimation::Slow,
            _ => PieceAnimation::Normal,
        }
    }

    pub fn duration_ms(self) -> f32 {
        match self {
            PieceAnimation::None => 0.0,
            PieceAnimation::Fast => theme::MOTION_PIECE_FAST,
            PieceAnimation::Normal => theme::MOTION_PIECE_NORMAL,
            PieceAnimation::Slow => theme::MOTION_PIECE_SLOW,
        }
    }
}

pub struct Settings {
    pub show_coordinates: bool,
    pub highlight_last_move: bool,
    pub show_destinations: bool,
    pub auto_save: bool,
    pub piece_animation: PieceAnimation,
    pub engine_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_coordinates: true,
            highlight_last_move: true,
            show_destinations: true,
            auto_save: true,
            piece_animation: PieceAnimation::Normal,
            engine_path: String::new(),
        }
    }
}

pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

pub struct GameSummary {
    pub white: String,
    pub black: String,
    pub result: String,
    pub date: String,
    pub pgn: String,
}

pub struct DatabaseEntry {
    pub name: String,
    pub path: PathBuf,
    pub games: Vec<GameSummary>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModalKind {
    ImportPgn,
    OpenFile,
    EnginePath,
    LoadFen,
    EditPosition,
    NewPuzzle,
    NewDatabase,
    Annotate,
    ClearSavedData,
    About,
    ConfirmQuit,
}

#[derive(Clone)]
pub struct Modal {
    pub kind: ModalKind,
    pub title: String,
    pub fields: Vec<String>,
    pub placeholders: Vec<String>,
    pub focus: usize,
    pub error: Option<String>,
}

impl Modal {
    pub fn new(kind: ModalKind, title: &str) -> Self {
        Self {
            kind,
            title: title.to_string(),
            fields: Vec::new(),
            placeholders: Vec::new(),
            focus: 0,
            error: None,
        }
    }

    pub fn with_fields(kind: ModalKind, title: &str, placeholders: &[&str]) -> Self {
        let mut modal = Self::new(kind, title);
        modal.placeholders = placeholders.iter().map(|p| p.to_string()).collect();
        modal.fields = vec![String::new(); placeholders.len()];
        modal
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuKind {
    File,
    View,
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    NewTab,
    OpenFile,
    ImportPgn,
    LoadFen,
    SavePgn,
    Quit,
    ToggleCoordinates,
    ToggleLastMove,
    ToggleDestinations,
    FlipBoard,
    Settings,
    ToggleSidebar,
    ToggleTabBar,
    FloatingBoard,
    Reload,
    Fullscreen,
    UpstreamProject,
    ClearSavedData,
    OpenLogs,
    About,
}

impl MenuAction {
    pub fn label(self) -> &'static str {
        match self {
            MenuAction::NewTab => "New Tab",
            MenuAction::OpenFile => "Open File",
            MenuAction::ImportPgn => "Import PGN...",
            MenuAction::LoadFen => "Load FEN...",
            MenuAction::SavePgn => "Save PGN",
            MenuAction::Quit => "Exit",
            MenuAction::ToggleCoordinates => "Show Coordinates",
            MenuAction::ToggleLastMove => "Highlight Last Move",
            MenuAction::ToggleDestinations => "Show Legal Moves",
            MenuAction::FlipBoard => "Flip Board",
            MenuAction::Settings => "Settings",
            MenuAction::ToggleSidebar => "Toggle Sidebar",
            MenuAction::ToggleTabBar => "Toggle Tab Bar",
            MenuAction::FloatingBoard => "Floating board",
            MenuAction::Reload => "Reload",
            MenuAction::Fullscreen => "Toggle Fullscreen",
            MenuAction::UpstreamProject => "Upstream project",
            MenuAction::ClearSavedData => "Clear saved data",
            MenuAction::OpenLogs => "Open Logs",
            MenuAction::About => "About",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            MenuAction::NewTab => "Ctrl+T",
            MenuAction::OpenFile => "Ctrl+O",
            MenuAction::ImportPgn => "Ctrl+Shift+O",
            MenuAction::LoadFen => "Ctrl+Shift+F",
            MenuAction::SavePgn => "Ctrl+S",
            MenuAction::ToggleSidebar => "Ctrl+Shift+B",
            MenuAction::ToggleTabBar => "Ctrl+Shift+T",
            MenuAction::Reload => "Ctrl+R",
            MenuAction::Fullscreen => "F11",
            MenuAction::FlipBoard => "F",
            _ => "",
        }
    }
}

pub struct ChessLab {
    pub(crate) focus: FocusHandle,
    pub(crate) page: Page,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active_tab: usize,
    pub(crate) analyses: Vec<AnalysisTab>,
    pub(crate) play: PlayTab,
    pub(crate) puzzle: PuzzleTab,
    pub(crate) puzzles: Vec<Puzzle>,
    pub(crate) files: Vec<FileEntry>,
    pub(crate) recent: Vec<PathBuf>,
    pub(crate) databases: Vec<DatabaseEntry>,
    pub(crate) db_open: Option<usize>,
    pub(crate) db_query: String,
    pub(crate) settings: Settings,
    pub(crate) modal: Option<Modal>,
    pub(crate) menu: Option<MenuKind>,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) engine: Option<Engine>,
    pub(crate) engine_failed: bool,
    pub(crate) engine_fen: Option<String>,
    pub(crate) next_id: u64,
    pub(crate) documents_dir: PathBuf,
    pub(crate) data_dir: PathBuf,
    pub(crate) config_dir: PathBuf,
    pub(crate) window_maximized: bool,
    pub(crate) hint_depth: u32,
    pub(crate) piece_animation_menu: bool,
    pub(crate) show_sidebar: bool,
    pub(crate) show_tabbar: bool,
}

impl ChessLab {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let home = PathBuf::from(home);
        let documents_dir = if home.join("Documents").is_dir() {
            home.join("Documents").join("ChessLab")
        } else {
            home.join("ChessLab")
        };
        let data_dir = home.join(".local/share/org.chesslab.app");
        let config_dir = home.join(".config/org.chesslab.app");
        let _ = fs::create_dir_all(&documents_dir);
        let _ = fs::create_dir_all(data_dir.join("db"));
        let _ = fs::create_dir_all(data_dir.join("puzzles"));
        let _ = fs::create_dir_all(&config_dir);

        let settings = load_settings(&config_dir.join("settings.conf"));
        let engine_path = if settings.engine_path.is_empty() {
            Engine::discover().unwrap_or_default()
        } else {
            settings.engine_path.clone()
        };
        let mut settings = settings;
        if settings.engine_path.is_empty() {
            settings.engine_path = engine_path.clone();
        }

        let files = scan_pgns(&documents_dir, 2);
        let recent: Vec<PathBuf> = fs::read_to_string(data_dir.join("recent.txt"))
            .ok()
            .map(|text| {
                text.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(PathBuf::from)
                    .filter(|path| path.exists())
                    .take(6)
                    .collect()
            })
            .unwrap_or_default();
        let databases = scan_databases(&data_dir.join("db"));
        let puzzles = bundled_puzzles();
        let first_puzzle = puzzles.first().cloned();

        let focus = cx.focus_handle();
        window.focus(&focus);
        window.set_window_title("ChessLab");

        let mut app = Self {
            focus,
            page: Page::Home,
            tabs: vec![Tab {
                kind: TabKind::Home,
                title: "New Tab".into(),
            }],
            active_tab: 0,
            analyses: Vec::new(),
            play: PlayTab::new(),
            puzzle: PuzzleTab::new(first_puzzle, &puzzles),
            puzzles,
            files,
            recent,
            databases,
            db_open: None,
            db_query: String::new(),
            settings,
            modal: None,
            menu: None,
            toast: None,
            engine: None,
            engine_failed: false,
            engine_fen: None,
            next_id: 1,
            documents_dir,
            data_dir,
            config_dir,
            window_maximized: false,
            hint_depth: 20,
            piece_animation_menu: false,
            show_sidebar: true,
            show_tabbar: true,
        };
        app.spawn_engine();
        app
    }

    // ---- navigation -----------------------------------------------------

    pub(crate) fn active_kind(&self) -> Option<TabKind> {
        self.tabs.get(self.active_tab).map(|tab| tab.kind)
    }

    pub(crate) fn active_analysis(&self) -> Option<&AnalysisTab> {
        match self.active_kind() {
            Some(TabKind::Analysis(id)) => self.analyses.iter().find(|a| a.id == id),
            _ => None,
        }
    }

    pub(crate) fn active_analysis_mut(&mut self) -> Option<&mut AnalysisTab> {
        let id = match self.active_kind() {
            Some(TabKind::Analysis(id)) => id,
            _ => return None,
        };
        self.analyses.iter_mut().find(|a| a.id == id)
    }

    pub(crate) fn set_page(&mut self, page: Page) {
        self.page = page;
        self.menu = None;
        if page == Page::Home && self.tabs.is_empty() {
            self.new_home_tab();
        }
        if page == Page::Databases {
            self.db_open = None;
        }
    }

    pub(crate) fn new_home_tab(&mut self) {
        self.tabs.push(Tab {
            kind: TabKind::Home,
            title: "New Tab".into(),
        });
        self.active_tab = self.tabs.len() - 1;
        self.page = Page::Home;
    }

    pub(crate) fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active_tab = index;
            self.page = Page::Home;
            self.engine_fen = None;
            self.menu = None;
        }
    }

    pub(crate) fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 {
            return;
        }
        let removed = self.tabs.remove(index);
        if let TabKind::Analysis(id) = removed.kind {
            self.analyses.retain(|a| a.id != id);
        }
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if index < self.active_tab {
            self.active_tab -= 1;
        }
        self.engine_fen = None;
    }

    pub(crate) fn open_analysis(&mut self, game: GameState, title: String) {
        let id = self.next_id;
        self.next_id += 1;
        let title: SharedString = title.into();
        self.analyses.push(AnalysisTab {
            id,
            game,
            title: title.clone(),
            flipped: false,
            selected: None,
            panel: Panel::Analysis,
            engine_on: self.engine.is_some(),
            settings_open: false,
            depth: self.hint_depth,
            human_side: Color::White,
            notation_hidden: false,
            comment: String::new(),
            comments: Vec::new(),
            origin: None,
        });
        self.tabs.push(Tab {
            kind: TabKind::Analysis(id),
            title,
        });
        self.active_tab = self.tabs.len() - 1;
        self.page = Page::Home;
        self.engine_fen = None;
    }

    pub(crate) fn new_analysis(&mut self) {
        self.open_analysis(GameState::new(), "Analysis Board".to_string());
    }

    pub(crate) fn new_repertoire(&mut self) {
        let mut game = GameState::new();
        game.headers.set("Event", "New Repertoire");
        self.open_analysis(game, "New Repertoire".to_string());
    }

    pub(crate) fn open_play(&mut self) {
        self.play = PlayTab::new();
        if let Some(index) = self.tabs.iter().position(|t| t.kind == TabKind::Play) {
            self.active_tab = index;
        } else {
            self.tabs.push(Tab {
                kind: TabKind::Play,
                title: "Play".into(),
            });
            self.active_tab = self.tabs.len() - 1;
        }
        self.page = Page::Home;
        self.engine_fen = None;
    }

    pub(crate) fn open_puzzles(&mut self) {
        if let Some(index) = self.tabs.iter().position(|t| t.kind == TabKind::Puzzles) {
            self.active_tab = index;
        } else {
            self.tabs.push(Tab {
                kind: TabKind::Puzzles,
                title: "Puzzles".into(),
            });
            self.active_tab = self.tabs.len() - 1;
        }
        self.page = Page::Home;
        self.engine_fen = None;
    }

    pub(crate) fn refresh_files(&mut self) {
        self.files = scan_pgns(&self.documents_dir, 2);
    }

    pub(crate) fn refresh_databases(&mut self) {
        self.databases = scan_databases(&self.data_dir.join("db"));
    }

    // ---- files and games ------------------------------------------------

    pub(crate) fn open_pgn_path(&mut self, path: &Path) -> Result<(), String> {
        let text = fs::read_to_string(path).map_err(|err| format!("Cannot read file: {err}"))?;
        let game = GameState::from_pgn(&text).map_err(|err| format!("Invalid PGN: {err}"))?;
        let name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Game".to_string());
        let title = game
            .headers
            .get("Event")
            .filter(|event| *event != "?")
            .map(str::to_string)
            .unwrap_or(name);
        self.open_analysis(game, title);
        if let Some(tab) = self.active_analysis_mut() {
            tab.origin = Some(path.to_path_buf());
        }
        self.remember_file(path);
        Ok(())
    }

    pub(crate) fn remember_file(&mut self, path: &Path) {
        self.recent.retain(|item| item != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(6);
        let text = self
            .recent
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(self.data_dir.join("recent.txt"), text);
        self.refresh_files();
    }

    pub(crate) fn save_active(&mut self, as_new: bool) -> Result<PathBuf, String> {
        let tab = self
            .active_analysis()
            .ok_or_else(|| "No analysis tab is open".to_string())?;
        let pgn = tab.game.to_pgn();
        let origin = tab.origin.clone();
        let fallback = tab.title.to_string();
        let path = if !as_new { origin } else { None }.unwrap_or_else(|| {
            self.documents_dir
                .join(format!("{}.pgn", sanitize(&fallback)))
        });
        fs::write(&path, pgn).map_err(|err| format!("Cannot save: {err}"))?;
        if let Some(tab) = self.active_analysis_mut() {
            tab.origin = Some(path.clone());
            tab.game.dirty = false;
        }
        self.remember_file(&path);
        Ok(path)
    }

    pub(crate) fn load_database(&mut self, index: usize) {
        let Some(entry) = self.databases.get_mut(index) else {
            return;
        };
        if entry.error.is_some() {
            return;
        }
        if !entry.games.is_empty() {
            self.db_open = Some(index);
            return;
        }
        let path = entry.path.clone();
        if path.extension().and_then(|ext| ext.to_str()) == Some("duckdb") {
            entry.error =
                Some("DuckDB puzzle databases are not supported by the native rewrite".to_string());
            return;
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                entry.error = Some(format!("Cannot read database: {err}"));
                return;
            }
        };
        let games = split_games(&text)
            .into_iter()
            .take(500)
            .filter_map(|chunk| {
                let parsed = GameState::from_pgn(&chunk).ok()?;
                Some(GameSummary {
                    white: parsed.headers.get("White").unwrap_or("?").to_string(),
                    black: parsed.headers.get("Black").unwrap_or("?").to_string(),
                    result: parsed.headers.get("Result").unwrap_or("*").to_string(),
                    date: parsed.headers.get("Date").unwrap_or("?").to_string(),
                    pgn: chunk,
                })
            })
            .collect();
        entry.games = games;
        self.db_open = Some(index);
    }

    pub(crate) fn open_summary(&mut self, pgn: &str) {
        match GameState::from_pgn(pgn) {
            Ok(game) => {
                let title = game
                    .headers
                    .get("White")
                    .map(|white| {
                        let black = game.headers.get("Black").unwrap_or("?");
                        format!("{white} - {black}")
                    })
                    .unwrap_or_else(|| "Game".to_string());
                self.open_analysis(game, title);
            }
            Err(err) => self.push_toast(format!("Invalid game: {err}")),
        }
    }

    // ---- engine ---------------------------------------------------------

    pub(crate) fn spawn_engine(&mut self) {
        if self.engine.is_some() || self.engine_failed {
            return;
        }
        let path = self.settings.engine_path.clone();
        if path.is_empty() {
            return;
        }
        match Engine::spawn(&path) {
            Ok(engine) => {
                self.engine = Some(engine);
                self.engine_failed = false;
            }
            Err(err) => {
                self.engine_failed = true;
                self.push_toast(format!("Engine failed to start: {err}"));
            }
        }
    }

    pub(crate) fn restart_engine(&mut self) {
        self.engine = None;
        self.engine_failed = false;
        self.engine_fen = None;
        self.spawn_engine();
    }

    pub(crate) fn ensure_engine(&mut self, fen: String, depth: u32) {
        if self.engine.is_none() {
            return;
        }
        if self.engine_fen.as_deref() == Some(fen.as_str()) {
            return;
        }
        if let Some(engine) = &mut self.engine {
            if engine.analyse(&fen, depth).is_ok() {
                self.engine_fen = Some(fen);
            }
        }
    }

    pub(crate) fn analyse_active(&mut self) {
        if let Some(tab) = self.active_analysis() {
            if tab.engine_on {
                self.ensure_engine(tab.game.current_fen(), tab.depth);
            }
        }
    }

    /// Open a play tab seeded with the position currently under analysis.
    pub(crate) fn play_from_current(&mut self) {
        let (fen, side) = self
            .active_analysis()
            .map(|tab| (Some(tab.game.current_fen()), tab.human_side))
            .unwrap_or((None, Color::White));
        self.play = PlayTab::new();
        self.play.start_fen = fen;
        self.play.player = side;
        self.play.flipped = side == Color::Black;
        if let Some(index) = self.tabs.iter().position(|tab| tab.kind == TabKind::Play) {
            self.active_tab = index;
        } else {
            self.tabs.push(Tab {
                kind: TabKind::Play,
                title: "Play".into(),
            });
            self.active_tab = self.tabs.len() - 1;
        }
        self.page = Page::Home;
        self.engine_fen = None;
    }

    /// Turn the live play tab into an analysis tab without losing its moves.
    pub(crate) fn analyse_play(&mut self) {
        if self.active_kind() != Some(TabKind::Play) {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let game = self.play.game.clone();
        let human_side = self.play.player;
        self.analyses.push(AnalysisTab {
            id,
            game,
            title: "Game Analysis".into(),
            flipped: self.play.flipped,
            selected: None,
            panel: Panel::Analysis,
            engine_on: self.engine.is_some(),
            settings_open: false,
            depth: self.hint_depth,
            human_side,
            notation_hidden: false,
            comment: String::new(),
            comments: Vec::new(),
            origin: None,
        });
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.kind = TabKind::Analysis(id);
            tab.title = "Game Analysis".into();
        }
        self.engine_fen = None;
    }

    /// Open the FEN editor for the active analysis tab.
    pub(crate) fn edit_position(&mut self) {
        let Some(fen) = self.active_analysis().map(|tab| tab.game.current_fen()) else {
            return;
        };
        let mut modal = Modal::with_fields(
            ModalKind::EditPosition,
            "Edit position",
            &["8/8/8/8/8/8/8/8 w - - 0 1"],
        );
        modal.fields[0] = fen;
        self.open_modal(modal);
    }

    /// Put the position on the board into a fresh analysis tab.
    pub(crate) fn analyse_puzzle(&mut self) {
        let game = self.puzzle.game.clone();
        self.open_analysis(game, "Puzzle Analysis".to_string());
    }

    /// Highlight the next solution move without playing it.
    pub(crate) fn puzzle_hint(&mut self) {
        if self.puzzle.status != PuzzleStatus::Incomplete {
            return;
        }
        let position = self.puzzle.game.current().clone();
        let Some(uci) = self.puzzle.solution.get(self.puzzle.step) else {
            return;
        };
        let Ok(parsed) = uci.parse::<shakmaty::uci::UciMove>() else {
            return;
        };
        let Ok(mv) = parsed.to_move(&position) else {
            return;
        };
        if let Some(pair) = crate::chess::move_squares(&mv) {
            self.puzzle.hint = Some(pair);
        }
    }

    pub(crate) fn clear_puzzle_session(&mut self) {
        if let Some(first) = self.puzzles.first().cloned() {
            self.puzzle.index = 0;
            self.puzzle.load(first);
        }
        self.push_toast("Puzzle session cleared".to_string());
    }

    /// Ask the engine about whichever position is currently on screen.
    pub(crate) fn sync_current_engine(&mut self) {
        if self.engine.is_none() || self.page != Page::Home {
            return;
        }
        match self.active_kind() {
            Some(TabKind::Analysis(id)) => {
                let Some(tab) = self.analyses.iter().find(|tab| tab.id == id) else {
                    return;
                };
                if tab.engine_on {
                    let fen = tab.game.current_fen();
                    let depth = tab.depth;
                    self.ensure_engine(fen, depth);
                }
            }
            Some(TabKind::Play) => {
                if !self.play.started || self.play.result.is_some() || self.play.human_opponent {
                    return;
                }
                if self.play.game.current().turn() == self.play.player {
                    return;
                }
                self.play.thinking = true;
                let fen = self.play.game.current_fen();
                let depth = self.play.depth();
                self.ensure_engine(fen, depth);
            }
            _ => {}
        }
    }

    /// Poll the engine and apply its reply when playing against it.
    pub(crate) fn tick(&mut self, window: &mut Window) {
        self.sync_current_engine();
        if let Some(engine) = &mut self.engine {
            engine.poll();
        } else {
            return;
        }
        if self.page != Page::Home {
            return;
        }
        if self.active_kind() == Some(TabKind::Play) && self.play.started {
            let fen = self.play.game.current_fen();
            if self.play.thinking && self.engine_fen.as_deref() == Some(fen.as_str()) {
                let best = self.engine.as_ref().and_then(|engine| engine.best.clone());
                if let Some(best) = best {
                    let _ = self.play.game.push_uci(&best);
                    self.play.thinking = false;
                    self.play.selected = None;
                    self.engine_fen = None;
                    if let Some(engine) = &mut self.engine {
                        engine.best = None;
                    }
                    self.check_play_result();
                }
            }
        }
        let pending = self
            .engine
            .as_ref()
            .map(|engine| engine.best.is_none())
            .unwrap_or(false);
        if pending && self.engine_fen.is_some() {
            window.request_animation_frame();
        }
    }

    pub(crate) fn check_play_result(&mut self) {
        let position = self.play.game.current();
        if position.is_checkmate() {
            let winner = if position.turn() == Color::White {
                "Black"
            } else {
                "White"
            };
            self.play.result = Some(format!("{winner} wins by checkmate"));
        } else if position.is_stalemate() {
            self.play.result = Some("Draw by stalemate".to_string());
        }
    }

    // ---- feedback -------------------------------------------------------

    pub(crate) fn push_toast(&mut self, text: String) {
        self.toast = Some((text, Instant::now()));
    }

    // ---- settings -------------------------------------------------------

    pub(crate) fn persist_settings(&mut self) {
        self.settings.engine_path = self.settings.engine_path.trim().to_string();
        let text = format!(
            "show_coordinates={}\nhighlight_last_move={}\nshow_destinations={}\nauto_save={}\npiece_animation={}\nengine_path={}\n",
            self.settings.show_coordinates,
            self.settings.highlight_last_move,
            self.settings.show_destinations,
            self.settings.auto_save,
            self.settings.piece_animation.key(),
            self.settings.engine_path,
        );
        let _ = fs::write(self.config_dir.join("settings.conf"), text);
    }

    pub(crate) fn toggle_coordinates(&mut self) {
        self.settings.show_coordinates = !self.settings.show_coordinates;
        self.persist_settings();
    }

    pub(crate) fn toggle_last_move(&mut self) {
        self.settings.highlight_last_move = !self.settings.highlight_last_move;
        self.persist_settings();
    }

    pub(crate) fn toggle_destinations(&mut self) {
        self.settings.show_destinations = !self.settings.show_destinations;
        self.persist_settings();
    }

    // ---- modal and menu -------------------------------------------------

    pub(crate) fn open_modal(&mut self, modal: Modal) {
        self.modal = Some(modal);
        self.menu = None;
    }

    pub(crate) fn close_modal(&mut self) {
        self.modal = None;
    }

    pub(crate) fn submit_modal(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(modal) = self.modal.clone() else {
            return;
        };
        let field = |index: usize| -> String {
            modal
                .fields
                .get(index)
                .cloned()
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        match modal.kind {
            ModalKind::About => self.close_modal(),
            ModalKind::ClearSavedData => {
                let _ = fs::remove_file(self.config_dir.join("settings.conf"));
                let _ = fs::remove_file(self.data_dir.join("recent.txt"));
                self.settings = Settings::default();
                self.recent.clear();
                self.reload_session();
                self.push_toast("Saved data cleared".to_string());
            }
            ModalKind::ConfirmQuit => cx.quit(),
            ModalKind::ImportPgn => {
                let path = field(0);
                let pasted = field(1);
                if !pasted.is_empty() {
                    match GameState::from_pgn(&pasted) {
                        Ok(game) => {
                            self.close_modal();
                            self.open_analysis(game, "Imported Game".to_string());
                            self.push_toast("Game imported from clipboard".to_string());
                        }
                        Err(err) => {
                            if let Some(modal) = &mut self.modal {
                                modal.error = Some(format!("Invalid PGN: {err}"));
                            }
                        }
                    }
                    return;
                }
                if path.is_empty() {
                    if let Some(modal) = &mut self.modal {
                        modal.error = Some("Enter a file path or paste a PGN".to_string());
                    }
                    return;
                }
                match self.open_pgn_path(Path::new(&path)) {
                    Ok(()) => {
                        self.close_modal();
                        self.push_toast(format!("Opened {path}"));
                    }
                    Err(err) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some(err);
                        }
                    }
                }
            }
            ModalKind::OpenFile => {
                let path = field(0);
                match self.open_pgn_path(Path::new(&path)) {
                    Ok(()) => self.close_modal(),
                    Err(err) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some(err);
                        }
                    }
                }
            }
            ModalKind::EnginePath => {
                let path = field(0);
                if path.is_empty() {
                    if let Some(modal) = &mut self.modal {
                        modal.error = Some("Enter the path to a UCI engine".to_string());
                    }
                    return;
                }
                self.settings.engine_path = path.clone();
                self.persist_settings();
                self.close_modal();
                self.restart_engine();
                if self.engine.is_some() {
                    self.push_toast(format!("Engine started: {path}"));
                }
            }
            ModalKind::LoadFen => {
                let fen = field(0);
                match GameState::from_fen(&fen) {
                    Ok(game) => {
                        self.close_modal();
                        self.open_analysis(game, "Position".to_string());
                    }
                    Err(err) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some(format!("{err}"));
                        }
                    }
                }
            }
            ModalKind::EditPosition => {
                let fen = field(0);
                match GameState::from_fen(&fen) {
                    Ok(game) => {
                        if let Some(tab) = self.active_analysis_mut() {
                            tab.game = game;
                            tab.selected = None;
                            tab.comments.clear();
                            tab.comment.clear();
                        }
                        self.engine_fen = None;
                        self.close_modal();
                        self.push_toast("Position updated".to_string());
                    }
                    Err(err) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some(format!("{err}"));
                        }
                    }
                }
            }
            ModalKind::NewPuzzle => {
                let fen = field(0);
                let solution: Vec<String> = field(1)
                    .split([' ', ','])
                    .filter(|part| !part.is_empty())
                    .map(str::to_string)
                    .collect();
                match GameState::from_fen(&fen) {
                    Ok(_game) if !solution.is_empty() => {
                        self.close_modal();
                        let puzzle = Puzzle {
                            id: 0,
                            fen,
                            moves: solution,
                            rating: 1500,
                            themes: vec!["custom"],
                        };
                        self.start_puzzle(puzzle);
                        self.push_toast("Custom puzzle loaded".to_string());
                    }
                    Ok(_) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some("Enter at least one solution move".to_string());
                        }
                    }
                    Err(err) => {
                        if let Some(modal) = &mut self.modal {
                            modal.error = Some(format!("{err}"));
                        }
                    }
                }
            }
            ModalKind::Annotate => {
                let text = field(0);
                let index = self
                    .active_analysis()
                    .map(|tab| tab.game.index)
                    .unwrap_or(0);
                if let Some(tab) = self.active_analysis_mut() {
                    tab.comments.retain(|(ply, _)| *ply != index);
                    if !text.is_empty() {
                        tab.comments.push((index, text.clone()));
                    }
                    tab.comment = text;
                }
                self.close_modal();
            }
            ModalKind::NewDatabase => {
                let path = field(0);
                let path = PathBuf::from(path);
                if path.is_file() {
                    self.databases.push(DatabaseEntry {
                        name: path
                            .file_stem()
                            .map(|stem| stem.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Database".to_string()),
                        path,
                        games: Vec::new(),
                        error: None,
                    });
                    self.close_modal();
                    self.push_toast("Database added".to_string());
                } else if let Some(modal) = &mut self.modal {
                    modal.error = Some("Enter a path to an existing PGN file".to_string());
                }
            }
        }
    }

    pub(crate) fn run_menu(
        &mut self,
        action: MenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        match action {
            MenuAction::NewTab => self.new_home_tab(),
            MenuAction::OpenFile => self.open_modal(Modal::with_fields(
                ModalKind::OpenFile,
                "Open file",
                &["/path/to/game.pgn"],
            )),
            MenuAction::ImportPgn => self.open_modal(Modal::with_fields(
                ModalKind::ImportPgn,
                "Import PGN",
                &["/path/to/game.pgn", "or paste PGN text with Ctrl+V"],
            )),
            MenuAction::LoadFen => self.open_modal(Modal::with_fields(
                ModalKind::LoadFen,
                "Load FEN",
                &["8/8/8/8/8/8/8/8 w - - 0 1"],
            )),
            MenuAction::SavePgn => match self.save_active(true) {
                Ok(path) => self.push_toast(format!("Saved {}", path.display())),
                Err(err) => self.push_toast(err),
            },
            MenuAction::Quit => cx.quit(),
            MenuAction::ToggleCoordinates => {
                self.toggle_coordinates();
                window.request_animation_frame();
            }
            MenuAction::ToggleLastMove => {
                self.toggle_last_move();
                window.request_animation_frame();
            }
            MenuAction::ToggleDestinations => {
                self.toggle_destinations();
                window.request_animation_frame();
            }
            MenuAction::FlipBoard => self.flip_active(),
            MenuAction::Settings => self.set_page(Page::Settings),
            MenuAction::ToggleSidebar => self.show_sidebar = !self.show_sidebar,
            MenuAction::ToggleTabBar => self.show_tabbar = !self.show_tabbar,
            MenuAction::FloatingBoard => {
                if let Some(tab) = self.active_analysis() {
                    let position = tab.game.current().clone();
                    let orientation = tab.flipped;
                    let last = tab.game.last_move();
                    let (score, depth) = self
                        .engine
                        .as_ref()
                        .map(|engine| {
                            (
                                Some(crate::analysis::score_label(
                                    engine.info.cp.unwrap_or(0),
                                    engine.info.mate,
                                )),
                                Some(engine.info.depth),
                            )
                        })
                        .unwrap_or((None, None));
                    let bounds = Bounds::centered(
                        None,
                        size(
                            px(theme::SIZE_FLOAT_WINDOW_WIDTH),
                            px(theme::SIZE_FLOAT_WINDOW_HEIGHT),
                        ),
                        cx,
                    );
                    let _ = cx.open_window(
                        WindowOptions {
                            window_bounds: Some(WindowBounds::Windowed(bounds)),
                            titlebar: Some(TitlebarOptions {
                                title: Some("ChessLab Float".into()),
                                appears_transparent: false,
                                traffic_light_position: None,
                            }),
                            window_background: WindowBackgroundAppearance::Opaque,
                            window_decorations: Some(WindowDecorations::Client),
                            app_id: Some("org.chesslab.app".into()),
                            is_resizable: true,
                            ..Default::default()
                        },
                        move |_, cx| {
                            cx.new(|_| {
                                FloatingBoard::new(
                                    position.clone(),
                                    orientation,
                                    last,
                                    score,
                                    depth,
                                )
                            })
                        },
                    );
                }
            }
            MenuAction::Reload => self.reload_session(),
            MenuAction::Fullscreen => window.toggle_fullscreen(),
            MenuAction::UpstreamProject => {
                let _ = std::process::Command::new("xdg-open")
                    .arg("https://github.com/franciscoBSalgueiro/en-croissant")
                    .spawn();
            }
            MenuAction::ClearSavedData => {
                self.open_modal(Modal::new(ModalKind::ClearSavedData, "Clear saved data"))
            }
            MenuAction::OpenLogs => self.open_logs(),
            MenuAction::About => self.open_modal(Modal::new(ModalKind::About, "About ChessLab")),
        }
    }

    fn reload_session(&mut self) {
        self.tabs = vec![Tab {
            kind: TabKind::Home,
            title: "New Tab".into(),
        }];
        self.active_tab = 0;
        self.analyses.clear();
        self.play = PlayTab::new();
        if let Some(first) = self.puzzles.first().cloned() {
            self.puzzle.load(first);
        }
        self.page = Page::Home;
        self.modal = None;
        self.menu = None;
        self.db_open = None;
        self.engine_fen = None;
    }

    fn open_logs(&mut self) {
        let path = self.data_dir.join("logs");
        let _ = fs::create_dir_all(&path);
        let file = path.join("chesslab.log");
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file);
        let _ = std::process::Command::new("xdg-open").arg(&file).spawn();
        self.push_toast(format!("Opened logs in {}", file.display()));
    }

    pub(crate) fn flip_active(&mut self) {
        if self.page != Page::Home {
            return;
        }
        match self.active_kind() {
            Some(TabKind::Analysis(_)) => {
                if let Some(tab) = self.active_analysis_mut() {
                    tab.flipped = !tab.flipped;
                }
            }
            Some(TabKind::Play) => self.play.flipped = !self.play.flipped,
            Some(TabKind::Puzzles) => {
                let flipped = self.puzzle.flipped();
                self.puzzle.set_flipped(!flipped);
            }
            _ => {}
        }
    }

    // ---- puzzles --------------------------------------------------------

    pub(crate) fn start_puzzle(&mut self, puzzle: Puzzle) {
        if puzzle.id == 0 {
            self.puzzles.insert(0, puzzle.clone());
        }
        self.puzzle.index = self
            .puzzles
            .iter()
            .position(|item| item.id == puzzle.id)
            .unwrap_or(0);
        self.puzzle.load(puzzle);
        self.open_puzzles();
    }

    pub(crate) fn next_puzzle(&mut self) {
        if self.puzzles.is_empty() {
            return;
        }
        self.puzzle.index = (self.puzzle.index + 1) % self.puzzles.len();
        let puzzle = self.puzzles[self.puzzle.index].clone();
        self.puzzle.load(puzzle);
    }

    // ---- keyboard -------------------------------------------------------

    pub(crate) fn on_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
        let shift = event.keystroke.modifiers.shift;

        if self.modal.is_some() {
            if key == "escape" {
                self.close_modal();
                cx.stop_propagation();
                return;
            }
            if key == "tab" {
                if let Some(modal) = &mut self.modal {
                    if !modal.fields.is_empty() {
                        modal.focus = (modal.focus + 1) % modal.fields.len();
                    }
                }
                cx.stop_propagation();
                return;
            }
            if ctrl && key == "v" {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    if let Some(modal) = &mut self.modal {
                        let focus = modal.focus;
                        if let Some(field) = modal.fields.get_mut(focus) {
                            field.push_str(&text);
                        }
                    }
                }
                cx.stop_propagation();
                return;
            }
            if key == "enter" {
                self.submit_modal(window, cx);
                cx.stop_propagation();
                return;
            }
            if key == "backspace" {
                if let Some(modal) = &mut self.modal {
                    let focus = modal.focus;
                    if let Some(field) = modal.fields.get_mut(focus) {
                        field.pop();
                    }
                }
                cx.stop_propagation();
                return;
            }
            if !ctrl && !event.keystroke.modifiers.alt {
                let typed = event.keystroke.key_char.as_deref().unwrap_or(key);
                if key == "space" {
                    if let Some(modal) = &mut self.modal {
                        let focus = modal.focus;
                        if let Some(field) = modal.fields.get_mut(focus) {
                            field.push(' ');
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                if typed.chars().count() == 1 && !matches!(key, "escape" | "enter" | "tab") {
                    if let Some(modal) = &mut self.modal {
                        let focus = modal.focus;
                        if let Some(field) = modal.fields.get_mut(focus) {
                            field.push_str(typed);
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
            }
            return;
        }

        if self.menu.is_some() && key == "escape" {
            self.menu = None;
            return;
        }

        if ctrl {
            match (key, shift) {
                ("t", false) => {
                    self.new_home_tab();
                    cx.stop_propagation();
                }
                ("t", true) => {
                    self.show_tabbar = !self.show_tabbar;
                    cx.stop_propagation();
                }
                ("b", true) => {
                    self.show_sidebar = !self.show_sidebar;
                    cx.stop_propagation();
                }
                ("w", false) => {
                    self.close_tab(self.active_tab);
                    cx.stop_propagation();
                }
                ("r", false) => {
                    self.reload_session();
                    cx.stop_propagation();
                }
                ("k", false) => {
                    if let Some(pgn) = self.active_analysis().map(|tab| tab.game.to_pgn()) {
                        cx.write_to_clipboard(ClipboardItem::new_string(pgn));
                        self.push_toast("PGN copied".to_string());
                    }
                    cx.stop_propagation();
                }
                ("tab", _) => {
                    if !self.tabs.is_empty() {
                        let len = self.tabs.len();
                        self.active_tab = if shift {
                            (self.active_tab + len - 1) % len
                        } else {
                            (self.active_tab + 1) % len
                        };
                        self.page = Page::Home;
                    }
                    cx.stop_propagation();
                }
                ("o", false) => {
                    self.open_modal(Modal::with_fields(
                        ModalKind::OpenFile,
                        "Open file",
                        &["/path/to/game.pgn"],
                    ));
                    cx.stop_propagation();
                }
                ("o", true) => {
                    self.open_modal(Modal::with_fields(
                        ModalKind::ImportPgn,
                        "Import PGN",
                        &["/path/to/game.pgn", "or paste PGN text with Ctrl+V"],
                    ));
                    cx.stop_propagation();
                }
                ("f", true) => {
                    self.open_modal(Modal::with_fields(
                        ModalKind::LoadFen,
                        "Load FEN",
                        &["8/8/8/8/8/8/8/8 w - - 0 1"],
                    ));
                    cx.stop_propagation();
                }
                ("s", _) => match self.save_active(false) {
                    Ok(path) => self.push_toast(format!("Saved {}", path.display())),
                    Err(err) => self.push_toast(err),
                },
                ("q", _) => cx.quit(),
                _ => {}
            }
            return;
        }

        match key {
            "f11" => window.toggle_fullscreen(),
            "f" => self.flip_active(),
            "left" | "arrowleft" => self.step_back(),
            "right" | "arrowright" => self.step_forward(),
            "home" => self.step_start(),
            "end" => self.step_end(),
            "escape" => {
                self.menu = None;
                self.modal = None;
            }
            _ => {}
        }
    }

    pub(crate) fn step_back(&mut self) {
        if self.active_kind() == Some(TabKind::Play) {
            return;
        }
        if self.active_kind() == Some(TabKind::Puzzles) {
            return;
        }
        if let Some(tab) = self.active_analysis_mut() {
            tab.game.back();
            tab.selected = None;
        }
        self.engine_fen = None;
    }

    pub(crate) fn step_forward(&mut self) {
        if self.active_kind() == Some(TabKind::Play) || self.active_kind() == Some(TabKind::Puzzles)
        {
            return;
        }
        if let Some(tab) = self.active_analysis_mut() {
            tab.game.forward();
            tab.selected = None;
        }
        self.engine_fen = None;
    }

    pub(crate) fn step_start(&mut self) {
        if let Some(tab) = self.active_analysis_mut() {
            tab.game.to_start();
            tab.selected = None;
        }
        self.engine_fen = None;
    }

    pub(crate) fn step_end(&mut self) {
        if let Some(tab) = self.active_analysis_mut() {
            tab.game.to_end();
            tab.selected = None;
        }
        self.engine_fen = None;
    }
}

impl PuzzleTab {
    pub fn new(first: Option<Puzzle>, all: &[Puzzle]) -> Self {
        let index = first
            .as_ref()
            .and_then(|puzzle| all.iter().position(|item| item.id == puzzle.id))
            .unwrap_or(0);
        let mut tab = Self {
            game: GameState::new(),
            index,
            solution: Vec::new(),
            step: 0,
            selected: None,
            status: PuzzleStatus::Incomplete,
            revealed: false,
            hint: None,
            flipped_override: None,
        };
        if let Some(puzzle) = first {
            tab.load(puzzle);
        }
        tab
    }

    pub fn load(&mut self, puzzle: Puzzle) {
        if let Ok(game) = GameState::from_fen(&puzzle.fen) {
            self.game = game;
        }
        self.solution = puzzle.moves;
        self.step = 0;
        self.selected = None;
        self.status = PuzzleStatus::Incomplete;
        self.revealed = false;
        self.hint = None;
        self.flipped_override = Some(self.game.current().turn() == Color::Black);
    }

    pub fn flipped(&self) -> bool {
        self.flipped_override
            .unwrap_or(self.game.current().turn() == Color::Black)
    }

    pub fn set_flipped(&mut self, flipped: bool) {
        self.flipped_override = Some(flipped);
    }

    pub fn reveal(&mut self) {
        self.hint = None;
        while self.step < self.solution.len() {
            if let Some(uci) = self.solution.get(self.step).cloned() {
                let _ = self.game.push_uci(&uci);
            }
            self.step += 1;
        }
        self.revealed = true;
    }

    pub fn retry(&mut self, puzzle: Option<&Puzzle>) {
        if let Some(puzzle) = puzzle {
            self.load(puzzle.clone());
        }
    }
}

fn load_settings(path: &Path) -> Settings {
    let mut settings = Settings::default();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let flag = value.trim() == "true";
            match key.trim() {
                "show_coordinates" => settings.show_coordinates = flag,
                "highlight_last_move" => settings.highlight_last_move = flag,
                "show_destinations" => settings.show_destinations = flag,
                "auto_save" => settings.auto_save = flag,
                "piece_animation" => {
                    settings.piece_animation = PieceAnimation::from_key(value.trim())
                }
                "engine_path" => settings.engine_path = value.trim().to_string(),
                _ => {}
            }
        }
    }
    settings
}

fn scan_pgns(dir: &Path, depth: usize) -> Vec<FileEntry> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && depth > 0 {
            out.extend(scan_pgns(&path, depth - 1));
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("pgn") {
            let name = path
                .strip_prefix(dir)
                .unwrap_or(&path)
                .to_string_lossy()
                .into_owned();
            let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
            out.push(FileEntry { path, name, size });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn scan_databases(dir: &Path) -> Vec<DatabaseEntry> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|ext| ext.to_str());
        if ext == Some("pgn") || ext == Some("duckdb") || ext == Some("db3") {
            let name = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Database".to_string());
            let error = (ext == Some("duckdb"))
                .then(|| "DuckDB databases are not readable by the native rewrite".to_string());
            out.push(DatabaseEntry {
                name,
                path,
                games: Vec::new(),
                error,
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn split_games(text: &str) -> Vec<String> {
    let mut games = Vec::new();
    let mut current = String::new();
    let mut seen_moves = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if seen_moves && !current.trim().is_empty() {
                games.push(std::mem::take(&mut current));
                seen_moves = false;
            }
            current.push_str(line);
            current.push('\n');
        } else if !trimmed.is_empty() {
            seen_moves = true;
            current.push_str(line);
            current.push('\n');
        } else if !current.trim().is_empty() {
            current.push('\n');
        }
    }
    if !current.trim().is_empty() {
        games.push(current);
    }
    games
}

fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == ' ' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim().to_string();
    if cleaned.is_empty() {
        "game".to_string()
    } else {
        cleaned
    }
}

pub fn bundled_puzzles() -> Vec<Puzzle> {
    vec![
        Puzzle {
            id: 1,
            fen: "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1".to_string(),
            moves: vec!["d1d8".to_string()],
            rating: 1200,
            themes: vec!["mate", "back-rank"],
        },
        Puzzle {
            id: 2,
            fen: "7k/8/5K2/8/8/8/8/6R1 w - - 0 1".to_string(),
            moves: vec!["g1g8".to_string()],
            rating: 1000,
            themes: vec!["mate", "rook"],
        },
        Puzzle {
            id: 3,
            fen: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 4 4".to_string(),
            moves: vec!["f3f7".to_string()],
            rating: 900,
            themes: vec!["mate", "scholars-mate"],
        },
        Puzzle {
            id: 4,
            fen: "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2".to_string(),
            moves: vec!["d8h4".to_string()],
            rating: 800,
            themes: vec!["mate", "fools-mate"],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::std::prelude::v1::test]
    fn bundled_puzzles_are_legal_and_solved() {
        for puzzle in bundled_puzzles() {
            let mut game = GameState::from_fen(&puzzle.fen).unwrap();
            for uci in &puzzle.moves {
                game.push_uci(uci).unwrap();
            }
        }
    }

    #[::std::prelude::v1::test]
    fn database_split_keeps_games() {
        let text = "[Event \"A\"]\n\n1. e4 e5\n\n[Event \"B\"]\n\n1. d4 d5\n";
        assert_eq!(split_games(text).len(), 2);
    }
}
