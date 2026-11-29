//! Game tree, PGN import/export and UCI helpers built on shakmaty.

use anyhow::{Result, anyhow};
use shakmaty::{
    CastlingMode, Chess, Color, EnPassantMode, File, Move, Position, Rank, Square, fen::Fen,
    san::San, uci::UciMove,
};

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Debug)]
pub struct Headers {
    entries: Vec<(String, String)>,
}

impl Default for Headers {
    fn default() -> Self {
        let mut headers = Self {
            entries: Vec::new(),
        };
        for (key, value) in [
            ("Event", "?"),
            ("Site", "?"),
            ("Date", "????.??.??"),
            ("Round", "?"),
            ("White", "?"),
            ("Black", "?"),
            ("Result", "*"),
        ] {
            headers.set(key, value);
        }
        headers
    }
}

impl Headers {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        if let Some((_, v)) = self
            .entries
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
        {
            *v = value.to_string();
        } else {
            self.entries.push((key.to_string(), value.to_string()));
        }
    }

    pub fn entries(&self) -> &[(String, String)] {
        &self.entries
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MoveAnimation {
    pub from: Square,
    pub to: Square,
    /// The rook square movement produced by castling, if any.
    pub rook: Option<(Square, Square)>,
    pub seq: u64,
}

#[derive(Clone, Debug)]
pub struct GameState {
    /// positions[0] is the root, positions[n] is after n plies.
    pub positions: Vec<Chess>,
    pub sans: Vec<String>,
    /// moves[n - 1] produced positions[n].
    pub squares: Vec<(Square, Square)>,
    pub index: usize,
    pub headers: Headers,
    pub dirty: bool,
    /// The last piece movement to animate on the board, if any.
    pub anim: Option<MoveAnimation>,
    pub anim_seq: u64,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        let position = Chess::new();
        Self {
            positions: vec![position],
            sans: Vec::new(),
            squares: Vec::new(),
            index: 0,
            headers: Headers::default(),
            dirty: false,
            anim: None,
            anim_seq: 0,
        }
    }

    pub fn from_fen(fen: &str) -> Result<Self> {
        let position = parse_fen(fen)?;
        let mut game = Self {
            positions: vec![position],
            sans: Vec::new(),
            squares: Vec::new(),
            index: 0,
            headers: Headers::default(),
            dirty: false,
            anim: None,
            anim_seq: 0,
        };
        if fen.trim() != START_FEN {
            game.headers.set("FEN", fen.trim());
            game.headers.set("SetUp", "1");
        }
        Ok(game)
    }

    pub fn current(&self) -> &Chess {
        &self.positions[self.index]
    }

    pub fn current_fen(&self) -> String {
        fen_of(self.current())
    }

    pub fn root_fen(&self) -> String {
        fen_of(&self.positions[0])
    }

    pub fn last_move(&self) -> Option<(Square, Square)> {
        if self.index == 0 {
            None
        } else {
            self.squares.get(self.index - 1).copied()
        }
    }

    pub fn turn(&self) -> Color {
        self.current().turn()
    }

    pub fn push(&mut self, mv: Move) -> Result<String> {
        let san = San::from_move(self.current(), mv).to_string();
        let next = self
            .current()
            .clone()
            .play(mv)
            .map_err(|err| anyhow!("illegal move: {err}"))?;
        let (from, to) = move_squares(&mv).ok_or_else(|| anyhow!("unsupported move"))?;

        self.positions.truncate(self.index + 1);
        self.sans.truncate(self.index);
        self.squares.truncate(self.index);
        self.positions.push(next);
        self.sans.push(san.clone());
        self.squares.push((from, to));
        self.index += 1;
        self.dirty = true;
        self.anim = Some(MoveAnimation {
            from,
            to,
            rook: rook_move(&mv),
            seq: self.anim_seq,
        });
        self.anim_seq += 1;
        Ok(san)
    }

    pub fn push_uci(&mut self, uci: &str) -> Result<String> {
        let parsed: UciMove = uci.parse().map_err(|err| anyhow!("bad uci {uci}: {err}"))?;
        let mv = parsed
            .to_move(self.current())
            .map_err(|err| anyhow!("illegal uci {uci}: {err}"))?;
        self.push(mv)
    }

    pub fn back(&mut self) {
        if self.index == 0 {
            return;
        }
        if let Some((from, to)) = self.squares.get(self.index - 1) {
            self.anim = Some(MoveAnimation {
                from: *to,
                to: *from,
                rook: castle_rook(*to, *from),
                seq: self.anim_seq,
            });
            self.anim_seq += 1;
        }
        self.index -= 1;
    }

    pub fn forward(&mut self) {
        if self.index + 1 < self.positions.len() {
            if let Some((from, to)) = self.squares.get(self.index) {
                self.anim = Some(MoveAnimation {
                    from: *from,
                    to: *to,
                    rook: castle_rook(*from, *to),
                    seq: self.anim_seq,
                });
                self.anim_seq += 1;
            }
            self.index += 1;
        }
    }

    pub fn to_start(&mut self) {
        self.index = 0;
        self.anim = None;
        self.anim_seq += 1;
    }

    pub fn to_end(&mut self) {
        self.index = self.positions.len() - 1;
        self.anim = None;
        self.anim_seq += 1;
    }

    /// Load a PGN, keeping every tag and every mainline move.
    pub fn from_pgn(pgn: &str) -> Result<Self> {
        let mut headers = Headers::default();
        let mut movetext = String::new();
        let mut in_moves = false;

        for line in pgn.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if !in_moves && trimmed.starts_with('[') && trimmed.ends_with(']') {
                let inner = &trimmed[1..trimmed.len() - 1];
                if let Some((key, value)) = inner.split_once(' ') {
                    headers.set(key.trim(), value.trim().trim_matches('"'));
                }
                continue;
            }
            in_moves = true;
            movetext.push_str(trimmed);
            movetext.push(' ');
        }

        let start = headers
            .get("FEN")
            .map(parse_fen)
            .transpose()?
            .unwrap_or_else(Chess::new);

        let mut game = Self {
            positions: vec![start],
            sans: Vec::new(),
            squares: Vec::new(),
            index: 0,
            headers,
            dirty: false,
            anim: None,
            anim_seq: 0,
        };

        for token in san_tokens(&movetext) {
            let san = match San::from_ascii(token.as_bytes()) {
                Ok(san) => san,
                Err(_) => continue,
            };
            let mv = match san.to_move(game.current()) {
                Ok(mv) => mv,
                Err(_) => continue,
            };
            let _ = game.push(mv);
        }
        game.index = game.positions.len() - 1;
        game.anim = None;
        game.dirty = false;
        Ok(game)
    }

    pub fn to_pgn(&self) -> String {
        let mut out = String::new();
        let result = self.headers.get("Result").unwrap_or("*").to_string();
        for (key, value) in self.headers.entries() {
            out.push_str(&format!("[{key} \"{value}\"]\n"));
        }
        if self.root_fen() != START_FEN && self.headers.get("FEN").is_none() {
            out.push_str(&format!("[FEN \"{}\"]\n[SetUp \"1\"]\n", self.root_fen()));
        }
        out.push('\n');

        let start_black = self.positions[0].turn() == Color::Black;
        let mut line = String::new();
        for (i, san) in self.sans.iter().enumerate() {
            let ply = i + if start_black { 1 } else { 0 };
            if ply % 2 == 0 {
                line.push_str(&format!("{}. ", ply / 2 + 1));
            } else if i == 0 {
                line.push_str(&format!("{}... ", ply / 2 + 1));
            }
            line.push_str(san);
            line.push(' ');
            if line.len() > 76 {
                out.push_str(line.trim_end());
                out.push('\n');
                line.clear();
            }
        }
        line.push_str(&result);
        out.push_str(line.trim_end());
        out.push('\n');
        out
    }

    pub fn has_moves(&self) -> bool {
        !self.sans.is_empty()
    }

    pub fn move_number(&self) -> usize {
        self.index / 2 + 1
    }
}

