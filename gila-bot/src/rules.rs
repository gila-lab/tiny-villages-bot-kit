//! Tiny Villages' rules, as the interface and the tools use them. The rules themselves are in `villages/`.

use crate::game::{Game, Setup, Waiting, number, numbers, players_of, setup, some_of, yes};
use serde_json::{Value, json};
pub use villages::{Action, Rng, State, Table};
use villages::{Card, Deal, KINDS, Kind, Phase, RESOURCES, Square, each};

impl crate::game::Table for Table {
    fn players(&self) -> usize {
        self.players
    }
    /// 4 players with monuments (`b` without) are `4m`.
    fn code(&self) -> String {
        format!("{}{}", self.players, if self.monuments { 'm' } else { 'b' })
    }
    fn read(code: &str) -> Option<Table> {
        let [players, monuments] = code.chars().collect::<Vec<_>>().try_into().ok()?;
        Some(Table {
            players: players.to_digit(10).filter(|n| (2..=6).contains(n))? as usize,
            monuments: matches!(monuments, 'm' | 'b').then_some(monuments == 'm')?,
        })
    }
}

impl Game for State {
    const ID: &str = "tiny-villages";
    const SUPPORTS: &str = r#"{"players":[2,3,4,5,6],"monuments":[false,true]}"#;
    const SECRETS: bool = true;
    type Table = Table;
    type Action = Action;

    fn tables(supports: &Value) -> Result<Vec<Table>, String> {
        let sizes = players_of(supports, &[2, 3, 4, 5, 6])?;
        let with = some_of(supports, "monuments", &[false, true], Value::as_bool)?;
        let table = |players, monuments| Table { players, monuments };
        Ok(sizes.iter().flat_map(|&players| with.iter().map(move |&with| table(players, with))).collect())
    }
    fn number(action: Action) -> u32 {
        action.number()
    }

    fn start(setup: &Setup, _seat: usize) -> Result<State, String> {
        let table = Table { players: number(setup, "players")? as usize, monuments: yes(setup, "monuments")? };
        let first_caller = number(setup, "firstCaller")? as usize;
        if !(2..=6).contains(&table.players) || first_caller >= table.players {
            return Err("\"players\" and \"firstCaller\" don't fit".into());
        }
        let cards = numbers::<u32>(setup, "cards")?.into_iter().map(Card::from_number).collect::<Option<Vec<_>>>();
        let cards: [Card; 7] = cards.and_then(|cards| cards.try_into().ok()).ok_or("\"cards\" isn't seven cards")?;
        if cards.iter().zip(KINDS).any(|(card, kind)| card.kind() != kind) {
            return Err("\"cards\" has a card in a wrong place".into());
        }
        // Nobody has monuments, or there are two for each player whose cards you may see.
        let pair = |list: &Value| -> Option<Option<[Card; 2]>> {
            let monument =
                |n: &Value| Card::from_number(n.as_u64()? as u32).filter(|card| card.kind() == Kind::Monument);
            match list.as_array()?.as_slice() {
                [] => Some(None),
                [a, b] => Some(Some([monument(a)?, monument(b)?])),
                _ => None,
            }
        };
        let list = setup.get("dealt").and_then(Value::as_array).ok_or("\"dealt\" isn't a list")?;
        let dealt: Vec<_> = list.iter().map(pair).collect::<Option<_>>().ok_or("\"dealt\" isn't pairs of monuments")?;
        if dealt.len() != if table.monuments { table.players } else { 0 } {
            return Err("\"dealt\" doesn't fit the players".into());
        }
        let dealt = if table.monuments { dealt } else { vec![None; table.players] };
        Ok(State::new(&Deal { table, cards, dealt, first_caller }))
    }
    fn waiting(&self) -> Waiting {
        match self.phase {
            Phase::Over => Waiting::Over,
            Phase::Place => Waiting::Together(self.turns.clone()),
            _ => Waiting::For(self.current),
        }
    }
    fn legal_numbers(&self) -> Vec<u32> {
        self.legal_actions().into_iter().map(Action::number).collect()
    }
    fn act(&mut self, action: u32) -> Result<(), String> {
        let wrong = format!("{action} isn't legal");
        let action = Action::from_number(action).ok_or(&wrong)?;
        // Somebody else's monument is known once it is built.
        let shown = matches!(action, Action::Keep(Some(card)) if card.kind() == Kind::Monument)
            && self.phase == Phase::Keep
            && self.dealt[self.current].is_none();
        if !shown && !self.legal_actions().contains(&action) {
            return Err(wrong);
        }
        self.apply(action);
        Ok(())
    }
    fn go_to(&mut self, seat: usize) {
        self.take_turn_first(seat);
    }
    fn ends_turn(&self, action: u32) -> bool {
        self.phase == Phase::Build && action == Action::Pass.number()
    }

