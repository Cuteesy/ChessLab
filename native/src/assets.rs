use std::{borrow::Cow, path::Path};

use anyhow::Result;
use gpui::{AssetSource, SharedString};

/// Embeds the original ChessLab assets so the binary is self-contained.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            "icons/book.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/book.svg")).as_slice(),
            )),
            "icons/brush.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/brush.svg")).as_slice(),
            )),
            "icons/camera.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/camera.svg")).as_slice(),
            )),
            "icons/chess.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/chess.svg")).as_slice(),
            )),
            "icons/chessboard.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/chessboard.svg")).as_slice(),
            )),
            "icons/chevron-down.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/chevron-down.svg")).as_slice(),
            )),
            "icons/chevron-left.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/chevron-left.svg")).as_slice(),
            )),
            "icons/chevron-right.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/chevron-right.svg")).as_slice(),
            )),
            "icons/clock.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/clock.svg")).as_slice(),
            )),
            "icons/cpu.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/cpu.svg")).as_slice(),
            )),
            "icons/database.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/database.svg")).as_slice(),
            )),
            "icons/device-floppy.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/device-floppy.svg")).as_slice(),
            )),
            "icons/dots.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/dots.svg")).as_slice(),
            )),
            "icons/download.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/download.svg")).as_slice(),
            )),
            "icons/edit.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/edit.svg")).as_slice(),
            )),
            "icons/eraser.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/eraser.svg")).as_slice(),
            )),
            "icons/external-link.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/external-link.svg")).as_slice(),
            )),
            "icons/eye.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/eye.svg")).as_slice(),
            )),
            "icons/eye-off.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/eye-off.svg")).as_slice(),
            )),
            "icons/file-import.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/file-import.svg")).as_slice(),
            )),
            "icons/file-plus.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/file-plus.svg")).as_slice(),
            )),
            "icons/file-text.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/file-text.svg")).as_slice(),
            )),
            "icons/files.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/files.svg")).as_slice(),
            )),
            "icons/flag.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/flag.svg")).as_slice(),
            )),
            "icons/folder-plus.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/folder-plus.svg")).as_slice(),
            )),
            "icons/folder.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/folder.svg")).as_slice(),
            )),
            "icons/info-circle.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/info-circle.svg")).as_slice(),
            )),
            "icons/keyboard.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/keyboard.svg")).as_slice(),
            )),
            "icons/logo.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/logo.svg")).as_slice(),
            )),
            "icons/mouse.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/mouse.svg")).as_slice(),
            )),
            "icons/notes.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/notes.svg")).as_slice(),
            )),
            "icons/player-pause.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/player-pause.svg")).as_slice(),
            )),
            "icons/player-play.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/player-play.svg")).as_slice(),
            )),
            "icons/player-skip-back.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/player-skip-back.svg")).as_slice(),
            )),
            "icons/player-skip-forward.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/player-skip-forward.svg")).as_slice(),
            )),
            "icons/player-track-next.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/player-track-next.svg")).as_slice(),
            )),
            "icons/plus.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/plus.svg")).as_slice(),
            )),
            "icons/puzzle.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/puzzle.svg")).as_slice(),
            )),
            "icons/refresh.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/refresh.svg")).as_slice(),
            )),
            "icons/reload.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/reload.svg")).as_slice(),
            )),
            "icons/search.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/search.svg")).as_slice(),
            )),
            "icons/settings.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/settings.svg")).as_slice(),
            )),
            "icons/switch-vertical.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/switch-vertical.svg")).as_slice(),
            )),
            "icons/target-arrow.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/target-arrow.svg")).as_slice(),
            )),
            "icons/target.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/target.svg")).as_slice(),
            )),
            "icons/trash.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/trash.svg")).as_slice(),
            )),
            "icons/user.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/user.svg")).as_slice(),
            )),
            "icons/volume.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/volume.svg")).as_slice(),
            )),
            "icons/wand.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/wand.svg")).as_slice(),
            )),
            "icons/x.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/x.svg")).as_slice(),
            )),
            "icons/zoom-check.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "icons/zoom-check.svg")).as_slice(),
            )),
            "pieces/bishop_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/bishop_black.svg")).as_slice(),
            )),
            "pieces/bishop_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/bishop_white.svg")).as_slice(),
            )),
            "pieces/king_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/king_black.svg")).as_slice(),
            )),
            "pieces/king_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/king_white.svg")).as_slice(),
            )),
            "pieces/knight_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/knight_black.svg")).as_slice(),
            )),
            "pieces/knight_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/knight_white.svg")).as_slice(),
            )),
            "pieces/pawn_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/pawn_black.svg")).as_slice(),
            )),
            "pieces/pawn_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/pawn_white.svg")).as_slice(),
            )),
            "pieces/queen_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/queen_black.svg")).as_slice(),
            )),
            "pieces/queen_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/queen_white.svg")).as_slice(),
            )),
            "pieces/rook_black.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/rook_black.svg")).as_slice(),
            )),
            "pieces/rook_white.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "pieces/rook_white.svg")).as_slice(),
            )),
            "logo.png" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "logo.png")).as_slice(),
            )),
            "board-gray.svg" => Some(Cow::Borrowed(
                include_bytes!(concat!("../assets/", "board-gray.svg")).as_slice(),
            )),
            _ => None,
        })
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let _ = Path::new(path);
        Ok(Vec::new())
    }
}
