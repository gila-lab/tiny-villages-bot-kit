# Make a bot for Tiny Villages

Tiny Villages is a game of small towns, where everyone builds with the same resources, that you can play against people and bots at
[games.gilalab.dev](https://games.gilalab.dev). Some of
the bots are **community bots**: made by players. This kit is for making your own. You write one Rust function that picks a
move, and the kit turns it into one file that the site can run.

You don't need to know much Rust. The bot you start with already plays whole games by simple rules, and you change it from
there. New to the game? Read [the rules](RULES.md), or
[learn them on a real board](https://games.gilalab.dev/tiny-villages/learn/).

## Start

1. Install Rust with [rustup](https://rustup.rs). The kit installs anything else it needs by itself.
2. On GitHub, press **Use this template** → **Create a new repository**. Choose **Private** if you don't want
   everyone to see your code. Then clone your copy and open a terminal in its folder.
3. See how the bot does:

   ```sh
   cargo arena
   ```

   It plays against the bot as it came with the kit, and against random moves. At first the two are the same, so your bot wins
   exactly its even share.
4. Open [`bot/src/lib.rs`](bot/src/lib.rs) and change something. Try `PLAN` at 4.0 (half-finished patterns count more), then at
   0.5, and run `cargo arena` after each.
5. Give your bot a name in [`bot/bot.json`](bot/bot.json).
6. Build the bot file and check it:

   ```sh
   cargo check-bot
   ```

   This plays a few games with the real file, and says where it is: `out/bot.wasm`.
7. Push your changes. GitHub tests your bot, builds it, and puts the file in your repository's latest **release**. That
   takes a few minutes; the **Actions** tab shows how far it is.
8. Open the [Make a bot](https://games.gilalab.dev/bots/make/) page, press **Connect GitHub**, pick your repository, and play
   against your bot. Is your repository private? [See below](#a-private-repository).

In a hurry? You can load `out/bot.wasm` on that page at any time, without pushing. It stays on your computer.

## Your function

```rust
pub fn choose(game: &State, me: usize, rng: &mut Rng) -> Action
```

The site calls it each time your bot has something to decide. Return one of `game.legal_actions()`.

* `game` is the game as you know it. Everybody's towns are there. The only secret is which monuments the others keep:
  `game.towns[1].monument` is `None` until that player has built it.
* `me` is your seat, so your town is `game.towns[me]`.
* `rng` is for random numbers.

Everyone takes their turn at the same time, so `game` doesn't show what the others do in this round. A turn is several decisions,
and `choose` is called for each: place the cube, then build or pass until you pass. Before that, `choose` is called when you are
the Town Caller, and at the start of a game with monuments.

Some things you can do with a `State`:

```rust
let mut next = game.clone();          // try something out
next.apply(Action::Pass);             // do an action for whoever's turn it is
next.current                          // whose turn it is now
next.phase                            // Keep, Name, Place, Build, … or Over
next.legal_actions()                  // what they can do
game.named                            // the resource of this round
game.cards                            // the building cards of this game, by kind
game.score(me).total()                // my points if the game ended now

let town = &game.towns[me];
town.squares[5]                       // Empty, Cube(Resource::Wood) or Building { kind, .. }
town.empty()                          // these are sets of squares: a bit for each of the 16
town.cubes(Resource::Brick)
town.with(Kind::Homestead)
for square in each(town.empty()) {}   // the squares in a set
Card::Bakehouse.placements()          // every way a pattern fits in a town
```

`cargo doc --open -p villages` shows the rest. Squares go row by row: 0 is the top left, 3 the top right and 15 the bottom right.

### Actions

| In Rust | Action |
|---|---|
| `Keep(Some(card))` | Before a game with monuments: keep this one of your two |
| `Name(resource)` | As the Town Caller, name a resource |
| `Place { square, cube }` | Put the cube on an empty square |
| `Build { card, placement, square }` | Build a card. Its pattern lies as in `card.placements()[placement]`, and the building goes on `square` |
| `Pass` | End your turn |
| `Store { cube }`, `Swap { cube, out, square }` | Put the cube on a Depot, and maybe take another one from there |
| `PlaceOnHomestead { square }` | Put the cube on a Homestead (the Founders Stone) |
| `Mark(resource)` | Choose the resource for a new Foundry or Mint |
| `Watch { kinds }` | Choose what the Watchtower waits for |
| `Put { kind, square }` | Put a building on an empty square (the Grand Academy and the Watchtower) |
| `Change { square, kind }` | Turn a building into another kind (the Builders Hall) |

`action.number()` is its number on the site.

### Cards

There are 53 building cards and 24 monuments, and your bot has to play with any of them. `game.score` knows them all, and
[the rules](RULES.md#the-cards) list them.

## Ideas

* **Look further ahead.** The bot places a cube without thinking of what it will build with it in the same turn.
* **Plan for two buildings at once.** It looks at each pattern by itself, so two plans can want the same square.
* **Name for others too.** They have to place what you name. What is hard for them to use?
* **Know the end.** A town with one empty square left can't build much more, and every cube that stays costs a point.

## Testing

```sh
cargo arena --players 4 --games 5000      # more games, so a smaller margin of error (±)
cargo arena --vs random                  # against another bot
cargo arena --repeat 4m-starter-17-2        # play one game again and see every move
```

If your bot crashes or tries something illegal, the arena stops and tells you how to see that game again.

An older version of your bot is a good opponent. Copy `bot/src/lib.rs` to `tools/arena/src/old.rs`, take the
`gila_bot::export!` line out of the copy, add `mod old;` to `tools/arena/src/lib.rs`, and add this to the list in
[`tools/arena/src/bots.rs`](tools/arena/src/bots.rs):

```rust
Bot { id: "old", choose: crate::old::choose, json: None },
```

Then `cargo arena --vs old` says whether your changes helped.

## Good to know

* **Be quick.** You may take as long as you like for a move, but people are waiting for it. Under a second feels good. After a
  minute they can let one of the site's simplest bots take over.
* **There is no clock.** A bot can't tell the time, so limit the work by counting it. That way
  your bot is equally strong on a slow phone.
* **You may be restarted at any time.** Remembering things between moves is fine if it only makes your bot faster. It has to
  play just as well when it starts in the middle of a game.
* **Take all randomness from `rng`.** The site gives it a new seed for every move.
* **A crash or an illegal action** hands the rest of the game to one of the site's simplest bots, and the game doesn't count for ratings.
* **Other crates are fine** as long as they want nothing from outside: no clock, files, network, threads, or random numbers
  from the system. `cargo check-bot` tells you when one does.
* The bot file can be up to 8 MB.
* **Your bot gets 256 MB of memory.** If it asks for more, it doesn't get it and usually crashes, and one of the site's simplest bots takes over.

## bot.json

| Field | What it is |
|---|---|
| `api` | Always 1 |
| `game` | Always `"tiny-villages"` |
| `name` | 2 to 16 characters: letters, digits, spaces, apostrophes, dots and hyphens. No two bots have the same name, and you can't change it later |
| `about` | A line about your bot, up to 140 characters |
| `supports.players` | The table sizes it plays at, some of `[2, 3, 4, 5, 6]` |
| `supports.monuments` | `[false]` for only without monuments, `[true]` for only with them, `[false, true]` for both |

You can start with one table size and add more later.

## Putting it on the site

All of this is on the [Make a bot](https://games.gilalab.dev/bots/make/) page.

1. **Load it.** Connect GitHub and pick your repository from the list. The site fetches the bot from its latest release.
2. **Try it.** Play some games, or watch it play.
3. **Rate it.** The page plays your bot against the site's own bots, in your browser, until its rating is settled. This can take
   hours if your bot thinks for long. Until it is settled, games against your bot don't change anyone's rating.
4. **Submit it.** You can add a picture. A person looks at every new bot before others can play it. Then people find it under
   **Community bots**, with your name and a link to your repository if that is public.

**To update your bot,** push to your main branch and wait for GitHub to build it. Then press **Refresh from GitHub** next to
your bot on the same page. The new version is live at once. The name stays, and the rating is unsettled until you rate the
bot again.

You can change the bot's description, picture and repository there at any time, without a new version.

### When the site can't find your bot

* **No release yet.** Open the **Actions** tab. If the last run is red, open it to see what failed. If there are no runs, press
  the button there that turns Actions on. A release only comes from your main branch.
* **It gets an old version.** A build that fails makes no release, so the one before stays the latest. The **Actions** tab again.
* **Your copy is older than this workflow.** Copy [`.github/workflows/check.yml`](.github/workflows/check.yml) from the kit
  into it.

## A private repository

Every bot on the site has a GitHub repository that you can push to, and yours can be private. On the
[Make a bot](https://games.gilalab.dev/bots/make/) page, connect GitHub and add the site's app to that repository. It can read
the repositories you pick and no others, and it can't change anything. The site then fetches your bot from the latest release, as
it does from a public repository.

**The site's admins can see the code of a bot you submit, also in a private repository.** If you want to publish a bot without
that, [contact us](https://games.gilalab.dev/feedback/) directly.

Also good to know:

* Only you and the site's admins can see the address of a private repository. If a public one turns private, the site takes its
  link away.
* The site sends the compiled file to the browser of anyone who plays your bot. They could copy it and run it elsewhere.
* To take the access away, press **Disconnect** on that page, and remove the app in your GitHub settings under **Applications**.
  Your bot stays on the site, but gets no new versions from there.
* A fork of a public repository is always public. Use **Use this template** to make your copy, not **Fork**.

## What's in here

| Folder | What it is |
|---|---|
| `bot/` | Your bot. The only folder you need to change |
| `villages/` | The rules and the cards |
| `gila-bot/` | What turns a bot into a file for the site |
| `tools/` | `cargo arena` and `cargo check-bot` |

On every push, [a workflow](.github/workflows/check.yml) tests your bot and builds the file. On your main branch it also makes
a release, named after the commit it was built from.

The kit is under the [MIT licence](LICENSE): do what you like with it.