    fn deal(table: Table, rng: &mut Rng) -> Setup {
        let deal = Deal::random(table, rng);
        let pairs = deal.dealt.iter().flatten().map(|pair| json!(pair.map(Card::number)));
        setup(json!({
            "players": table.players,
            "monuments": table.monuments,
            "cards": deal.cards.map(Card::number),
            "dealt": pairs.collect::<Vec<_>>(),
            "firstCaller": deal.first_caller,
        }))
    }
    fn told(&self, setup: &Setup, events: &[u32], seat: usize) -> (Setup, Vec<u32>) {
        let (mut setup, mut events) = (setup.clone(), events.to_vec());
        if let Some(Value::Array(dealt)) = setup.get_mut("dealt").filter(|_| self.table.monuments) {
            for other in (0..dealt.len()).filter(|&other| other != seat) {
                dealt[other] = json!([]);
                // The first events are what everyone keeps.
                if other < events.len() && !self.towns[other].monument_built {
                    events[other] = Action::Keep(None).number();
                }
            }
        }
        (setup, events)
    }
    fn places(&self) -> Vec<usize> {
        self.ranking()
    }
    fn seen_by(&self, seat: usize) -> Value {
        let towns = self.towns.iter().enumerate().map(|(i, town)| {
            let cubes = town.squares.map(|square| match square {
                Square::Cube(resource) => Some(resource as u8),
                _ => None,
            });
            let buildings =
                [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15].map(|i| town.kind_at(i).map(|kind| kind as u8));
            let marks = town.squares.map(|square| match square {
                Square::Building { kind: Kind::Workshop, cube } => cube.map(|cube| cube as u8),
                _ => None,
            });
            let with_cube =
                |&i: &usize| matches!(town.squares[i], Square::Building { kind: Kind::Homestead, cube: Some(_) });
            json!({
                "cubes": cubes,
                "buildings": buildings,
                "marks": marks,
                "onHomesteads": (0..16).filter(with_cube).collect::<Vec<_>>(),
                "stored": town.stored,
                "monument": town.monument.filter(|_| i == seat || town.monument_built).map(Card::number),
                "monumentBuilt": town.monument_built,
                "watching": town.watching,
                "finished": town.finished,
                "called": town.called,
                "points": self.score(i).total(),
            })
        });
        json!({
            "round": self.round,
            "cards": self.cards.map(Card::number),
            "caller": self.caller,
            "named": self.named.map(|resource| resource as u8),
            "arriving": self.arriving,
            "towns": towns.collect::<Vec<_>>(),
        })
    }

    fn chapter(&self) -> Option<String> {
        Some(if self.phase == Phase::Keep { "Monuments".into() } else { format!("Round {}", self.round + 1) })
    }
    fn describe(&self, name: &dyn Fn(usize) -> String) -> String {
        let mut text = format!("  Buildings: {}\n", self.cards.map(Card::name).join(", "));
        for (seat, town) in self.towns.iter().enumerate() {
            text += &format!("  Seat {seat} ({}): {} points", name(seat), self.score(seat).total());
            if let Some(monument) = town.monument {
                text += &format!(", {}{}", monument.name(), if town.monument_built { "" } else { " not built yet" });
            }
            if town.all_stored() > 0 {
                let stored = RESOURCES.iter().filter(|&&resource| town.stored[resource as usize] > 0);
                let stored = stored.map(|&resource| format!("{} {resource:?}", town.stored[resource as usize]));
                text += &format!(", stored {}", stored.collect::<Vec<_>>().join(" and "));
            }
            text += if town.finished.is_some() { ", finished\n" } else { "\n" };
        }
        // The towns next to each other.
        let pictures: Vec<String> = self.towns.iter().map(ToString::to_string).collect();
        for row in 0..4 {
            let rows: Vec<&str> = pictures.iter().filter_map(|picture| picture.lines().nth(row)).collect();
            text += &format!("    {}\n", rows.join("    "));
        }
        text
    }
    fn action_text(&self, action: u32) -> String {
        let named = |kind: Kind| self.card(kind, self.current).map_or("monument", Card::name);
        match Action::from_number(action) {
            Some(Action::Keep(Some(card))) => format!("keep the {}", card.name()),
            Some(Action::Keep(None)) => "keep a monument".into(),
            Some(Action::Name(resource)) => format!("name {resource:?}"),
            Some(Action::Place { square, cube }) => format!("{cube:?} on square {square}"),
            Some(Action::Store { cube }) => format!("{cube:?} on a Depot"),
            Some(Action::Swap { cube, out, square }) => {
                format!("{cube:?} on a Depot, {out:?} from there to square {square}")
            }
            Some(Action::PlaceOnHomestead { square }) => format!("the cube on the Homestead on square {square}"),
            Some(Action::Build { card, placement, square }) => {
                let squares = card.placements().get(placement as usize).map_or(0, |placement| placement.squares);
                let from = each(squares).map(|i| i.to_string()).collect::<Vec<_>>().join("+");
                format!("{} from {from} on square {square}", card.name())
            }
            Some(Action::Mark(resource)) => format!("choose {resource:?} for it"),
            Some(Action::Watch { kinds }) => {
                let kinds = KINDS.into_iter().filter(|&kind| kinds >> kind as u8 & 1 == 1);
                format!("wait for {}", kinds.map(named).collect::<Vec<_>>().join(", "))
            }
            Some(Action::Put { kind, square }) => format!("put a {} on square {square}", named(kind)),
            Some(Action::Change { square, kind }) => format!("turn square {square} into a {}", named(kind)),
            Some(Action::Pass) => "pass".into(),
            None => format!("no such action: {action}"),
        }
    }
}
