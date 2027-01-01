//! One moment of a game, and what can happen next.

use crate::town::each_kind;
use crate::{Card, KINDS, Kind, Others, RESOURCES, Resource, Rng, Score, Square, Squares, Town, each, score};
use std::fmt;

/// What you choose before a game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Table {
    /// 2 to 6.
    pub players: usize,
    pub monuments: bool,
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} players{}", self.players, if self.monuments { ", monuments" } else { "" })
    }
}

/// How a game starts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deal {
    pub table: Table,
    /// The card of each kind, first the Homestead.
    pub cards: [Card; 7],
    /// The two monuments that each player can choose from. `None` for a player whose cards you don't know, and for everyone in a
    /// game without monuments.
    pub dealt: Vec<Option<[Card; 2]>>,
    /// The seat that names the first resource.
    pub first_caller: usize,
}

impl Deal {
    pub fn random(table: Table, rng: &mut Rng) -> Deal {
        // The Chantry wants a monument, so nobody gets it at random in a game without them. They can still choose it.
        let fits = |card: &Card| table.monuments || *card != Card::Chantry;
        let cards = std::array::from_fn(|kind| {
            let all: Vec<Card> = Card::of(KINDS[kind]).filter(fits).collect();
            *rng.pick(&all)
        });
        let mut monuments: Vec<Card> = Card::of(Kind::Monument).collect();
        let mut draw = || monuments.swap_remove(rng.below(monuments.len()));
        let dealt = (0..table.players).map(|_| table.monuments.then(|| [draw(), draw()])).collect();
        Deal { table, cards, dealt, first_caller: rng.below(table.players) }
    }
}

/// What a player can do. Each has a number on the site: see [`Action::number`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Before the game: keep this one of your two monuments. Another player's is `None` until they build it.
    Keep(Option<Card>),
    /// As the Town Caller, name a resource.
    Name(Resource),
    /// Put a cube on an empty square. With a Foundry it can be another resource than the named one.
    Place { square: u8, cube: Resource },
    /// Put the cube on a Depot.
    Store { cube: Resource },
    /// Put the cube on a Depot, and a cube that was `out` of a Depot on an empty square.
    Swap { cube: Resource, out: Resource, square: u8 },
    /// Put the cube on a Homestead. Only with the Founders Stone.
    PlaceOnHomestead { square: u8 },
    /// Build a card. `placement` is where its pattern lies: a place in [`Card::placements`]. The building goes on `square`.
    Build { card: Card, placement: u16, square: u8 },
    /// Choose the resource for a new Foundry or Mint.
    Mark(Resource),
    /// Choose the three kinds the Watchtower waits for: bit 0 is the Homestead.
    Watch { kinds: u8 },
    /// Put a building on an empty square: from the Grand Academy, or one the Watchtower waited for.
    Put { kind: Kind, square: u8 },
    /// Turn a building into one of another kind. From the Builders Hall.
    Change { square: u8, kind: Kind },
    /// Build nothing more in this turn. Or stop changing buildings.
    Pass,
}

impl Action {
    pub fn number(self) -> u32 {
        let (what, rest) = match self {
            Action::Keep(card) => (0, card.map_or(255, Card::number)),
            Action::Name(resource) => (1, resource as u32),
            Action::Place { square, cube } => (3, (square as u32) << 4 | cube as u32),
            Action::Store { cube } => (4, cube as u32),
            Action::Swap { cube, out, square } => (5, (square as u32) << 8 | (out as u32) << 4 | cube as u32),
            Action::PlaceOnHomestead { square } => (6, square as u32),
            Action::Build { card, placement, square } => {
                (7, card.number() << 16 | (placement as u32) << 4 | square as u32)
            }
            Action::Mark(resource) => (8, resource as u32),
            Action::Watch { kinds } => (9, kinds as u32),
            Action::Put { kind, square } => (10, (kind as u32) << 4 | square as u32),
            Action::Change { square, kind } => (11, (kind as u32) << 4 | square as u32),
            Action::Pass => (12, 0),
        };
        what << 24 | rest
    }
    pub fn from_number(number: u32) -> Option<Action> {
        let rest = number & 0xff_ffff;
        let bits = |from: u32, count: u32| rest >> from & ((1 << count) - 1);
        let resource = |from: u32| RESOURCES.get(bits(from, 4) as usize).copied();
        let kind = || KINDS.get(bits(4, 4) as usize).copied();
        let square = bits(0, 4) as u8;
        let action = match number >> 24 {
            0 if rest == 255 => Action::Keep(None),
            0 => Action::Keep(Some(Card::from_number(rest)?)),
            1 => Action::Name(resource(0)?),
            3 => Action::Place { square: bits(4, 4) as u8, cube: resource(0)? },
            4 => Action::Store { cube: resource(0)? },
            5 => Action::Swap { cube: resource(0)?, out: resource(4)?, square: bits(8, 4) as u8 },
            6 => Action::PlaceOnHomestead { square },
            7 => Action::Build { card: Card::from_number(bits(16, 8))?, placement: bits(4, 12) as u16, square },
            8 => Action::Mark(resource(0)?),
            9 => Action::Watch { kinds: bits(0, 7) as u8 },
            10 => Action::Put { kind: kind()?, square },
            11 => Action::Change { kind: kind()?, square },
            12 => Action::Pass,
            _ => return None,
        };
        (action.number() == number).then_some(action)
    }
}

