# Rug Radar Arena

Play the market. Keep your wallet.

Rug Radar Arena is a real-time, safety-first trading game built for Solana Blitz v11, theme Play the Market: Entertainment Finance. Players get 1,000 paper USDC and eight trending tokens. Each token ticks live on a chart and shows four safety signals: mint authority, liquidity lock, holder concentration, and the fee stack. In 12 seconds per round the player must buy, skip, or flag the token as a rug. Correct calls earn points, flagging real rugs pays a bounty, and good play collects safety badges. No real money, no wallet, and no deposits are needed to play.

## Why it fits Entertainment Finance

- Trade: buy, skip, or flag live ticking tokens against the clock.
- Collect: six safety badges earned by skill, designed as collectibles.
- Compete: score, streaks, paper balance, and a shareable final result. Versus mode with the same token seed is the natural next step.
- Own: badges and results are designed to become onchain collectibles in the production version.
- Learn: every round teaches one real wallet-safety check, including mint address identity, liquidity locks, holder concentration, sell taxes, impersonation tokens, blind signatures, and Ponzi math.

## Run the demo

Open `index.html` in any browser. No build step, no dependencies, no network calls.

Optional local server:

```bash
cd blitz-v11
python3 -m http.server 8000
# open http://localhost:8000
```

Keyboard: B to buy, S to skip, F to flag.

## What is in this MVP

- Eight hand-written token scenarios, four legit and four traps, shuffled every run.
- Live ticking prices with a canvas chart and per-round percentage move.
- Four readable safety signals per token with green, amber, and red states.
- 12 second decision timer per round, timeout counts as a skip.
- Paper balance, score, streak, round log with a lesson after every call.
- Six collectible safety badges.
- Responsive layout, works on mobile and desktop.

All token names, prices, and signals are fictional teaching scenarios. Nothing here is financial advice or a real asset.

## Production architecture with MagicBlock

The MVP is deliberately a static browser game so judges can play it in seconds. Each mechanic maps to the MagicBlock stack for the onchain version:

| Game mechanic | MagicBlock primitive | Why |
|---|---|---|
| Round state, timer, live price ticks, player actions | Ephemeral Rollups | Real-time, zero-fee transactions for every buy, skip, and flag, with state committed back to Solana at round end |
| Token draw order and badge drops | VRF | Provably fair randomness that players can verify, so nobody can claim the deck was rigged |
| Versus mode hidden hands and private positions | Private Ephemeral Rollups | Players compete without revealing their calls until the reveal phase |
| Badge collectibles and season results | Solana accounts settled from the rollup | Badges become assets players actually own and can display anywhere |
| Scheduled round starts and season resets | Automation | Trustless cranks for round transitions without a central server |

Planned onchain flow:

1. Player joins a season and delegates a player account to an Ephemeral Rollup.
2. VRF draws the eight token scenarios and their order.
3. Each round runs inside the rollup: price ticks, actions, and scoring are zero-fee transactions.
4. At season end, final balance, score, and earned badges commit to Solana base layer.
5. Badges mint as collectibles tied to the player wallet.

## Roadmap

- Versus mode: same VRF seed for both players, hidden calls via Private Ephemeral Rollups, reveal and settle onchain.
- Daily arena: one shared seed per day, global leaderboard, streak seasons.
- Real signal mode: pull live mint, liquidity, and holder data for real tokens and let players practice reading them with paper balance.
- Creator packs: communities publish their own token scenario packs and badge sets.
- Vietnamese and English content packs for onboarding new Solana users safely.

## Team

Sarahhh Builds (@SarahhhBuilds), building in public from zero on Solana: research, content, design, data, and small automation tools. Proof of work: https://github.com/SarahhhBuilds/sarahhh-builds-proof-of-work
