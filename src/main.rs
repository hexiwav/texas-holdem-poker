#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Suit { Club, Diamond, Heart, Spade, }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rank { Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, }
pub enum RankError { OutOfRange, }
impl Rank {
	pub fn to_value(&self) -> u8 { match self { Rank::Two => 2, Rank::Three => 3, Rank::Four => 4, Rank::Five => 5, Rank::Six => 6, Rank::Seven => 7, Rank::Eight => 8, Rank::Nine => 9, Rank::Ten => 10, Rank::Jack => 11, Rank::Queen => 12, Rank::King => 13, Rank::Ace => 14 } }
	pub fn from_value(value: u8) -> Result<Rank, RankError> { match value { 2 => Ok(Rank::Two), 3 => Ok(Rank::Three), 4 => Ok(Rank::Four), 5 => Ok(Rank::Five), 6 => Ok(Rank::Six), 7 => Ok(Rank::Seven), 8 => Ok(Rank::Eight), 9 => Ok(Rank::Nine), 10 => Ok(Rank::Ten), 11 => Ok(Rank::Jack), 12 => Ok(Rank::Queen), 13 => Ok(Rank::King), 14 => Ok(Rank::Ace), _ => Err(RankError::OutOfRange) } }
}

pub struct Card { suit: Suit, rank: Rank, }
impl Card {
	pub fn new(suit: Suit, rank: Rank) -> Card { Card { suit, rank } }
	pub fn get_suit(&self) -> Suit { self.suit }
	pub fn get_rank(&self) -> Rank { self.rank }
}

fn main() {
    println!("Hello, world!");
}