pub fn parse_fen(fen: &str) -> Result<Chess> {
    Fen::from_ascii(fen.trim().as_bytes())
        .map_err(|err| anyhow!("invalid FEN: {err}"))?
        .into_position::<Chess>(CastlingMode::Standard)
        .map_err(|err| anyhow!("illegal FEN position: {err}"))
}

pub fn fen_of(position: &Chess) -> String {
    Fen::from_position(position, EnPassantMode::Legal).to_string()
}

fn castle_rook(from: Square, to: Square) -> Option<(Square, Square)> {
    if from.file().to_u32().abs_diff(to.file().to_u32()) < 2 {
        return None;
    }
    let rank = to.rank();
    if to.file() == File::G {
        Some((
            Square::from_coords(File::H, rank),
            Square::from_coords(File::F, rank),
        ))
    } else if to.file() == File::C {
        Some((
            Square::from_coords(File::A, rank),
            Square::from_coords(File::D, rank),
        ))
    } else if from.file() == File::G {
        Some((
            Square::from_coords(File::F, rank),
            Square::from_coords(File::H, rank),
        ))
    } else if from.file() == File::C {
        Some((
            Square::from_coords(File::D, rank),
            Square::from_coords(File::A, rank),
        ))
    } else {
        None
    }
}

fn rook_move(mv: &Move) -> Option<(Square, Square)> {
    let Move::Castle { king, rook } = *mv else {
        return None;
    };
    let to = if rook.file().to_u32() > king.file().to_u32() {
        Square::from_coords(File::F, king.rank())
    } else {
        Square::from_coords(File::D, king.rank())
    };
    Some((rook, to))
}

