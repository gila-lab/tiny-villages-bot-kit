//! One player's town.

use crate::{Card, KINDS, Kind, RESOURCES, Resource};

/// A set of squares: bit 0 is the top left square, bit 3 the top right, and bit 15 the bottom right.
pub type Squares = u16;

/// The squares in a set.
pub fn each(squares: Squares) -> impl Iterator<Item = usize> + Clone {
    (0..16).filter(move |&square| squares >> square & 1 == 1)
}

/// What is on a square.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Square {
    Empty,
    Cube(Resource),
    Building {
        kind: Kind,
        /// The cube that marks a Foundry or Mint, or that the Founders Stone put on a Homestead.
        cube: Option<Resource>,
    },
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Town {
    /// Row by row, from the top left.
    pub squares: [Square; 16],
    /// How many cubes of each resource are stored on the Depots, all together.
    pub stored: [u8; 5],
    /// The monument this player keeps. `None` without monuments, and when it is someone else's and not built yet.
    pub monument: Option<Card>,
    pub monument_built: bool,
    /// The kinds that the Watchtower still waits for: bit 0 is the Homestead.
    pub watching: u8,
    /// What the Elder Grove is worth. That is settled when it is built.
    pub grove: u8,
    /// The round in which this town was finished.
    pub finished: Option<u8>,
    /// How often this player was the Town Caller.
    pub called: u8,
}

impl Default for Town {
    fn default() -> Town {
        Town {
            squares: [Square::Empty; 16],
            stored: [0; 5],
            monument: None,
            monument_built: false,
            watching: 0,
            grove: 0,
            finished: None,
            called: 0,
        }
    }
}

impl Town {
    fn find(&self, test: impl Fn(Square) -> bool) -> Squares {
        (0..16).filter(|&i| test(self.squares[i])).fold(0, |set, i| set | 1 << i)
    }
    pub fn empty(&self) -> Squares {
        self.find(|square| square == Square::Empty)
    }
    /// The squares with a cube of this resource.
    pub fn cubes(&self, resource: Resource) -> Squares {
        self.find(|square| square == Square::Cube(resource))
    }
    /// The squares with any building.
    pub fn buildings(&self) -> Squares {
        self.find(|square| matches!(square, Square::Building { .. }))
    }
    /// The squares with a building of this kind.
    pub fn with(&self, kind: Kind) -> Squares {
        self.find(|square| matches!(square, Square::Building { kind: k, .. } if k == kind))
    }
    pub fn kind_at(&self, square: usize) -> Option<Kind> {
        match self.squares[square] {
            Square::Building { kind, .. } => Some(kind),
            _ => None,
        }
    }
    pub fn has_built(&self, monument: Card) -> bool {
        self.monument_built && self.monument == Some(monument)
    }
    /// The Workshops marked with this resource: a Foundry or a Mint.
    pub fn marked(&self, resource: Resource) -> Squares {
        self.find(|square| square == Square::Building { kind: Kind::Workshop, cube: Some(resource) })
    }
    /// How many cubes are stored on the Depots.
    pub fn all_stored(&self) -> u8 {
        self.stored.iter().sum()
    }
    /// How many Homesteads are in a set of squares. The Bastion counts as two.
    pub fn homesteads(&self, squares: Squares) -> u8 {
        let bastion = if self.has_built(Card::Bastion) { self.with(Kind::Monument) } else { 0 };
        ((self.with(Kind::Homestead) & squares).count_ones() + 2 * (bastion & squares).count_ones()) as u8
    }

    pub(crate) fn put(&mut self, square: usize, kind: Kind) {
        self.squares[square] = Square::Building { kind, cube: None };
    }
    /// Whether all five resources are on Mints, if those are the Workshops.
    pub(crate) fn all_marked(&self) -> bool {
        RESOURCES.iter().all(|&resource| self.marked(resource) != 0)
    }
}

/// The town as four lines of text. Cubes are small letters, as in the patterns; buildings are the first letters of their kinds.
impl std::fmt::Display for Town {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for row in self.squares.chunks(4) {
            let text = row.iter().map(|square| match square {
                Square::Empty => " .".into(),
                Square::Cube(resource) => format!(" {}", ['w', 'h', 'b', 'g', 's'][*resource as usize]),
                Square::Building { kind, .. } => {
                    ["Ho", "Fo", "Cr", "Ga", "Re", "Sh", "Wo", "Mo"][*kind as usize].into()
                }
            });
            writeln!(f, "{}", text.collect::<Vec<String>>().join(" "))?;
        }
        Ok(())
    }
}

/// All the squares on the edge, the four corners and the four in the middle.
pub const EDGE: Squares = 0xf99f;
pub const CORNERS: Squares = 0x9009;
pub const MIDDLE: Squares = 0x0660;

pub fn row(square: usize) -> Squares {
    0xf << (square / 4 * 4)
}
pub fn column(square: usize) -> Squares {
    0x1111 << (square % 4)
}
/// The row and the column of a square, with the square itself.
pub fn lines(square: usize) -> Squares {
    row(square) | column(square)
}
/// The squares that share a side with any of these. Some of them can be among these themselves.
fn beside_any(squares: Squares) -> Squares {
    (squares & !0x1111) >> 1 | (squares & !0x8888) << 1 | squares >> 4 | squares << 4
}
/// The squares that share a side with this one.
pub fn beside(square: usize) -> Squares {
    beside_any(1 << square)
}
/// The squares that share a side or a corner with this one.
pub fn around(square: usize) -> Squares {
    let three = 1 << square | beside(square) & row(square);
    (three | three >> 4 | three << 4) & !(1 << square)
}
/// The squares up to two steps away: up, down, left or right.
pub fn two_steps(square: usize) -> Squares {
    (beside(square) | beside_any(beside(square))) & !(1 << square)
}
/// The quarter of the town that a square is in.
pub fn quarter(square: usize) -> Squares {
    0x33 << (square / 8 * 8 + square % 4 / 2 * 2)
}
/// The groups of squares that hang together by their sides.
pub fn groups(squares: Squares) -> Vec<Squares> {
    let (mut left, mut groups) = (squares, Vec::new());
    while left != 0 {
        let mut group = left & left.wrapping_neg();
        loop {
            let more = group | beside_any(group) & squares;
            if more == group {
                break;
            }
            group = more;
        }
        left &= !group;
        groups.push(group);
    }
    groups
}

/// The kinds in a set of kinds: bit 0 is the Homestead.
pub fn each_kind(kinds: u8) -> impl Iterator<Item = Kind> {
    KINDS.into_iter().filter(move |&kind| kinds >> kind as u8 & 1 == 1)
}
