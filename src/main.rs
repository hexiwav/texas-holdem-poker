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
impl PartialOrd for Card {
	fn partial_cmp(&self, other: &Card) -> Option<std::cmp::Ordering> { if self.rank == other.rank { if self.suit == other.suit { Some(std::cmp::Ordering::Equal) } else { None } } else { Some(self.rank.cmp(&other.rank)) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfKind, Straight, Flush, FullHouse, FourOfKind, StraightFlush, }

#[derive(Debug, Clone, Copy)]
pub struct HandCards { category: HandCategory, cards: [Card; 5], }

impl HandCards {
	pub fn get_ranks(&self) -> [Rank; 5] { self.cards.map(|card| card.rank) }
	pub fn new(mut cards: [Card; 5]) -> HandCards {
		cards.sort_unstable_by_key(|card| std::cmp::Reverse(card.get_rank()));
		let mut straight = cards.windows(2).all(|pair| pair[0].rank.to_value() - pair[1].rank.to_value() == 1);
		if cards.map(|card| card.rank) == [ Rank::Ace, Rank::Five, Rank::Four, Rank::Three, Rank::Two, ] {
			straight = true;
			cards = [ 1, 2, 3, 4, 0, ].map(|i| cards[i]);
		}
		let flush = cards.windows(2).all(|pair| pair[0].suit == pair[1].suit);
		match cards.windows(2).enumerate().fold(0u8, |current, (i, card_pair)| current | if card_pair[0].rank == card_pair[1].rank { 1u8 << i } else {0}) {
			0u8 => if straight { 
				if flush {
					HandCards { category: HandCategory::StraightFlush, cards, }
				}
				else {
					HandCards { category: HandCategory::Straight, cards, }
				}
			}
			else {
				if flush {
					HandCards { category: HandCategory::Flush, cards, }
				}
				else {
					HandCards { category: HandCategory::HighCard, cards, }
				}
			},
			1u8 => HandCards { category: HandCategory::OnePair, cards, },
			2u8 => HandCards { category: HandCategory::OnePair, cards: [ 1, 2, 0, 3, 4 ].map(|i| cards[i]), },
			3u8 => HandCards { category: HandCategory::ThreeOfKind, cards, },
			4u8 => HandCards { category: HandCategory::OnePair, cards: [ 2, 3, 0, 1, 4 ].map(|i| cards[i]), },
			5u8 => HandCards { category: HandCategory::TwoPair, cards, },
			6u8 => HandCards { category: HandCategory::ThreeOfKind, cards: [ 1, 2, 3, 0, 4 ].map(|i| cards[i]), },
			7u8 => HandCards { category: HandCategory::FourOfKind, cards, },
			8u8 => HandCards { category: HandCategory::OnePair, cards: [ 3, 4, 0, 1, 2 ].map(|i| cards[i]), },
			9u8 => HandCards { category: HandCategory::TwoPair, cards: [ 0, 1, 3, 4, 2 ].map(|i| cards[i]), },
			10u8 => HandCards { category: HandCategory::TwoPair, cards: [ 1, 2, 3, 4, 0 ].map(|i| cards[i]), },
			11u8 => HandCards { category: HandCategory::FullHouse, cards, },
			12u8 => HandCards { category: HandCategory::ThreeOfKind, cards: [ 2, 3, 4, 0, 1 ].map(|i| cards[i]), },
			13u8 => HandCards { category: HandCategory::FullHouse, cards: [ 3, 4, 0, 1, 2 ].map(|i| cards[i]), },
			14u8 => HandCards { category: HandCategory::FourOfKind, cards: [ 1, 2, 3, 4, 0 ].map(|i| cards[i]), },
			_ => unreachable!(),
		}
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
	use HandCategory::*;
	use Rank::*;
	use Suit::*;

	let c = |s: Suit, r: Rank| Card::new(s, r);

	let high = HandCards::new([
		c(Diamond, Nine), c(Spade, Ace), c(Club, Five), c(Heart, King), c(Spade, Two),
	]);
	let one_pair = HandCards::new([
		c(Heart, Ace), c(Diamond, Nine), c(Spade, Two), c(Spade, Ace), c(Club, Five),
	]);
	let two_pair = HandCards::new([
		c(Heart, King), c(Spade, Two), c(Spade, Ace), c(Diamond, King), c(Heart, Ace),
	]);
	let trips = HandCards::new([
		c(Club, King), c(Spade, Ace), c(Heart, Ace), c(Spade, Two), c(Diamond, Ace),
	]);
	let straight = HandCards::new([
		c(Diamond, Seven), c(Spade, Nine), c(Spade, Five), c(Heart, Eight), c(Club, Six),
	]);
	let flush = HandCards::new([
		c(Spade, Nine), c(Spade, King), c(Spade, Ace), c(Spade, Two), c(Spade, Five),
	]);
	let full_house = HandCards::new([
		c(Heart, King), c(Spade, Ace), c(Heart, Ace), c(Diamond, King), c(Diamond, Ace),
	]);
	let quads = HandCards::new([
		c(Spade, Ace), c(Club, King), c(Heart, Ace), c(Diamond, Ace), c(Club, Ace),
	]);
	let s_flush = HandCards::new([
		c(Spade, Six), c(Spade, Nine), c(Spade, Five), c(Spade, Seven), c(Spade, Eight),
	]);
	let wheel = HandCards::new([
		c(Diamond, Three), c(Spade, Ace), c(Club, Five), c(Heart, Two), c(Spade, Four),
	]);
	let royal = HandCards::new([
		c(Spade, Jack), c(Spade, Ace), c(Spade, Ten), c(Spade, King), c(Spade, Queen),
	]);
	let six_high = HandCards::new([
		c(Diamond, Four), c(Spade, Six), c(Heart, Two), c(Club, Five), c(Spade, Three),
	]);

	assert_eq!(high.category, HighCard);
	assert_eq!(one_pair.category, OnePair);
	assert_eq!(two_pair.category, TwoPair);
	assert_eq!(trips.category, ThreeOfKind);
	assert_eq!(straight.category, Straight);
	assert_eq!(flush.category, Flush);
	assert_eq!(full_house.category, FullHouse);
	assert_eq!(quads.category, FourOfKind);
	assert_eq!(s_flush.category, StraightFlush);
	assert_eq!(wheel.category, Straight);
	assert_eq!(royal.category, StraightFlush);
	assert_eq!(six_high.category, Straight);

	let ordered = [high, one_pair, two_pair, trips, straight, flush, full_house, quads, s_flush];
	for w in ordered.windows(2) {
		assert!(w[0] < w[1], "expected {:?} < {:?}", w[0].category, w[1].category);
	}
	println!("category chain OK: {:?}", ordered.map(|h| h.category));

	let h_low = HandCards::new([
		c(Heart, King), c(Spade, Two), c(Spade, Ace), c(Diamond, Nine), c(Club, Five),
	]);
	let h_high = HandCards::new([
		c(Club, Five), c(Diamond, Nine), c(Spade, Three), c(Spade, Ace), c(Heart, King),
	]);
	assert!(h_low < h_high, "high card kicker: 2 < 3");
	println!("high card kicker: h_low < h_high = {:?}", h_low.cmp(&h_high));

	let p_aa = HandCards::new([
		c(Heart, Ace), c(Diamond, King), c(Spade, Two), c(Spade, Ace), c(Club, Five),
	]);
	let p_kk = HandCards::new([
		c(Heart, King), c(Diamond, Ace), c(Spade, Jack), c(Spade, King), c(Club, Queen),
	]);
	assert!(p_kk < p_aa, "pair AA > pair KK");
	println!("pair AA vs KK: {:?}", p_aa.cmp(&p_kk));

	let tp_kk = HandCards::new([
		c(Spade, Two), c(Diamond, King), c(Heart, Ace), c(Spade, Ace), c(Club, King),
	]);
	let tp_qq = HandCards::new([
		c(Spade, Two), c(Diamond, Queen), c(Heart, Ace), c(Spade, Ace), c(Club, Queen),
	]);
	assert!(tp_qq < tp_kk, "two pair KK > QQ");
	println!("two pair KK vs QQ: {:?}", tp_kk.cmp(&tp_qq));

	let a1 = HandCards::new([
		c(Spade, Ace), c(Heart, King), c(Diamond, Nine), c(Club, Five), c(Spade, Two),
	]);
	let a2 = HandCards::new([
		c(Heart, Ace), c(Spade, King), c(Club, Nine), c(Diamond, Five), c(Heart, Two),
	]);
	assert_eq!(a1, a2, "same ranks, different suits must be equal");
	println!("suit independence: a1 == a2 = {}", a1 == a2);

	println!("wheel    ranks = {:?}", wheel.get_ranks());
	println!("six_high ranks = {:?}", six_high.get_ranks());
	let ord = wheel.cmp(&six_high);
	println!("wheel.cmp(six_high) = {:?}", ord);
	assert_eq!(ord, std::cmp::Ordering::Less);

	println!("all assertions passed");
}