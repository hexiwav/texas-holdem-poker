#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit { Club, Diamond, Heart, Spade, }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank { Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankError { OutOfRange, }

impl Rank {
	pub fn to_value(&self) -> u8 { match self { Rank::Two => 2, Rank::Three => 3, Rank::Four => 4, Rank::Five => 5, Rank::Six => 6, Rank::Seven => 7, Rank::Eight => 8, Rank::Nine => 9, Rank::Ten => 10, Rank::Jack => 11, Rank::Queen => 12, Rank::King => 13, Rank::Ace => 14 } }
	pub fn from_value(value: u8) -> Result<Rank, RankError> { match value { 2 => Ok(Rank::Two), 3 => Ok(Rank::Three), 4 => Ok(Rank::Four), 5 => Ok(Rank::Five), 6 => Ok(Rank::Six), 7 => Ok(Rank::Seven), 8 => Ok(Rank::Eight), 9 => Ok(Rank::Nine), 10 => Ok(Rank::Ten), 11 => Ok(Rank::Jack), 12 => Ok(Rank::Queen), 13 => Ok(Rank::King), 14 => Ok(Rank::Ace), _ => Err(RankError::OutOfRange) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card { suit: Suit, rank: Rank, }

impl Card {
	pub fn new(suit: Suit, rank: Rank) -> Card { Card { suit, rank } }
	pub fn get_suit(&self) -> Suit { self.suit }
	pub fn get_rank(&self) -> Rank { self.rank }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfKind, Straight, Flush, FullHouse, FourOfKind, StraightFlush, }

#[derive(Debug, Clone, Copy)]
pub struct HandCards { category: HandCategory, cards: [Card; 5], }

impl HandCards {
	pub fn get_ranks(&self) -> [Rank; 5] { self.cards.map(|card| card.get_rank()) }
	pub fn new(cards: [Card; 5]) -> HandCards {
		HandCards { category: HandCategory::HighCard, cards }
	}
}
impl PartialEq for HandCards {
	fn eq(&self, other: &HandCards) -> bool { self.category == other.category && self.get_ranks() == other.get_ranks() }
}
impl Eq for HandCards {}
impl PartialOrd for HandCards {
	fn partial_cmp(&self, other: &HandCards) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) }
}
impl Ord for HandCards {
	fn cmp(&self, other: &HandCards) -> std::cmp::Ordering {
		self.category.cmp(&other.category).then_with(|| self.get_ranks().cmp(&other.get_ranks()))
	}
}

fn main() {
    let h1 = HandCards::new([
		Card::new(Suit::Spade, Rank::Eight),
		Card::new(Suit::Heart, Rank::Seven),
		Card::new(Suit::Diamond, Rank::Six),
		Card::new(Suit::Club, Rank::Four),
		Card::new(Suit::Diamond, Rank::Three),
	]);
    let h2 = HandCards::new([
		Card::new(Suit::Heart, Rank::Eight),
		Card::new(Suit::Diamond, Rank::Seven),
		Card::new(Suit::Spade, Rank::Six),
		Card::new(Suit::Diamond, Rank::Four),
		Card::new(Suit::Club, Rank::Three),
	]);
    let h3 = HandCards::new([
		Card::new(Suit::Heart, Rank::Eight),
		Card::new(Suit::Diamond, Rank::Seven),
		Card::new(Suit::Spade, Rank::Six),
		Card::new(Suit::Diamond, Rank::Five),
		Card::new(Suit::Club, Rank::Two),
	]);
	
	println!("{} {} {}", h1 < h2, h1 == h2, h1 > h2);
	println!("{} {} {}", h2 < h3, h2 == h3, h2 > h3);
}
