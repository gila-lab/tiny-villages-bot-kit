//! What a town is worth.

use crate::town::*;
use crate::{Card, Kind};

/// What a town's points depend on besides the town.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Others {
    /// How many Meadhalls the player on your right has: the seat before yours.
    pub meadhalls: u8,
    /// How many players finished their town in an earlier round than this player. `None` while the town isn't finished.
    pub finished_before: Option<u8>,
}

/// A town's points.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Score {
    /// For the buildings of each kind: Homesteads, Food, Craft, Gathering, Rest, Shops, Workshops, the monument.
    pub kinds: [i32; 8],
    /// For the squares without a building. Never above 0.
    pub empty: i32,
}

impl Score {
    pub fn total(&self) -> i32 {
        self.kinds.iter().sum::<i32>() + self.empty
    }
}

/// A town's points if the game ended now. `cards` has the card of each kind, first the Homestead.
pub fn score(town: &Town, cards: &[Card; 7], others: Others) -> Score {
    let look = Look::new(town, cards, others);
    let feedings = look.feedings().into_iter().map(|fed| look.fed_points(fed));
    let fed = feedings.max_by_key(|points| points.iter().sum::<i32>()).expect("there is always a way to feed them");
    let other = look.other_points();
    Score {
        kinds: std::array::from_fn(|kind| fed[kind] + other[kind]),
        empty: if town.has_built(Card::GrandSpire) { 0 } else { -count(!look.all) },
    }
}

fn count(squares: Squares) -> i32 {
    squares.count_ones() as i32
}

/// The value at `n`, or the last one.
fn step(points: &[i32], n: i32) -> i32 {
    points[(n as usize).min(points.len() - 1)]
}

/// A town, with everything the cards ask about it.
struct Look<'a> {
    town: &'a Town,
    cards: &'a [Card; 7],
    others: Others,
    /// Where the buildings of each kind are, as other cards see them: the Bastion counts as a Homestead and not as a monument.
    at: [Squares; 8],
    /// All buildings.
    all: Squares,
    homesteads: Squares,
    bastion: Squares,
    monument: Squares,
}