/// What has to happen now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Before the game, the player keeps one of two monuments.
    Keep,
    /// The Town Caller names a resource.
    Name,
    /// The player places the cube.
    Place,
    /// The player builds, as often as they can and want, and then passes.
    Build,
    /// The player chooses the resource for the Foundry or Mint on this square. After that they can change `changes` more buildings.
    Mark {
        square: u8,
        changes: u8,
    },
    /// The player chooses three kinds for the Watchtower.
    Watch,
    /// The player puts any building on an empty square, for the Grand Academy.
    Gift,
    /// The player can change this many buildings, for the Builders Hall.
    Change {
        left: u8,
    },
    /// After everyone's turn, the player puts the buildings in their town that the Watchtower waited for.
    Arrive,
    Over,
}

/// A game in progress, as one player knows it.
#[derive(Clone, PartialEq, Debug)]
pub struct State {
    pub table: Table,
    /// The card of each kind, first the Homestead.
    pub cards: [Card; 7],
    /// The two monuments each player could choose from, where you know them.
    pub dealt: Vec<Option<[Card; 2]>>,
    /// One for each seat.
    pub towns: Vec<Town>,
    pub phase: Phase,
    /// Who has to do something.
    pub current: usize,
    /// The Town Caller.
    pub caller: usize,
    /// The resource of this round, once it is named.
    pub named: Option<Resource>,
    /// Counts from 0.
    pub round: u8,
    /// Whose turn is still to come in this round, in order. The first one is `current`. Turns don't depend on each other, so on the
    /// site everyone takes them at the same time.
    pub turns: Vec<usize>,
    /// The kinds that each player has built in this round: bit 0 is the Homestead.
    pub built: Vec<u8>,
    /// The kinds that the Watchtower still brings in this round.
    pub arriving: u8,
}

impl State {
    pub fn new(deal: &Deal) -> State {
        let players = deal.table.players;
        let mut game = State {
            table: deal.table,
            cards: deal.cards,
            dealt: deal.dealt.clone(),
            towns: vec![Town::default(); players],
            phase: Phase::Keep,
            current: 0,
            caller: deal.first_caller,
            named: None,
            round: 0,
            turns: Vec::new(),
            built: vec![0; players],
            arriving: 0,
        };
        if !deal.table.monuments {
            game.start_round();
        }
        game
    }

    pub fn is_over(&self) -> bool {
        self.phase == Phase::Over
    }
    /// The card for a kind of building. For the monument it is the player's own, if you know it.
    pub fn card(&self, kind: Kind, seat: usize) -> Option<Card> {
        if kind == Kind::Monument { self.towns[seat].monument } else { Some(self.cards[kind as usize]) }
    }
    /// The seats that aren't finished with their towns.
    pub fn playing(&self) -> Vec<usize> {
        (0..self.towns.len()).filter(|&seat| self.towns[seat].finished.is_none()).collect()
    }

    // ----- points -----

