use std::{borrow::Cow, path::Path};

use anyhow::Result;
use gpui::{AssetSource, SharedString};

/// Embeds the original ChessLab assets so the binary is self-contained.
pub struct Assets;

macro_rules! asset {
    ($path:literal, $file:literal) => {
        $path => Some(Cow::Borrowed(include_bytes!(concat!("../assets/", $file)).as_slice())),
    };
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            asset!("icons/book.svg", "icons/book.svg"),
            asset!("icons/brush.svg", "icons/brush.svg"),
            asset!("icons/camera.svg", "icons/camera.svg"),
            asset!("icons/chess.svg", "icons/chess.svg"),
            asset!("icons/chessboard.svg", "icons/chessboard.svg"),
            asset!("icons/chevron-down.svg", "icons/chevron-down.svg"),
            asset!("icons/chevron-left.svg", "icons/chevron-left.svg"),
            asset!("icons/chevron-right.svg", "icons/chevron-right.svg"),
            asset!("icons/clock.svg", "icons/clock.svg"),
            asset!("icons/cpu.svg", "icons/cpu.svg"),
            asset!("icons/database.svg", "icons/database.svg"),
            asset!("icons/device-floppy.svg", "icons/device-floppy.svg"),
            asset!("icons/dots.svg", "icons/dots.svg"),
            asset!("icons/download.svg", "icons/download.svg"),
            asset!("icons/edit.svg", "icons/edit.svg"),
            asset!("icons/eraser.svg", "icons/eraser.svg"),
            asset!("icons/external-link.svg", "icons/external-link.svg"),
            asset!("icons/file-import.svg", "icons/file-import.svg"),
            asset!("icons/file-plus.svg", "icons/file-plus.svg"),
            asset!("icons/file-text.svg", "icons/file-text.svg"),
            asset!("icons/files.svg", "icons/files.svg"),
            asset!("icons/flag.svg", "icons/flag.svg"),
            asset!("icons/folder-plus.svg", "icons/folder-plus.svg"),
            asset!("icons/folder.svg", "icons/folder.svg"),
            asset!("icons/info-circle.svg", "icons/info-circle.svg"),
            asset!("icons/keyboard.svg", "icons/keyboard.svg"),
            asset!("icons/logo.svg", "icons/logo.svg"),
            asset!("icons/mouse.svg", "icons/mouse.svg"),
            asset!("icons/notes.svg", "icons/notes.svg"),
            asset!("icons/player-pause.svg", "icons/player-pause.svg"),
            asset!("icons/player-play.svg", "icons/player-play.svg"),
            asset!("icons/player-skip-back.svg", "icons/player-skip-back.svg"),
            asset!("icons/player-skip-forward.svg", "icons/player-skip-forward.svg"),
            asset!("icons/player-track-next.svg", "icons/player-track-next.svg"),
            asset!("icons/plus.svg", "icons/plus.svg"),
            asset!("icons/puzzle.svg", "icons/puzzle.svg"),
            asset!("icons/refresh.svg", "icons/refresh.svg"),
            asset!("icons/reload.svg", "icons/reload.svg"),
            asset!("icons/search.svg", "icons/search.svg"),
            asset!("icons/settings.svg", "icons/settings.svg"),
            asset!("icons/switch-vertical.svg", "icons/switch-vertical.svg"),
            asset!("icons/target-arrow.svg", "icons/target-arrow.svg"),
            asset!("icons/target.svg", "icons/target.svg"),
            asset!("icons/trash.svg", "icons/trash.svg"),
            asset!("icons/user.svg", "icons/user.svg"),
            asset!("icons/volume.svg", "icons/volume.svg"),
            asset!("icons/wand.svg", "icons/wand.svg"),
            asset!("icons/x.svg", "icons/x.svg"),
            asset!("icons/zoom-check.svg", "icons/zoom-check.svg"),
            asset!("pieces/bishop_black.svg", "pieces/bishop_black.svg"),
            asset!("pieces/bishop_white.svg", "pieces/bishop_white.svg"),
            asset!("pieces/king_black.svg", "pieces/king_black.svg"),
            asset!("pieces/king_white.svg", "pieces/king_white.svg"),
            asset!("pieces/knight_black.svg", "pieces/knight_black.svg"),
            asset!("pieces/knight_white.svg", "pieces/knight_white.svg"),
            asset!("pieces/pawn_black.svg", "pieces/pawn_black.svg"),
            asset!("pieces/pawn_white.svg", "pieces/pawn_white.svg"),
            asset!("pieces/queen_black.svg", "pieces/queen_black.svg"),
            asset!("pieces/queen_white.svg", "pieces/queen_white.svg"),
            asset!("pieces/rook_black.svg", "pieces/rook_black.svg"),
            asset!("pieces/rook_white.svg", "pieces/rook_white.svg"),
            asset!("board-gray.svg", "board-gray.svg"),
            _ => None,
        })
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let _ = Path::new(path);
        Ok(Vec::new())
    }
}
