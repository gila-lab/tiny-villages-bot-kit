//! The resources, the cards and their patterns.

use crate::Squares;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Resource {
    Wood,
    Wheat,
    Brick,
    Glass,
    Stone,
}

pub const RESOURCES: [Resource; 5] =
    [Resource::Wood, Resource::Wheat, Resource::Brick, Resource::Glass, Resource::Stone];

/// Every game has one card of each kind, and with monuments everyone has a monument of their own.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    /// Always the card Homestead.
    Homestead,
    /// Feeds Homesteads.
    Food,
    Craft,
    Gathering,
    Rest,
    Shop,
    Workshop,
    Monument,
}

pub const KINDS: [Kind; 8] =
    [Kind::Homestead, Kind::Food, Kind::Craft, Kind::Gathering, Kind::Rest, Kind::Shop, Kind::Workshop, Kind::Monument];

/// Each line is a card: its number on the site, its name, its kind and its pattern. A pattern's rows go from top to bottom, and
/// its letters are Wood, wHeat, Brick, Glass and Stone.
macro_rules! cards {
    ($($number:literal $card:ident $name:literal $kind:ident $pattern:literal,)*) => {
        /// What can be built. `RULES.md` says what each card does.
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        #[repr(u8)]
        pub enum Card {
            $($card = $number,)*
        }

        /// Every card. Its place here is its number.
        pub const CARDS: [Card; 77] = [$(Card::$card,)*];

        impl Card {
            pub fn name(self) -> &'static str {
                match self { $(Card::$card => $name,)* }
            }
            pub fn kind(self) -> Kind {
                match self { $(Card::$card => Kind::$kind,)* }
            }
            /// The rows of the pattern with "/" between them: W is wood, H wheat, B brick, G glass and S stone.
            pub fn pattern(self) -> &'static str {
                match self { $(Card::$card => $pattern,)* }
            }
        }
    };
}

cards! {
    0 Homestead "Homestead" Homestead ".H/BG",
    1 Grainfield "Grainfield" Food "HH/WW",
    2 Silo "Silo" Food "HH/WB",
    3 Glasshouse "Glasshouse" Food "HG/WW",
    4 Grove "Grove" Food "SH/HW",
    5 Cistern "Cistern" Craft "WS",
    6 Spring "Spring" Craft "WS",
    7 Watermill "Watermill" Craft "WS",
    8 Toolhouse "Toolhouse" Craft "WS",
    9 Shrine "Shrine" Gathering "..G/SGS",
    10 Priory "Priory" Gathering "..G/BSS",
    11 Arcade "Arcade" Gathering "..G/WBS",
    12 Sanctuary "Sanctuary" Gathering "..G/BBS",
    13 Alehouse "Alehouse" Rest "BBG",
    14 Hostel "Hostel" Rest "SSG",
    15 Meadhall "Meadhall" Rest "WWG",
    16 Waystation "Waystation" Rest "HSG",
    17 Playhouse "Playhouse" Shop ".S./WGW",
    18 Bakehouse "Bakehouse" Shop ".H./BGB",
    19 Bazaar "Bazaar" Shop ".W./SGS",
    20 Weaver "Weaver" Shop ".H./SGS",
    21 Foundry "Foundry" Workshop "W.../BSSB",
    22 Mint "Mint" Workshop "HH./WGB",
    23 Exchange "Exchange" Workshop "SW./SWB",
    24 Depot "Depot" Workshop "HWH/B.B",
    25 BuildersHall "Builders Hall" Monument "..G/.HS/WB.",
    26 GreatArchive "Great Archive" Monument "HH/BG",
    27 Bastion "Bastion" Monument "H..S/WGGB",
    28 GrandSpire "Grand Spire" Monument ".H/SG",
    29 IronCitadel "Iron Citadel" Monument "H.B/SWS",
    30 SunVault "Sun Vault" Monument "WW/BS",
    31 GrandAcademy "Grand Academy" Monument ".B./SGS",
    32 HighKeep "High Keep" Monument "HG/BW",
    33 SunObelisk "Sun Obelisk" Monument "H../BGB",
    34 Watchtower "Watchtower" Monument "W.../BGHH/S...",
    35 ElderGrove "Elder Grove" Monument "BHS/WGW",
    36 TownForum "Town Forum" Monument "..H./BBSW",
    37 SkyBaths "Sky Baths" Monument ".H./SGW/B.B",
    38 FoundersStone "Founders Stone" Monument "WSSG/H...",
    39 StarSpire "Star Spire" Monument "GG/WH",
    40 Orchard "Orchard" Food "HW/WS",
    41 Meadow "Meadow" Food "HG/WB",
    42 Butcher "Butcher" Craft "WSG",
    43 Cooperage "Cooperage" Craft "WW/BG",
    44 Bathhouse "Bathhouse" Gathering "SG/BW",
    45 CisternYard "Cistern Yard" Gathering "SSG",
    46 Belfry "Belfry" Rest "SG/BH",
    47 Vestry "Vestry" Rest "WGS",
    48 Lodge "Lodge" Shop "WBH",
    49 Taproom "Taproom" Shop "HSG",
    50 CountingHouse "Counting House" Workshop "HHS/G..",
    51 Apothecary "Apothecary" Workshop "GBH",
    52 GildedPagoda "Gilded Pagoda" Monument "WHB/GS.",
    53 StoneSanctuary "Stone Sanctuary" Monument "SS/WG",
    54 BellFoundry "Bell Foundry" Monument "BSG/WH.",
    55 Windmill "Windmill" Food "HW/SW",
    56 Allotment "Allotment" Food "HWB",
    57 Tannery "Tannery" Craft "WBS",
    58 Joinery "Joinery" Craft "WS/SW",
    59 Hermitage "Hermitage" Gathering "SGS",
    60 Minster "Minster" Gathering "BSG/SB.",
    61 ParishSchool "Parish School" Rest "BG/HW",
    62 Chantry "Chantry" Rest "GBS",
    63 Teahouse "Teahouse" Shop "HWG",
    64 CoachingInn "Coaching Inn" Shop "WH/BB",
    65 GeneralStore "General Store" Workshop "WS/BG",
    66 GranaryExchange "Granary Exchange" Workshop "HB/SW",
    67 OldManor "Old Manor" Monument "WBW/SG.",
    68 Larkstone "Larkstone" Monument "SG/SH",
    69 GreatArboretum "Great Arboretum" Monument "WG/HW",
    70 OldClockTower "Old Clock Tower" Monument "SGS/BB.",
    71 BramblePatch "Bramble Patch" Food "HWH",
    72 VillageFountain "Village Fountain" Craft "S./WS",
    73 VillageGallery "Village Gallery" Gathering "SG/BS",
    74 VillageEmporium "Village Emporium" Workshop "WBG",
    75 CrescentObelisk "Crescent Obelisk" Monument "GS/SG",
    76 TheGreatColossus "The Great Colossus" Monument "SSS/BWB",
}