    /// A player's points if the game ended now.
    pub fn score(&self, seat: usize) -> Score {
        score(&self.towns[seat], &self.cards, self.others(seat))
    }
    /// What a player's points depend on besides their own town.
    pub fn others(&self, seat: usize) -> Others {
        let meadhall = self.cards[Kind::Rest as usize] == Card::Meadhall;
        let right = &self.towns[(seat + self.towns.len() - 1) % self.towns.len()];
        let before =
            |round: u8| self.towns.iter().filter(|town| town.finished.is_some_and(|r| r < round)).count() as u8;
        Others {
            meadhalls: if meadhall { right.with(Kind::Rest).count_ones() as u8 } else { 0 },
            finished_before: self.towns[seat].finished.map(before),
        }
    }
    /// The seats from first to last place if the game ended now. Equal points: first who was the Town Caller less often, then who
    /// has more buildings, then more Homesteads.
    pub fn ranking(&self) -> Vec<usize> {
        let key = |&seat: &usize| {
            let town = &self.towns[seat];
            let buildings = town.buildings().count_ones();
            (-self.score(seat).total(), town.called, !buildings, !town.homesteads(Squares::MAX))
        };
        let mut seats: Vec<usize> = (0..self.towns.len()).collect();
        seats.sort_by_cached_key(key);
        seats
    }

    // ----- what the player can do -----

    /// Everything the player to move may do.
    pub fn legal_actions(&self) -> Vec<Action> {
        let town = &self.towns[self.current];
        let empty = town.empty();
        let put = |kind: Kind| each(empty).map(move |square| Action::Put { kind, square: square as u8 });
        let regular = || KINDS[..7].iter().copied().filter(|&kind| self.can_get(town, kind));
        let or_pass = |actions: Vec<Action>| if actions.is_empty() { vec![Action::Pass] } else { actions };
        match self.phase {
            Phase::Over => Vec::new(),
            Phase::Keep => match self.dealt[self.current] {
                Some(two) => two.map(|card| Action::Keep(Some(card))).to_vec(),
                None => vec![Action::Keep(None)],
            },
            Phase::Name => {
                // Not what is on your own Mints, unless that is everything.
                let mint = self.cards[Kind::Workshop as usize] == Card::Mint && !town.all_marked();
                let may = |resource: &Resource| !(mint && town.marked(*resource) != 0);
                RESOURCES.into_iter().filter(may).map(Action::Name).collect()
            }
            Phase::Place => self.legal_places(town, empty),
            Phase::Build => {
                let mut actions = self.legal_builds(town, empty);
                actions.push(Action::Pass);
                actions
            }
            Phase::Mark { .. } => {
                let mint = self.cards[Kind::Workshop as usize] == Card::Mint;
                let free = |resource: &Resource| !(mint && town.marked(*resource) != 0);
                RESOURCES.into_iter().filter(free).map(Action::Mark).collect()
            }
            Phase::Watch => {
                let can: u8 = regular().map(|kind| 1 << kind as u8).sum();
                let three = (0..0x80_u8).filter(|kinds| kinds.count_ones() == 3 && kinds & !can == 0);
                three.map(|kinds| Action::Watch { kinds }).collect()
            }
            Phase::Gift => or_pass(regular().flat_map(put).collect()),
            Phase::Arrive => {
                or_pass(each_kind(self.arriving).filter(|&kind| self.can_get(town, kind)).flat_map(put).collect())
            }
            Phase::Change { .. } => {
                let squares = each(town.buildings() & !town.with(Kind::Monument));
                let mut actions: Vec<Action> = squares
                    .flat_map(|square| {
                        let others = regular().filter(move |&kind| town.kind_at(square) != Some(kind));
                        others.map(move |kind| Action::Change { square: square as u8, kind })
                    })
                    .collect();
                actions.push(Action::Pass);
                actions
            }
        }
    }

    /// Everybody can have five Mints, one for each resource. There is no limit for other buildings.
    fn can_get(&self, town: &Town, kind: Kind) -> bool {
        let mint = kind == Kind::Workshop && self.cards[kind as usize] == Card::Mint;
        !mint || (town.with(kind).count_ones() < 5 && !town.all_marked())
    }
    /// The squares whose building can stand for any cube.
    fn wild(&self, town: &Town) -> Squares {
        if self.cards[Kind::Workshop as usize] == Card::Exchange { town.with(Kind::Workshop) } else { 0 }
    }

