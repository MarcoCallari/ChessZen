mod puzzle {
    use rschess::{Board, Color, Fen, Move};
    use serde_json::Value;
    use wasm_bindgen::prelude::*;

    fn parse_moves_string(moves_str: &str) -> Option<Vec<rschess::Move>> {
        let mut in_parenthesis = false;
        let mut in_move = false;
        let mut start_index = 0;
        let mut index = 0;
        let mut moves = Vec::<rschess::Move>::new();
        for c in moves_str.chars() {
            if c == ' ' {
                if in_move {
                    if let Ok(mv) = rschess::Move::from_uci(&moves_str[start_index..index]) {
                        moves.push(mv);
                    } else {
                        //Parsing error - log.
                        return None;
                    }
                    in_move = false;
                }
            } else {
                if !in_parenthesis {
                    if c == '(' {
                        in_parenthesis = true;
                    } else if !in_move && c >= 'a' && c <= 'h' {
                        start_index = index;
                        in_move = true;
                    }
                }
                if c == ')' {
                    in_parenthesis = false;
                }
            }
            index = index + 1;
        }
        Some(moves)
    }

    #[wasm_bindgen]
    pub struct Puzzle {
        board: Board,
        solution: Vec<Move>,
        initial_position: Fen,
        first_move: Move,
        current_move: usize,
    }

    #[wasm_bindgen]
    impl Puzzle {
        pub fn from_json(json: &str) -> Option<Puzzle> {
            let json: Value = serde_json::from_str(json).ok()?;
            let board = json["tacticInfo"]["startPosition"]
                .as_str()
                .and_then(|fen_str| Fen::try_from(fen_str).ok())
                .map(|fen| Board::from_fen(fen))?;
            let initial_position = json["tacticInfo"]["position"]
                .as_str()
                .and_then(|fen_str| Fen::try_from(fen_str).ok())?;
            let solution_str = json["tacticInfo"]["moves"].as_str()?;
            let solution = parse_moves_string(solution_str)?;
            let first_move = json["tacticInfo"]["prevmove"]
                .as_str()
                .and_then(|move_str| Move::from_uci(move_str).ok())?;
            Some(Puzzle {
                board: board,
                solution: solution,
                initial_position: initial_position,
                first_move: first_move,
                current_move: 0,
            })
        }

        pub fn current_side(&self) -> String {
            match self.board.side_to_move() {
                Color::White => return "white".to_owned(),
                Color::Black => return "black".to_owned(),
            }
        }

        //Replies with either the next move in FEN format, None if invalid or Solved if the puzzle was solved.
        //I'd rather have a tagged enum for this, but the effort to pass it through the ABI makes it not worth it.
        pub fn attempt_uci_move(&mut self, uci: &str) -> Option<String> {
            if let Ok(mv) = Move::from_uci(uci) {
                if !self.board.is_legal(mv) {
                    return Some("Illegal".to_owned());
                } else if mv == self.solution[self.current_move] {
                    let _ = self.board.make_move(mv); //Already checked validity
                    self.current_move = self.current_move + 1;
                    if self.current_move > (self.solution.len() - 1) {
                        return Some("Solved".to_owned());
                    } else {
                        let next_move = self.solution[self.current_move];
                        let _ = self.board.make_move(next_move);
                        self.current_move = self.current_move + 1;
                        return Some(self.board.to_fen().to_string());
                    }
                }
            }
            None
        }

        pub fn get_total_moves_num(&self) -> u32 {
            self.solution.len() as u32
        }

        pub fn get_fen(&self) -> String {
            self.board.to_fen().to_string()
        }

        pub fn get_first_move(&self) -> String {
            self.first_move.to_uci().to_string()
        }

        pub fn get_initial_fen(&self) -> String {
            self.initial_position.to_string()
        }

        pub fn get_legal_moves(&self, source_square: &str) -> Option<Vec<String>> {
            let first_char = source_square.chars().nth(0)?;
            let second_char = source_square.chars().nth(1)?;
            Some(
                self.board
                    .gen_legal_moves()
                    .iter()
                    .filter(|mv| mv.from_square() == (first_char, second_char))
                    .map(|mv| [mv.to_square().0, mv.to_square().1].iter().collect())
                    .collect(),
            )
        }
    }
}