impl Look<'_> {
    fn new<'a>(town: &'a Town, cards: &'a [Card; 7], others: Others) -> Look<'a> {
        let mut at = [0; 8];
        for square in 0..16 {
            if let Some(kind) = town.kind_at(square) {
                at[kind as usize] |= 1 << square;
            }
        }
        let (homesteads, monument) = (at[Kind::Homestead as usize], at[Kind::Monument as usize]);
        let bastion = if town.has_built(Card::Bastion) { monument } else { 0 };
        at[Kind::Homestead as usize] |= bastion;
        at[Kind::Monument as usize] &= !bastion;
        let all = at.iter().fold(0, |all, squares| all | squares);
        Look { town, cards, others, at, all, homesteads, bastion, monument }
    }

    fn at(&self, kind: Kind) -> Squares {
        self.at[kind as usize]
    }
    /// How many Homesteads are in a set of squares. The Bastion counts as two.
    fn homes(&self, squares: Squares) -> i32 {
        count(squares & self.homesteads) + 2 * count(squares & self.bastion)
    }
    /// How many kinds of buildings are in a set of squares.
    fn kinds(&self, squares: Squares) -> i32 {
        self.at.iter().filter(|&&at| at & squares != 0).count() as i32
    }

    /// The sets of Homesteads that the Food can feed. The player gets the one that is worth the most.
    fn feedings(&self) -> Vec<Squares> {
        let (food, hungry) = (self.at(Kind::Food), self.homesteads | self.bastion);
        let reach = |reach: fn(usize) -> Squares| vec![each(food).fold(0, |fed, square| fed | reach(square)) & hungry];
        // At most `n` of them, wherever they are.
        let some = |n: u32| {
            if hungry.count_ones() <= n {
                return vec![hungry];
            }
            (0..=hungry).filter(|fed| fed & !hungry == 0 && fed.count_ones() == n).collect()
        };
        match self.cards[Kind::Food as usize] {
            _ if food == 0 => vec![0],
            Card::Silo => reach(around),
            Card::Grove => reach(lines),
            Card::Meadow => reach(two_steps),
            Card::Windmill => reach(|_| EDGE),
            Card::Allotment => reach(quarter),
            Card::Grainfield => some(4 * food.count_ones()),
            Card::Orchard => some(5 * food.count_ones()),
            Card::BramblePatch => some(3 * food.count_ones()),
            // The Glasshouse: one whole group for each of them.
            _ => {
                let groups = groups(hungry);
                let n = food.count_ones().min(groups.len() as u32);
                let chosen = (0_u32..1 << groups.len()).filter(|chosen| chosen.count_ones() == n);
                chosen.map(|chosen| each(chosen as u16).fold(0, |fed, group| fed | groups[group])).collect()
            }
        }
    }

    /// The points that depend on which Homesteads are fed, by kind of building.
    fn fed_points(&self, fed: Squares) -> [i32; 8] {
        let mut points = [0; 8];
        let happy = if self.town.has_built(Card::SunVault) { self.homesteads } else { self.homesteads & fed };
        points[Kind::Homestead as usize] = 3 * count(happy);
        points[Kind::Monument as usize] = 5 * count(self.bastion & fed);
        let mut add = |kind: Kind, one: &dyn Fn(usize) -> i32| {
            points[kind as usize] = each(self.at(kind)).map(one).sum();
        };
        match self.cards[Kind::Gathering as usize] {
            Card::Shrine => add(Kind::Gathering, &|_| self.homes(fed)),
            Card::Sanctuary => add(Kind::Gathering, &|i| if self.homes(fed & beside(i)) >= 2 { 4 } else { 0 }),
            _ => {}
        }
        match self.cards[Kind::Rest as usize] {
            Card::Vestry => add(Kind::Rest, &|i| 2 + self.homes(fed & lines(i))),
            Card::ParishSchool => add(Kind::Rest, &|i| 3 + self.homes(fed & beside(i))),
            _ => {}
        }
        if self.cards[Kind::Workshop as usize] == Card::VillageEmporium {
            let many = if self.homes(self.all) >= 5 { 2 } else { 0 };
            add(Kind::Workshop, &|i| 1 + many + if self.homes(fed & lines(i)) >= 2 { 2 } else { 0 });
        }
        points
    }

    /// All the other points, by kind of building.
    fn other_points(&self) -> [i32; 8] {
        let mut points = [0; 8];
        for (i, &card) in self.cards.iter().enumerate() {
            points[i] = self.card_points(card);
        }
        if self.town.monument_built {
            points[7] = self.town.monument.map_or(0, |card| self.monument_points(card));
        }
        points
    }

    fn card_points(&self, card: Card) -> i32 {
        let mine = self.at(card.kind());
        let n = count(mine);
        let sum = |one: &dyn Fn(usize) -> i32| -> i32 { each(mine).map(one).sum() };
        // Each is worth `yes` where the test holds, and `no` elsewhere.
        let each_if = |yes: i32, no: i32, test: &dyn Fn(usize) -> bool| sum(&|i| if test(i) { yes } else { no });
        let other = |i: usize| mine & !(1 << i);
        let has = |squares: Squares, kind: Kind| squares & self.at(kind) != 0;
        match card {
            // Craft.
            Card::Cistern => sum(&|i| self.homes(beside(i))),
            Card::Spring => each_if(2, 0, &|i| beside(i) & mine != 0),
            Card::Watermill => each_if(2, 0, &|i| has(beside(i), Kind::Food) || has(beside(i), Kind::Shop)),
            Card::Toolhouse => n,
            Card::Butcher => each_if(4, 0, &|i| beside(i) & mine == 0),
            Card::Cooperage => each_if(5, 2, &|i| has(beside(i), Kind::Food) && has(beside(i), Kind::Workshop)),
            Card::Tannery => 4 * count(mine & EDGE),
            Card::Joinery => {
                let monument = self.town.monument.filter(|_| self.town.monument_built);
                let wooden = self.cards.iter().copied().chain(monument).filter(|card| card.needs_wood());
                let wooden = wooden.fold(0, |all, card| all | self.at(card.kind()));
                sum(&|i| 2 + count(beside(i) & wooden))
            }
            Card::VillageFountain => sum(&|i| self.kinds(beside(i))),

            // Gathering.
            Card::Priory => {
                each_if(3, 0, &|i| ![Kind::Workshop, Kind::Rest, Kind::Shop].iter().any(|&kind| has(beside(i), kind)))
            }
            Card::Arcade => n * count(mine & CORNERS),
            Card::Bathhouse => groups(mine).into_iter().map(|group| step(&[0, 1, 3, 6, 10, 15], count(group))).sum(),
            Card::CisternYard => sum(&|i| 2 * self.homes(beside(i))),
            Card::Hermitage => each_if(5, 1, &|i| beside(i) & self.all == 0),
            Card::Minster => each_if(6, 2, &|i| lines(i) & !self.all == 0),
            Card::VillageGallery => sum(&|i| 2 * self.kinds(lines(i)).min(4)),

            // Rest.
            Card::Alehouse => step(&[0, 2, 5, 9, 14, 20], n),
            Card::Hostel => step(&[0, -1, 5, -3, 15, -5, 26], n),
            Card::Meadhall => n * if n > self.others.meadhalls as i32 { 3 } else { 2 },
            Card::Waystation => each_if(3, 0, &|i| lines(i) & other(i) == 0),
            Card::Belfry => each_if(5, 2, &|i| CORNERS >> i & 1 == 1),
            Card::Chantry => each_if(4, 1, &|i| has(lines(i), Kind::Monument)),

            // Shops.
            Card::Playhouse => sum(&|i| self.kinds(lines(i)) - 1),
            Card::Bakehouse => each_if(3, 0, &|i| has(beside(i), Kind::Food) || has(beside(i), Kind::Workshop)),
            Card::Bazaar => sum(&|i| count(mine & row(i)).max(count(mine & column(i)))),
            Card::Weaver => n * (1 + count(mine & MIDDLE)),
            Card::Lodge => step(&[0, 1, 3, 6, 10, 15, 21], n) - each_if(2, 0, &|i| beside(i) & mine != 0),
            Card::Taproom => each_if(3, 0, &|i| lines(i) & other(i) == 0),
            Card::Teahouse => sum(&|i| self.kinds(row(i)).max(self.kinds(column(i)))),
            Card::CoachingInn => each_if(5, 1, &|i| EDGE >> i & 1 == 1 && lines(i) & other(i) == 0),

            // Workshops.
            Card::Mint => 4 * n,
            Card::Exchange => n,
            Card::Depot => -(self.town.all_stored() as i32),
            Card::CountingHouse => sum(&|i| self.kinds(lines(i))),
            Card::Apothecary => each_if(4, 1, &|i| self.kinds(beside(i)) >= 3),
            Card::GeneralStore => each_if(5, 2, &|i| self.kinds(beside(i)) >= 2),
            Card::GranaryExchange => n * (3 + count(self.at(Kind::Food)).min(4)),

            // The Homestead, Food, the Foundry, and what `fed_points` counts.
            _ => 0,
        }
    }

    fn monument_points(&self, card: Card) -> i32 {
        let square = self.monument.trailing_zeros() as usize;
        let regular = self.at[..7].iter().filter(|&&at| at != 0).count() as i32;
        let empty = !self.all;
        match card {
            Card::BuildersHall => 1,
            Card::GreatArchive => regular,
            Card::GrandSpire => 2,
            Card::IronCitadel => 7,
            Card::GrandAcademy => 3,
            Card::HighKeep => 2 * self.kinds(beside(square)),
            Card::ElderGrove => self.town.grove as i32,
            Card::TownForum => {
                1 + self.at.iter().flat_map(|&at| groups(at)).map(count).max().expect("the forum itself is a group")
            }
            Card::SkyBaths => 2 * (7 - regular),
            Card::StarSpire => self.others.finished_before.map_or(0, |n| step(&[6, 3, 2, 0], n as i32)),
            Card::GildedPagoda => 2 * self.at.iter().filter(|at| at.count_ones() == 1).count() as i32,
            Card::StoneSanctuary => count(empty).min(3),
            Card::BellFoundry => {
                let sets = [Kind::Homestead, Kind::Gathering, Kind::Workshop].map(|kind| count(self.at(kind)));
                3 + 2 * sets.into_iter().min().unwrap_or(0)
            }
            Card::OldManor => {
                if groups(self.all).len() == 1 {
                    5
                } else {
                    1
                }
            }
            Card::Larkstone => {
                let rows = (0..4).filter(|i| row(i * 4) & empty == 0).count();
                let columns = (0..4).filter(|&i| column(i) & empty == 0).count();
                2 * (rows + columns) as i32
            }
            Card::GreatArboretum => count(lines(square) & empty),
            Card::OldClockTower => count(self.all) / 2 + if CORNERS & empty == 0 { 3 } else { 0 },
            Card::CrescentObelisk => 2 * count(self.all & 0x8421).max(count(self.all & 0x1248)),
            Card::TheGreatColossus => {
                if self.monument & MIDDLE != 0 {
                    8
                } else {
                    0
                }
            }
            // The Bastion and the Sun Vault are in `fed_points`. The others are worth nothing by themselves.
            _ => 0,
        }
    }
}
