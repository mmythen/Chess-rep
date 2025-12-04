use std::io::{self, Write};

#[derive(Clone)]
pub struct Position {
    pub piece_types: [Option<(Piece, Colour)>; 64],
    pub w_pawns: u64,
    pub w_knights: u64,
    pub w_bishops: u64,
    pub w_rooks: u64,
    pub w_queens: u64,
    pub w_king: u64,
    pub b_pawns: u64,
    pub b_knights: u64,
    pub b_bishops: u64,
    pub b_rooks: u64,
    pub b_queens: u64,
    pub b_king: u64,
    pub white_pieces: u64,
    pub black_pieces: u64,
    pub all_pieces: u64,
}
impl Position {

    //
    //INITIALIZE POSITION
    //

    pub fn from_fen(fen: &str) -> Self {
        let mut pos = Position {
            piece_types: [None; 64],
            w_pawns: 0, w_knights: 0, w_bishops: 0, w_rooks: 0, w_queens: 0, w_king: 0,
            b_pawns: 0, b_knights: 0, b_bishops: 0, b_rooks: 0, b_queens: 0, b_king: 0,
            white_pieces: 0, black_pieces: 0, all_pieces: 0,
        };
        
        let board_part = fen.split_whitespace().next().unwrap_or("");
        let mut rank = 7;
        let mut file = 0;
        
        for ch in board_part.chars() {
            match ch {
                '/' => {
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => {
                    file += ch.to_digit(10).unwrap() as u8;
                }
                piece_char => {
                    let square = rank * 8 + file;
                    let (piece, colour) = match piece_char {
                        'P' => (Piece::Pawn, Colour::White),
                        'N' => (Piece::Knight, Colour::White),
                        'B' => (Piece::Bishop, Colour::White),
                        'R' => (Piece::Rook, Colour::White),
                        'Q' => (Piece::Queen, Colour::White),
                        'K' => (Piece::King, Colour::White),
                        'p' => (Piece::Pawn, Colour::Black),
                        'n' => (Piece::Knight, Colour::Black),
                        'b' => (Piece::Bishop, Colour::Black),
                        'r' => (Piece::Rook, Colour::Black),
                        'q' => (Piece::Queen, Colour::Black),
                        'k' => (Piece::King, Colour::Black),
                        _ => continue,
                    };
                    pos.add_piece(square, piece, colour);
                    file += 1;
                }
            }
        }
        
        pos.update_bitboards();
        pos
    }

    //
    // MOVE FUNCTIONALITY
    //

    pub fn make_move(&mut self, from: u8, to: u8, piece: Piece, colour: Colour) -> Result<(), String> {
        
        if let Err(error) = self.is_valid(from, to, piece, colour) {
            println!("Error: {}", error);
            return Err(error);
        }
        
        
        if (self.all_pieces & (1u64 << to)) != 0 {
            self.remove_target(to);
        }
        self.clear_piece(from, piece, colour);
        self.add_piece(to, piece, colour);
        self.update_bitboards();

        Ok(())
    }
    fn clear_piece(&mut self, square: u8, piece: Piece, colour: Colour) {
        let mask = !(1u64 << square);
        match (colour, piece) {
            (Colour::White, Piece::Pawn) => self.w_pawns &= mask,
            (Colour::White, Piece::Knight) => self.w_knights &= mask,
            (Colour::White, Piece::Bishop) => self.w_bishops &= mask,
            (Colour::White, Piece::Rook) => self.w_rooks &= mask,
            (Colour::White, Piece::Queen) => self.w_queens &= mask,
            (Colour::White, Piece::King) => self.w_king &= mask,
            (Colour::Black, Piece::Pawn) => self.b_pawns &= mask,
            (Colour::Black, Piece::Knight) => self.b_knights &= mask,
            (Colour::Black, Piece::Bishop) => self.b_bishops &= mask,
            (Colour::Black, Piece::Rook) => self.b_rooks &= mask,
            (Colour::Black, Piece::Queen) => self.b_queens &= mask,
            (Colour::Black, Piece::King) => self.b_king &= mask,
        }
        self.piece_types[square as usize] = None;
    }
    fn add_piece(&mut self, square: u8, piece: Piece, colour: Colour) {
        let mask = 1u64 << square;
        match (colour, piece) {
            (Colour::White, Piece::Pawn) => self.w_pawns |= mask,
            (Colour::White, Piece::Knight) => self.w_knights |= mask,
            (Colour::White, Piece::Bishop) => self.w_bishops |= mask,
            (Colour::White, Piece::Rook) => self.w_rooks |= mask,
            (Colour::White, Piece::Queen) => self.w_queens |= mask,
            (Colour::White, Piece::King) => self.w_king |= mask,
            (Colour::Black, Piece::Pawn) => self.b_pawns |= mask,
            (Colour::Black, Piece::Knight) => self.b_knights |= mask,
            (Colour::Black, Piece::Bishop) => self.b_bishops |= mask,
            (Colour::Black, Piece::Rook) => self.b_rooks |= mask,
            (Colour::Black, Piece::Queen) => self.b_queens |= mask,
            (Colour::Black, Piece::King) => self.b_king |= mask,
        }
        self.piece_types[square as usize] = Some((piece, colour));
    }
    fn remove_target(&mut self, square: u8) -> Option<(Piece, Colour)> {
        if let Some((piece, colour)) = self.piece_types[square as usize] {
            self.clear_piece(square, piece, colour);
            self.piece_types[square as usize] = None;
            Some((piece, colour))
        } else {
            None
        }
    }
    fn update_bitboards(&mut self) {
        self.white_pieces = self.w_pawns | self.w_knights | self.w_bishops | self.w_rooks | self.w_queens | self.w_king;
        self.black_pieces = self.b_pawns | self.b_knights | self.b_bishops | self.b_rooks | self.b_queens | self.b_king;
        self.all_pieces = self.white_pieces | self.black_pieces;
    }

    //
    // DISPLAYING POSITION
    //

    pub fn display(&self) {
        for rank in (0..8).rev() {
            print!("{}|", rank + 1);
            for file in 0..8 {
                let square = rank * 8 + file;
                let piece_char = self.get_piece_char(square);
                print!("{} ", piece_char);
            }
            print!("\n")
        }
        println!("  _______________");
        println!("  a b c d e f g h");
    }
    fn get_piece_char(&self, square: u8) -> char {
        if let Some((piece, colour)) = self.piece_types[square as usize] {
            match (piece, colour) {
                (Piece::Pawn, Colour::White) => 'P',
                (Piece::Knight, Colour::White) => 'N',
                (Piece::Bishop, Colour::White) => 'B',
                (Piece::Rook, Colour::White) => 'R',
                (Piece::Queen, Colour::White) => 'Q',
                (Piece::King, Colour::White) => 'K',
                (Piece::Pawn, Colour::Black) => 'p',
                (Piece::Knight, Colour::Black) => 'n',
                (Piece::Bishop, Colour::Black) => 'b',
                (Piece::Rook, Colour::Black) => 'r',
                (Piece::Queen, Colour::Black) => 'q',
                (Piece::King, Colour::Black) => 'k',
            }
        }
        else {
            '.'
        }
    }
    pub fn get_piece_at(&self, square: u8) -> Option<(Piece, Colour)> {
        return self.piece_types[square as usize]
    }

    //
    // MOVE VALIDATION
    //
    fn is_valid(&self, from: u8, to: u8, piece: Piece, colour: Colour) -> Result<(), String> {
        if from > 63 || to > 63 {
            return Err("Square is out of bounds".to_string());
        }
        match self.piece_types[from as usize] {
            Some((actual_piece, actual_colour)) => {
                if actual_piece != piece || actual_colour != colour {
                    return Err(format!("No {:?} {:?} at that square", colour, piece))
                }
            }
            None => {
                return Err("No piece at that square".to_string())
            }
        }

        if let Some((_, dest_colour)) = self.piece_types[to as usize] {
            if dest_colour == colour {
                return Err("Cannot capture your own piece".to_string())
            }
        }

        if !self.is_legal(from, to, piece, colour) {
            return Err("Illegal Move".to_string())
        }

        Ok(())
    }

    fn is_legal(&self, from: u8, to: u8, piece: Piece, colour: Colour) -> bool {
        let from_file = from % 8;
        let from_rank = from / 8;
        let to_file = to % 8;
        let to_rank = to / 8;

        let file_diff = (to_file).abs_diff(from_file);
        let rank_diff = (to_rank).abs_diff(from_rank);

        match piece {
            Piece::Pawn => {
                let direction = if colour == Colour::White { 1 } else { -1 };
                let start_rank = if colour == Colour::White { 1 } else { 6 };
                
                // Forward move
                if file_diff == 0 {
                    if to_rank as i8 == from_rank as i8 + direction {
                        // One square forward
                        return self.piece_types[to as usize].is_none()
                    } else if from_rank == start_rank && to_rank as i8 == from_rank as i8 + 2 * direction {
                        let intermediate_square = (from as i8 + 8 * direction) as u8;
                        return self.piece_types[to as usize].is_none() && self.piece_types[intermediate_square as usize].is_none()
                    } else {
                        return false
                    }
                } else if file_diff == 1 && to_rank as i8 == from_rank as i8 + direction {
                    // Diagonal capture
                    return self.piece_types[to as usize].is_some()
                } else {
                    return false
                }
            }
            Piece::Knight => {
                return (rank_diff + file_diff == 3) && (file_diff >= 1 && rank_diff >= 1)
            }
            Piece::Bishop => {
                return file_diff == rank_diff && file_diff > 0 && self.is_path_clear(from, to)
            }
            Piece::Rook => {
                return ((file_diff == 0 && rank_diff > 0) || (rank_diff == 0 && file_diff > 0)) && self.is_path_clear(from, to)
            }
            Piece::Queen => {
                return (file_diff == rank_diff && file_diff > 0) || ((file_diff == 0 && rank_diff > 0)
                || (rank_diff == 0 && file_diff > 0)) && self.is_path_clear(from, to)
            }
            Piece::King => {
                return (file_diff + rank_diff) < 3 && (file_diff + rank_diff) > 0
            }
        }
    }

    
    fn is_path_clear(&self, from: u8, to: u8) -> bool {
        let from_file = from % 8;
        let from_rank = from / 8;
        let to_file = to % 8;
        let to_rank = to / 8;
        
        let file_step = if to_file > from_file { 1 } else if to_file < from_file { -1 } else { 0 };
        let rank_step = if to_rank > from_rank { 1 } else if to_rank < from_rank { -1 } else { 0 };
        
        let mut current_file = from_file as i8 + file_step;
        let mut current_rank = from_rank as i8 + rank_step;
        
        while current_file != to_file as i8 || current_rank != to_rank as i8 {
            let square = (current_rank * 8 + current_file) as u8;
            if self.piece_types[square as usize].is_some() {
                return false;
            }
            current_file += file_step;
            current_rank += rank_step;
        }
        
        true
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Colour {
    White,
    Black
}
impl Colour {
    #[allow(dead_code)]
    fn other(self) -> Colour {
        match self {
            Colour::White => Colour::Black,
            Colour::Black => Colour::White
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}


fn main() {
    let mut turn = Colour::White;
    let mut pos = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");

    println!("type 'quit' to quit at any time");
    loop {
        pos.display();
        println!("\n{:?} to move:", turn);
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_lowercase();
        if input == "quit" {
            break
        }
        if let Some((from, to)) = parse_move(&input) {
            if let Some((piece, colour)) =pos.get_piece_at(square_to_num(&from)) {
                if colour != turn {
                    println!("You must move a {:?} piece", turn);
                    continue;
                }
                match pos.make_move(square_to_num(&from), square_to_num(&to), piece, turn) {
                    Ok(()) => {
                        turn = turn.other();
                    }
                    Err(_) => {
                        println!("Try again");
                    }
                }
            } else {
                println!("No piece at {}", from);
            }
        } else {
            println!("Invalid input, enter in the form of 'from to'. example: e2 e4")
        }
    }
}

fn square_to_num(square: &str) -> u8 {
    let parts: Vec<char> = square.trim().chars().collect();
    
    let letter = ((parts[0] as u8) - ('a' as u8)) as u8;
    let num = parts[1].to_digit(10).unwrap() as u8;

    return ((num - 1)*8 + letter) as u8;
}

fn parse_move(input: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    
    let from = parts[0].to_string();
    let to = parts[1].to_string();
    
    if !is_valid_square(&from) || !is_valid_square(&to) {
        return None;
    }
    
    Some((from, to))
}

fn is_valid_square(square: &str) -> bool {
    if square.len() != 2 {
        return false;
    }
    let chars: Vec<char> = square.chars().collect();
    chars[0] >= 'a' && chars[0] <= 'h' && chars[1] >= '1' && chars[1] <= '8'
}
