use std::cmp::Ordering;
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suit { Club, Diamond, Heart, Spade, }
use Suit::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank { Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace, }
use Rank::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankError { OutOfRange, }

impl Rank {
	pub fn to_value(&self) -> u8 { match self { Two => 2, Three => 3, Four => 4, Five => 5, Six => 6, Seven => 7, Eight => 8, Nine => 9, Ten => 10, Jack => 11, Queen => 12, King => 13, Ace => 14 } }
	pub fn from_value(value: u8) -> Result<Rank, RankError> { match value { 2 => Ok(Two), 3 => Ok(Three), 4 => Ok(Four), 5 => Ok(Five), 6 => Ok(Six), 7 => Ok(Seven), 8 => Ok(Eight), 9 => Ok(Nine), 10 => Ok(Ten), 11 => Ok(Jack), 12 => Ok(Queen), 13 => Ok(King), 14 => Ok(Ace), _ => Err(RankError::OutOfRange) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card { suit: Suit, rank: Rank, }

impl Card {
	pub fn new(suit: Suit, rank: Rank) -> Card { Card { suit, rank } }
}
impl PartialOrd for Card {
	fn partial_cmp(&self, other: &Card) -> Option<Ordering> { if self.rank == other.rank { if self.suit == other.suit { Some(Ordering::Equal) } else { None } } else { Some(self.rank.cmp(&other.rank)) } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfKind, Straight, Flush, FullHouse, FourOfKind, StraightFlush, }
use HandCategory::*;

#[derive(Debug, Clone, Copy)]
pub struct HandCards { category: HandCategory, cards: [Card; 5], }

impl HandCards {
	pub fn get_ranks(&self) -> [Rank; 5] { self.cards.map(|card| card.rank) }
	pub fn new(mut cards: [Card; 5]) -> HandCards {
		cards.sort_unstable_by_key(|card| std::cmp::Reverse(card.rank));
		let straight = cards.windows(2).all(|pair| pair[0].rank.to_value() - pair[1].rank.to_value() == 1) || if cards.map(|card| card.rank) == [ Ace, Five, Four, Three, Two, ] { cards = [ 1, 2, 3, 4, 0, ].map(|i| cards[i]); true } else { false };
		let flush = cards.windows(2).all(|pair| pair[0].suit == pair[1].suit);
		match cards.windows(2).enumerate().fold(0u8, |current, (i, card_pair)| current | if card_pair[0].rank == card_pair[1].rank { 1u8 << i } else { 0 }) {
			0u8 => if straight { 
				if flush {
					HandCards { category: StraightFlush, cards, }
				}
				else {
					HandCards { category: Straight, cards, }
				}
			}
			else {
				if flush {
					HandCards { category: Flush, cards, }
				}
				else {
					HandCards { category: HighCard, cards, }
				}
			},
			1u8 => HandCards { category: OnePair, cards, },
			2u8 => HandCards { category: OnePair, cards: [ 1, 2, 0, 3, 4, ].map(|i| cards[i]), },
			3u8 => HandCards { category: ThreeOfKind, cards, },
			4u8 => HandCards { category: OnePair, cards: [ 2, 3, 0, 1, 4, ].map(|i| cards[i]), },
			5u8 => HandCards { category: TwoPair, cards, },
			6u8 => HandCards { category: ThreeOfKind, cards: [ 1, 2, 3, 0, 4, ].map(|i| cards[i]), },
			7u8 => HandCards { category: FourOfKind, cards, },
			8u8 => HandCards { category: OnePair, cards: [ 3, 4, 0, 1, 2, ].map(|i| cards[i]), },
			9u8 => HandCards { category: TwoPair, cards: [ 0, 1, 3, 4, 2, ].map(|i| cards[i]), },
			10u8 => HandCards { category: TwoPair, cards: [ 1, 2, 3, 4, 0, ].map(|i| cards[i]), },
			11u8 => HandCards { category: FullHouse, cards, },
			12u8 => HandCards { category: ThreeOfKind, cards: [ 2, 3, 4, 0, 1, ].map(|i| cards[i]), },
			13u8 => HandCards { category: FullHouse, cards: [ 2, 3, 4, 0, 1, ].map(|i| cards[i]), },
			14u8 => HandCards { category: FourOfKind, cards: [ 1, 2, 3, 4, 0, ].map(|i| cards[i]), },
			_ => unreachable!(),
		}
	}
}
impl PartialEq for HandCards {
	fn eq(&self, other: &HandCards) -> bool { self.category == other.category && self.get_ranks() == other.get_ranks() }
}
impl Eq for HandCards {}
impl PartialOrd for HandCards {
	fn partial_cmp(&self, other: &HandCards) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for HandCards {
	fn cmp(&self, other: &HandCards) -> Ordering {
		self.category.cmp(&other.category).then_with(|| self.get_ranks().cmp(&other.get_ranks()))
	}
}

pub fn best_hand_cards(cards: [Card; 7]) -> HandCards {
	cards.into_iter().combinations(5).map(|combo| HandCards::new(combo.try_into().unwrap())).max().unwrap()
}

fn main() {
	println!("=== rank conversions ===");
	for value in 1u8..=15 {
		println!("Rank::from_value({}) = {:?}", value, Rank::from_value(value));
	}
	println!("Two.to_value() = {:?}", Two.to_value());
	println!("Ace.to_value() = {:?}", Ace.to_value());

	println!("=== card comparison ===");
	let ace_spade = Card::new(Spade, Ace);
	let ace_heart = Card::new(Heart, Ace);
	let king_spade = Card::new(Spade, King);
	println!("ace_spade = {:?}", ace_spade);
	println!("ace_heart = {:?}", ace_heart);
	println!("king_spade = {:?}", king_spade);
	println!("ace_spade.partial_cmp(&ace_heart) = {:?}", ace_spade.partial_cmp(&ace_heart));
	println!("ace_spade.partial_cmp(&king_spade) = {:?}", ace_spade.partial_cmp(&king_spade));

	println!("=== hand categories ===");
	let high_card = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, King),
		Card::new(Club, Nine),
		Card::new(Diamond, Five),
		Card::new(Club, Three),
	]);
	println!("high_card = {:?}", high_card);
	println!("high_card.get_ranks() = {:?}", high_card.get_ranks());
	assert_eq!(high_card.category, HighCard);

	let one_pair = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, King),
		Card::new(Diamond, Queen),
		Card::new(Spade, Jack),
	]);
	println!("one_pair = {:?}", one_pair);
	println!("one_pair.get_ranks() = {:?}", one_pair.get_ranks());
	assert_eq!(one_pair.category, OnePair);

	let two_pair = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, King),
		Card::new(Diamond, King),
		Card::new(Spade, Queen),
	]);
	println!("two_pair = {:?}", two_pair);
	println!("two_pair.get_ranks() = {:?}", two_pair.get_ranks());
	assert_eq!(two_pair.category, TwoPair);

	let three_of_kind = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, Ace),
		Card::new(Diamond, King),
		Card::new(Spade, Queen),
	]);
	println!("three_of_kind = {:?}", three_of_kind);
	println!("three_of_kind.get_ranks() = {:?}", three_of_kind.get_ranks());
	assert_eq!(three_of_kind.category, ThreeOfKind);

	let straight = HandCards::new([
		Card::new(Spade, Nine),
		Card::new(Heart, Eight),
		Card::new(Club, Seven),
		Card::new(Diamond, Six),
		Card::new(Spade, Five),
	]);
	println!("straight = {:?}", straight);
	println!("straight.get_ranks() = {:?}", straight.get_ranks());
	assert_eq!(straight.category, Straight);

	let wheel = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Five),
		Card::new(Club, Four),
		Card::new(Diamond, Three),
		Card::new(Spade, Two),
	]);
	println!("wheel = {:?}", wheel);
	println!("wheel.get_ranks() = {:?}", wheel.get_ranks());
	assert_eq!(wheel.category, Straight);

	let flush = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Spade, King),
		Card::new(Spade, Nine),
		Card::new(Spade, Five),
		Card::new(Spade, Three),
	]);
	println!("flush = {:?}", flush);
	println!("flush.get_ranks() = {:?}", flush.get_ranks());
	assert_eq!(flush.category, Flush);

	let full_house = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, Ace),
		Card::new(Diamond, King),
		Card::new(Spade, King),
	]);
	println!("full_house = {:?}", full_house);
	println!("full_house.get_ranks() = {:?}", full_house.get_ranks());
	assert_eq!(full_house.category, FullHouse);

	let four_of_kind = HandCards::new([
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, Ace),
		Card::new(Diamond, Ace),
		Card::new(Spade, King),
	]);
	println!("four_of_kind = {:?}", four_of_kind);
	println!("four_of_kind.get_ranks() = {:?}", four_of_kind.get_ranks());
	assert_eq!(four_of_kind.category, FourOfKind);

	let straight_flush = HandCards::new([
		Card::new(Spade, Nine),
		Card::new(Spade, Eight),
		Card::new(Spade, Seven),
		Card::new(Spade, Six),
		Card::new(Spade, Five),
	]);
	println!("straight_flush = {:?}", straight_flush);
	println!("straight_flush.get_ranks() = {:?}", straight_flush.get_ranks());
	assert_eq!(straight_flush.category, StraightFlush);

	println!("=== hand ordering ===");
	println!("high_card < one_pair = {:?}", high_card < one_pair);
	println!("one_pair < two_pair = {:?}", one_pair < two_pair);
	println!("two_pair < three_of_kind = {:?}", two_pair < three_of_kind);
	println!("three_of_kind < straight = {:?}", three_of_kind < straight);
	println!("straight < flush = {:?}", straight < flush);
	println!("flush < full_house = {:?}", flush < full_house);
	println!("full_house < four_of_kind = {:?}", full_house < four_of_kind);
	println!("four_of_kind < straight_flush = {:?}", four_of_kind < straight_flush);

	let mut sorted = [high_card, one_pair, two_pair, three_of_kind, straight, flush, full_house, four_of_kind, straight_flush];
	sorted.sort();
	println!("sorted hands = {:?}", sorted);

	println!("=== best_hand_cards ===");
	let seven_straight_flush = [
		Card::new(Spade, Ace),
		Card::new(Spade, King),
		Card::new(Spade, Queen),
		Card::new(Spade, Jack),
		Card::new(Spade, Ten),
		Card::new(Heart, Ace),
		Card::new(Club, King),
	];
	let best_straight_flush = best_hand_cards(seven_straight_flush);
	println!("best_straight_flush = {:?}", best_straight_flush);
	println!("best_straight_flush.get_ranks() = {:?}", best_straight_flush.get_ranks());
	assert_eq!(best_straight_flush.category, StraightFlush);

	let seven_full_house = [
		Card::new(Spade, Ace),
		Card::new(Heart, Ace),
		Card::new(Club, Ace),
		Card::new(Spade, King),
		Card::new(Heart, King),
		Card::new(Spade, Queen),
		Card::new(Heart, Jack),
	];
	let best_full_house = best_hand_cards(seven_full_house);
	println!("best_full_house = {:?}", best_full_house);
	println!("best_full_house.get_ranks() = {:?}", best_full_house.get_ranks());
	assert_eq!(best_full_house.category, FullHouse);
}