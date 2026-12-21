# Rug Radar Arena

Play the market. Keep your wallet.

Rug Radar Arena is a real-time, safety-first trading game built for Solana Blitz v11, theme Play the Market: Entertainment Finance. Ten rounds, live ticking tokens, five safety signals per token, and seconds to decide: buy the legit launch, skip the noise, or flag the rug and collect the bounty. Chain combos for score multipliers, rip badge packs for collectibles and power-ups, survive two boss rounds, and climb the arena leaderboard against five rival traders. Paper money only, real lessons, zero setup.

Play it: https://sarahhhbuilds.github.io/rug-radar-arena

New in v6 (2026-12-18): badge pack draws are seeded by the live Ephemeral Rollup slot and oracle price at rip time. The reveal shows the pack seed, region, slot and SOL price, and every draw is recorded in the run receipt hash, so a draw can be replayed and checked. This is a checkable seed, not a VRF claim: the production path is a MagicBlock VRF callback, and the proof panel verifies the VRF program and queue on devnet.

New in v5 (2026-12-17): a "verify in 30 seconds" card on the menu walks a judge through the live oracle pulse, the onchain devnet match proof and the demo video without hunting. The final screen now issues a run receipt: arena code, every call, score, streak, correct calls and badges, sealed with a SHA-256 hash in the same fields the devnet program records per match, ready to copy and share with the challenge link. Also fixed Freeze so using it consumes the power-up.

New in v4 (2026-12-16): a fifth safety signal, wallet exposure, asks what each trade reveals about you. Flagging a rug with red wallet exposure pays a +10% Ghost bonus and earns the Ghost Wallet badge, tying the lesson to Private Ephemeral Rollups, which hide versus calls until reveal. Safety has two sides: avoid the trap, and avoid exposing your own money trail.

New in v3 (2026-12-15): a Live Market Pulse bar reads real SOL/USD from the MagicBlock Price Oracle inside an Ephemeral Rollup every five seconds. The live regime steers the game: risk-on pays +15% on correct buys, risk-off pays +15% bounty on correct rug flags, token charts drift with live SOL momentum, and the token deck is seeded from live ER slot state. Read-only, no wallet, no signing.

## The loop in ten seconds

1. A token drops with a live chart and five signals: mint authority, liquidity lock, holder concentration, fee stack, and wallet exposure.
2. The countdown ring burns down. Buy, skip, or flag before it hits zero.
3. Correct calls stack a combo multiplier up to x5 and pay speed bonuses. Wrong buys cost paper balance and a life.
4. Every three correct calls earns a badge pack, drawn from a seed taken from live ER slot and oracle price and shown on the reveal. Rip it open for a collectible safety badge or a power-up.
5. Rounds 5 and 10 are boss rounds: trickier signals, double points, red alert arena.
6. Final screen ranks you against the rival leaderboard with a shareable score.

Power-ups: Shield blocks one rug loss, Scanner highlights the weakest signal, Freeze adds four seconds. Keys: B buy, S skip, F flag, 1, 2, 3 power-ups, Enter for next round.

## Why it fits Entertainment Finance

- Trade: buy, skip, or flag live ticking tokens against the clock, with combo multipliers and speed bonuses.
- Collect: seven safety badges with rarity energy, earned by skill and ripped from packs, designed as onchain collectibles.
- Compete: live rival leaderboard that moves every round, boss rounds, streaks, a shareable final rank, and an arena code seeded from live ER state so friends can face the exact same deck through a challenge link.
- Own: badges, score, and season results are designed to settle to Solana so players own their achievements.
- Learn: every round teaches one real wallet-safety check, including mint address identity, liquidity locks, holder concentration, sell taxes, impersonation tokens, blind signatures, Ponzi math, and wallet exposure.

The v10 winners showed the bar: an instantly legible market loop, pack-ripping collectibles, and MagicBlock primitives that feel necessary. Rug Radar Arena combines all three: trade against the clock, rip packs, and verify the stack live.

## Run the demo

Open `index.html` in any browser. No build step, no dependencies. The Live Market Pulse and the optional proof panel talk to MagicBlock devnet ER and RPC endpoints, read-only. If the oracle is unreachable, the paper arena still plays.

Optional local server:

```bash
cd blitz-v11
python3 -m http.server 8000
# open http://localhost:8000
```

## MagicBlock integration, honestly

What runs today in the live demo:

