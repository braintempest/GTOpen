# Squid Game in the Preflop Lab

Squid Game poker: the winner of each hand takes a squid token, up to a
maximum per player (1 in plain squid, more in semi-progressive games). When
every player but one holds a token, the player without one pays each other
player the penalty (usually 2 bb) per token that player holds. A hand
therefore moves money that is settled later, and who wins it matters beyond
the pot.

## What the engine does

`PreflopConfig.squid` (`crates/solver/src/preflop/squid.rs`) holds either
`rules` (`penalty`, `max_tokens`, `tokens` per seat) or a hand-made `bonus`
matrix. `bonus[w][s]` is the bb seat `s` gains (negative: loses) when seat
`w` wins the hand. With `rules` the matrix is worked out when the game is
built: each seat's expected settlement of the round from the token state,
assuming every later hand is won by a uniformly random player (a small
Markov chain over the sorted token counts), and `bonus[w][s]` is how far
seat `s`'s expectation moves when `w` takes a token now. Every row sums to
zero.

At every terminal the bonus is added on top of the chip result, never raked:

- A fold-out pays `bonus[winner][s]` exactly.
- A showdown or flop leaf takes the traverser's share of the pot (the
  continuation model's value, rake off) as its chance of winning the hand,
  pays `share * bonus[p][p]`, and splits the rest evenly over the other live
  seats' rows. That is a rough model, fine for a study tool, not exact.

It works with rake, any number of seats, blockers and learned flop values. It
is refused with ICM payouts, and the GPU engine declines it (CPU only).
Saves use `GTOPREFLOPB` (v11) so older binaries refuse them.

Tests: `cargo test --release -p solver --lib squid`, `node tools/test_preflop_squid.mjs`.

## Not modelled

- Chopped pots (who gets the token).
- Future hands being won by stronger players or positions more often.
- The squid round's state carrying across the hands of one session: set the
  tokens for the spot you want to study.