impl Card {
    /// The card's number on the site.
    pub fn number(self) -> u32 {
        self as u32
    }
    pub fn from_number(number: u32) -> Option<Card> {
        CARDS.get(number as usize).copied()
    }
    /// The cards of a kind.
    pub fn of(kind: Kind) -> impl Iterator<Item = Card> {
        CARDS.into_iter().filter(move |card| card.kind() == kind)
    }
    /// Whether its pattern has wood in it.
    pub fn needs_wood(self) -> bool {
        self.pattern().contains('W')
    }
    /// Every way its pattern fits in a town: turned, mirrored and moved.
    pub fn placements(self) -> &'static [Placement] {
        static ALL: OnceLock<Vec<Vec<Placement>>> = OnceLock::new();
        &ALL.get_or_init(|| CARDS.map(find_placements).to_vec())[self as usize]
    }
}

/// One way to lay a pattern on a town.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placement {
    /// All the squares it covers.
    pub squares: Squares,
    /// The ones that need each resource.
    pub needs: [Squares; 5],
}

fn find_placements(card: Card) -> Vec<Placement> {
    let mut cubes = Vec::new();
    for (row, line) in card.pattern().split('/').enumerate() {
        for (column, letter) in line.chars().enumerate() {
            if let Some(resource) = "WHBGS".find(letter) {
                cubes.push((row as i32, column as i32, resource));
            }
        }
    }
    // The order matters: an action says which placement it is by its place in this list.
    let mut turned: Vec<Vec<(i32, i32, usize)>> = Vec::new();
    for mirror in [1, -1] {
        for quarter in 0..4 {
            let turn = |&(row, column, resource): &(i32, i32, usize)| {
                let (mut row, mut column) = (row, column * mirror);
                for _ in 0..quarter {
                    (row, column) = (column, -row);
                }
                (row, column, resource)
            };
            let mut shape: Vec<_> = cubes.iter().map(turn).collect();
            let top = shape.iter().map(|cube| cube.0).min().unwrap_or(0);
            let left = shape.iter().map(|cube| cube.1).min().unwrap_or(0);
            shape.iter_mut().for_each(|cube| (cube.0, cube.1) = (cube.0 - top, cube.1 - left));
            shape.sort();
            if !turned.contains(&shape) {
                turned.push(shape);
            }
        }
    }
    let mut placements = Vec::new();
    for shape in turned {
        for down in 0..4 {
            for right in 0..4 {
                if shape.iter().any(|cube| cube.0 + down > 3 || cube.1 + right > 3) {
                    continue;
                }
                let mut placement = Placement { squares: 0, needs: [0; 5] };
                for &(row, column, resource) in &shape {
                    let square = 1 << ((row + down) * 4 + column + right);
                    placement.squares |= square;
                    placement.needs[resource] |= square;
                }
                if !placements.contains(&placement) {
                    placements.push(placement);
                }
            }
        }
    }
    placements
}