    fn legal_places(&self, town: &Town, empty: Squares) -> Vec<Action> {
        let named = self.named.expect("a resource is named before anyone places it");
        // Foundries, Depots and the Founders Stone only work when someone else names the resource.
        let other = self.current != self.caller;
        let workshop = self.cards[Kind::Workshop as usize];
        let any = other && workshop == Card::Foundry && town.marked(named) != 0;
        let depots = if other && workshop == Card::Depot { town.with(Kind::Workshop).count_ones() as u8 } else { 0 };
        let mut actions = Vec::new();
        for cube in RESOURCES.into_iter().filter(|&resource| any || resource == named) {
            actions.extend(each(empty).map(|square| Action::Place { square: square as u8, cube }));
            if depots == 0 {
                continue;
            }
            if town.all_stored() < 3 * depots {
                actions.push(Action::Store { cube });
            }
            for out in RESOURCES.into_iter().filter(|&out| out != cube && town.stored[out as usize] > 0) {
                actions.extend(each(empty).map(|square| Action::Swap { cube, out, square: square as u8 }));
            }
        }
        if other && town.has_built(Card::FoundersStone) {
            let bare = |&square: &usize| town.squares[square] == Square::Building { kind: Kind::Homestead, cube: None };
            actions.extend((0..16).filter(bare).map(|square| Action::PlaceOnHomestead { square: square as u8 }));
        }
        actions
    }

    fn legal_builds(&self, town: &Town, empty: Squares) -> Vec<Action> {
        let wild = self.wild(town);
        let have = RESOURCES.map(|resource| town.cubes(resource) | wild);
        let monument = town.monument.filter(|_| !town.monument_built);
        let mut actions = Vec::new();
        for card in self.cards.into_iter().filter(|card| self.can_get(town, card.kind())).chain(monument) {
            for (number, placement) in card.placements().iter().enumerate() {
                // At least one of the cubes is a real one.
                let used = placement.squares & !wild;
                if used == 0 || (0..5).any(|resource| placement.needs[resource] & !have[resource] != 0) {
                    continue;
                }
                let anywhere = card == Card::Toolhouse || town.has_built(Card::SunObelisk);
                let squares = if anywhere { empty | used } else { used };
                let build = |square| Action::Build { card, placement: number as u16, square: square as u8 };
                actions.extend(each(squares).map(build));
            }
        }
        actions
    }

    // ----- what happens -----

    /// Do one of [`State::legal_actions`]. It doesn't check that it is one.
    pub fn apply(&mut self, action: Action) {
        let wild = self.wild(&self.towns[self.current]);
        let town = &mut self.towns[self.current];
        match action {
            Action::Keep(card) => {
                town.monument = card;
                self.current += 1;
                if self.current == self.towns.len() {
                    self.start_round();
                }
            }
            Action::Name(resource) => {
                town.called += 1;
                self.named = Some(resource);
                let players = self.towns.len();
                let order = (0..players).map(|i| (self.caller + i) % players);
                self.turns = order.filter(|&seat| self.towns[seat].finished.is_none()).collect();
                self.start_turn();
            }
            Action::Place { square, cube } => {
                town.squares[square as usize] = Square::Cube(cube);
                self.phase = Phase::Build;
            }
            Action::Store { cube } => {
                town.stored[cube as usize] += 1;
                self.phase = Phase::Build;
            }
            Action::Swap { cube, out, square } => {
                town.stored[out as usize] -= 1;
                town.stored[cube as usize] += 1;
                town.squares[square as usize] = Square::Cube(out);
                self.phase = Phase::Build;
            }
            Action::PlaceOnHomestead { square } => {
                town.squares[square as usize] = Square::Building { kind: Kind::Homestead, cube: self.named };
                self.phase = Phase::Build;
            }
            Action::Build { card, placement, square } => {
                for used in each(card.placements()[placement as usize].squares & !wild) {
                    town.squares[used] = Square::Empty;
                }
                town.put(square as usize, card.kind());
                if card.kind() == Kind::Monument {
                    town.monument_built = true;
                    match card {
                        Card::ElderGrove => {
                            town.grove = [0, 1, 2, 3, 4, 5, 8][(town.buildings().count_ones() as usize).min(6)];
                        }
                        Card::Watchtower => self.phase = Phase::Watch,
                        Card::GrandAcademy if town.empty() != 0 => self.phase = Phase::Gift,
                        Card::BuildersHall => self.phase = Phase::Change { left: 2 },
                        _ => {}
                    }
                } else {
                    self.built[self.current] |= 1 << card.kind() as u8;
                    self.settle(square, card.kind(), 0);
                }
            }
            Action::Mark(resource) => {
                let Phase::Mark { square, changes } = self.phase else { panic!("there is nothing to mark") };
                town.squares[square as usize] = Square::Building { kind: Kind::Workshop, cube: Some(resource) };
                self.go_on(changes);
            }
            Action::Watch { kinds } => {
                town.watching = kinds;
                self.phase = Phase::Build;
            }
            Action::Put { kind, square } => {
                town.put(square as usize, kind);
                if self.phase == Phase::Arrive {
                    town.watching &= !(1 << kind as u8);
                    self.arriving &= !(1 << kind as u8);
                }
                self.settle(square, kind, 0);
            }
            Action::Change { square, kind } => {
                let Phase::Change { left } = self.phase else { panic!("there is nothing to change") };
                let depot = town.kind_at(square as usize) == Some(Kind::Workshop)
                    && self.cards[Kind::Workshop as usize] == Card::Depot;
                town.put(square as usize, kind);
                if depot {
                    // What doesn't fit on the other Depots is gone.
                    let room = 3 * town.with(Kind::Workshop).count_ones() as u8;
                    for resource in 0..5 {
                        let too_many = town.all_stored().saturating_sub(room);
                        town.stored[resource] -= town.stored[resource].min(too_many);
                    }
                }
                self.settle(square, kind, left - 1);
            }
            Action::Pass => match self.phase {
                Phase::Arrive => self.end_round(),
                Phase::Build => {
                    self.turns.remove(0);
                    if self.turns.is_empty() { self.arrive() } else { self.start_turn() }
                }
                _ => self.phase = Phase::Build,
            },
        }
    }