- Paper-mode arena, fully playable in seconds, no wallet needed.
- Live Market Pulse: SOL/USD read from the MagicBlock Price Oracle feed account inside an Ephemeral Rollup (Asia, EU, US fallback, refreshed every five seconds). Feed accounts are delegated and only update inside the ER, so the game reads them there and verifies the oracle program owner before trusting the price. The regime, chart drift, market bonus, and deck seed all come from this live ER state.
- A MagicBlock devnet proof panel: one click checks Solana devnet through the MagicBlock RPC, measures round-trip latency to the Asia, EU, and US Ephemeral Rollup endpoints, and verifies the VRF program and oracle queue accounts live on devnet, with explorer links.
- Optional wallet connect that reads your devnet balance. Read-only, nothing signed or spent.

Deployed on devnet, with a full match proof:

VRF is a request-and-callback system, and Ephemeral Rollup delegation needs a program that owns game state, so that program ships in this repo under `program/` and is now deployed on devnet: a minimal Anchor program with `initialize_player`, `delegate`, `request_draw` (VRF), `consume_draw` (VRF callback), `record_call`, and `commit_and_undelegate`.
Onchain match proof, run 2026-12-17 on Solana devnet: the Anchor program is deployed at [`3Ue3WgWh2p5VRY5Wb3EJFSHVpfCndw32xWcuEcgYTi6y`](https://explorer.solana.com/address/3Ue3WgWh2p5VRY5Wb3EJFSHVpfCndw32xWcuEcgYTi6y?cluster=devnet). A full match ran end to end: initialize_player on the base layer, delegate to the MagicBlock Asia Ephemeral Rollup validator, ten record_call rounds inside the rollup with scoring computed in-program, then commit_and_undelegate back to Solana. Final committed state: score 760, 3 correct calls, 1 badge, round 10. Delegate transaction: https://explorer.solana.com/tx/JP5LYA2GKpYd7SBCKCJTgLaxiiNFk9fUmVQbXkGaJj3VxP6PEvteJwVA1qJkJcc5N4vpaBaNc1stNaSAGqrn8Mm?cluster=devnet . Player account with the committed result: https://explorer.solana.com/address/CbBZNQbdf1F8FyfXQ8dgeejq9bLpBa7PotJzTxVv6vQA?cluster=devnet . Full transaction list in `proof.json`. Honest note: the devnet deployment currently sits on a free 0tx.io/draft lease through 2026-12-31, which fronts the devnet rent and holds upgrade authority during the lease; the program source in `program/` is ours and redeployable under our own authority.


| Game mechanic | MagicBlock primitive | Why |
|---|---|---|
| Live SOL/USD regime, chart drift, market bonus, deck seed | Price Oracle inside an Ephemeral Rollup | Real market state that only updates inside the ER, steering gameplay today |
| Round state, timer, actions, scoring | Ephemeral Rollups | Zero-fee, real-time transactions per call, committed back to Solana at round end |
| Token draw order and pack drops | VRF | Provably fair randomness players can verify, no rigged decks |
| Versus mode hidden calls | Private Ephemeral Rollups | Compete without revealing positions until the reveal phase |
| Session play without wallet popups | Session keys | One approval, then fast rounds inside the rollup |
| Badges and season results | Solana accounts settled from the rollup | Collectibles players actually own |
| Round starts and season resets | Automation | Trustless cranks, no central server |

Key devnet addresses used by the proof panel:

- Price Oracle program: `PriCems5tHihc6UDXDjzjeawomAwBduWMGAi8ZUjppd`, SOL/USD feed: `ENYwebBThHzmzwPLAQvCucUTsjyfBSZdD9ViXksS4jPu` (read inside the ER, price at byte offset 73, exponent -8)
- VRF program: `Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz`
- VRF oracle queue: `Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh`
- Delegation program: `DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh`
- Session keys program: `KeyspM2ssCJbqUhQ4k7sveSiY4WjnYsrXkC8oDbwde5`
- ER endpoints: `devnet-as.magicblock.app`, `devnet-eu.magicblock.app`, `devnet-us.magicblock.app`

## Roadmap

- Wire wallet rounds in the browser UI through the deployed devnet program, show delegation status and VRF signatures in the UI, and redeploy under our own upgrade authority after the devnet lease.
- Versus mode: same VRF seed for both players, hidden calls via Private Ephemeral Rollups, reveal and settle onchain.
- Daily arena: one shared seed per day, global leaderboard, streak seasons.
- Real signal mode: pull live mint, liquidity, and holder data for real tokens and practice reading them with paper balance.
- Creator packs: communities publish their own token scenario packs and badge sets.
- Vietnamese and English content packs for onboarding new Solana users safely.

## Team

Sarahhh Builds (@SarahhhBuilds), building in public from zero on Solana: research, content, design, data, and small automation tools. Proof of work: https://github.com/SarahhhBuilds/sarahhh-builds-proof-of-work

All token names, prices, signals, and rivals are fictional teaching scenarios. Nothing here is financial advice or a real asset.