pub fn move_squares(mv: &Move) -> Option<(Square, Square)> {
    match *mv {
        Move::Normal { from, to, .. } => Some((from, to)),
        Move::EnPassant { from, to } => Some((from, to)),
        Move::Castle { king, rook } => {
            let to = if rook.file().to_u32() > king.file().to_u32() {
                Square::from_coords(File::G, king.rank())
            } else {
                Square::from_coords(File::C, king.rank())
            };
            Some((king, to))
        }
        Move::Put { to, .. } => Some((to, to)),
    }
}

pub fn legal_targets(position: &Chess, from: Square) -> Vec<Square> {
    position
        .legal_moves()
        .into_iter()
        .filter_map(|mv| move_squares(&mv))
        .filter(|(f, _)| *f == from)
        .map(|(_, t)| t)
        .collect()
}

/// Find the unique legal move between two squares, preferring queen promotion.
pub fn legal_move_between(position: &Chess, from: Square, to: Square) -> Option<Move> {
    let mut candidates: Vec<Move> = position
        .legal_moves()
        .into_iter()
        .filter(|mv| move_squares(mv) == Some((from, to)))
        .collect();
    candidates.sort_by_key(promotion_rank);
    candidates.pop()
}

fn promotion_rank(mv: &Move) -> u8 {
    match *mv {
        Move::Normal {
            promotion: Some(role),
            ..
        } => match role {
            shakmaty::Role::Queen => 4,
            shakmaty::Role::Rook => 3,
            shakmaty::Role::Bishop => 2,
            shakmaty::Role::Knight => 1,
            _ => 0,
        },
        _ => 0,
    }
}

/// Convert a UCI principal variation into SAN for display.
pub fn pv_san(fen: &str, pv: &[String]) -> String {
    let Ok(mut position) = parse_fen(fen) else {
        return pv.join(" ");
    };
    let mut out = Vec::new();
    for uci in pv.iter().take(10) {
        let Ok(parsed) = uci.parse::<UciMove>() else {
            break;
        };
        let Ok(mv) = parsed.to_move(&position) else {
            break;
        };
        out.push(San::from_move(&position, mv).to_string());
        match position.clone().play(mv) {
            Ok(next) => position = next,
            Err(_) => break,
        }
    }
    out.join(" ")
}

/// True when it is that colour's turn.
pub fn is_turn(position: &Chess, color: Color) -> bool {
    position.turn() == color
}

pub fn square_name(square: Square) -> String {
    square.to_string()
}

pub fn rank_from_top(square: Square, flipped: bool) -> u32 {
    let rank = square.rank().to_u32();
    if flipped { rank } else { 7 - rank }
}

pub fn file_from_left(square: Square, flipped: bool) -> u32 {
    let file = square.file().to_u32();
    if flipped { 7 - file } else { file }
}

pub fn display_square(rank: u32, file: u32, flipped: bool) -> Square {
    let (f, r) = if flipped {
        (7 - file, rank)
    } else {
        (file, 7 - rank)
    };
    Square::from_coords(File::new(f), Rank::new(r))
}

/// Split movetext into SAN tokens, ignoring comments, variations, NAGs and results.
fn san_tokens(movetext: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let mut chars = movetext.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                while let Some(c) = chars.next() {
                    if c == '}' {
                        break;
                    }
                }
            }
            ';' => {
                while let Some(&c) = chars.peek() {
                    if c == '\n' {
                        break;
                    }
                    chars.next();
                }
            }
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
        .into_iter()
        .filter_map(|token| {
            let mut token = token
                .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.')
                .to_string();
            if token.is_empty()
                || token == "*"
                || token == "1-0"
                || token == "0-1"
                || token == "1/2-1/2"
            {
                return None;
            }
            while token.ends_with('!') || token.ends_with('?') {
                token.pop();
            }
            let token = token.replace('0', "O");
            if token.is_empty() { None } else { Some(token) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pgn_mainline() {
        let pgn = "[Event \"Test\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 1/2-1/2\n";
        let game = GameState::from_pgn(pgn).unwrap();
        assert_eq!(game.sans, vec!["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"]);
        assert_eq!(game.headers.get("White"), Some("A"));
        assert_eq!(game.turn(), Color::White);
    }

    #[test]
    fn roundtrips_moves() {
        let mut game = GameState::new();
        game.push_uci("e2e4").unwrap();
        game.push_uci("e7e5").unwrap();
        assert_eq!(game.sans, vec!["e4", "e5"]);
        let pgn = game.to_pgn();
        let reparsed = GameState::from_pgn(&pgn).unwrap();
        assert_eq!(reparsed.sans, game.sans);
    }

    #[test]
    fn pv_is_san() {
        let line = pv_san(START_FEN, &["e2e4".into(), "e7e5".into()]);
        assert_eq!(line, "e4 e5");
    }
}