    /// Let `seat` take the next turn of this round. That changes nothing for anyone: turns don't depend on each other.
    pub fn take_turn_first(&mut self, seat: usize) {
        if let Some(i) = self.turns.iter().position(|&other| other == seat) {
            self.turns[..=i].rotate_right(1);
            self.current = seat;
        }
    }

    fn start_round(&mut self) {
        self.named = None;
        self.built.fill(0);
        self.arriving = 0;
        self.phase = Phase::Name;
        self.current = self.caller;
    }

    fn start_turn(&mut self) {
        self.current = self.turns[0];
        self.phase = Phase::Place;
    }

    /// There is a new building. A Foundry or Mint needs a resource first.
    fn settle(&mut self, square: u8, kind: Kind, changes: u8) {
        let town = &self.towns[self.current];
        let card = self.cards[Kind::Workshop as usize];
        if kind == Kind::Workshop && (card == Card::Foundry || card == Card::Mint && !town.all_marked()) {
            self.phase = Phase::Mark { square, changes };
        } else {
            self.go_on(changes);
        }
    }

    /// Go back to building, to changing buildings, or to what the Watchtower brings.
    fn go_on(&mut self, changes: u8) {
        if self.turns.is_empty() {
            self.phase = Phase::Arrive;
            self.check_arriving();
        } else {
            self.phase = if changes > 0 { Phase::Change { left: changes } } else { Phase::Build };
        }
    }

    /// Everyone had their turn. Does the Watchtower bring its owner something that a neighbour has built?
    fn arrive(&mut self) {
        let players = self.towns.len();
        let owner = self.towns.iter().position(|town| town.has_built(Card::Watchtower));
        if let Some(owner) = owner {
            let near = self.built[(owner + 1) % players] | self.built[(owner + players - 1) % players];
            self.arriving = near & self.towns[owner].watching;
            self.current = owner;
            self.go_on(0);
        } else {
            self.end_round();
        }
    }

    /// End the round when nothing more can arrive.
    fn check_arriving(&mut self) {
        let town = &self.towns[self.current];
        if !self.can_get(town, Kind::Workshop) {
            self.arriving &= !(1 << Kind::Workshop as u8);
        }
        if self.arriving == 0 || town.empty() == 0 {
            self.end_round();
        }
    }

    fn end_round(&mut self) {
        for town in &mut self.towns {
            if town.finished.is_none() && town.empty() == 0 {
                town.finished = Some(self.round);
            }
        }
        self.arriving = 0;
        let playing = self.playing();
        if playing.is_empty() {
            self.phase = Phase::Over;
            return;
        }
        // The next seat that still plays is the Town Caller, but not who has the Iron Citadel, unless they are the only one left.
        let players = self.towns.len();
        let may = |seat: &usize| {
            playing == [*seat] || playing.contains(seat) && !self.towns[*seat].has_built(Card::IronCitadel)
        };
        self.caller = (1..=players).map(|i| (self.caller + i) % players).find(may).expect("there is one Iron Citadel");
        self.round = self.round.saturating_add(1);
        self.start_round();
    }
}
