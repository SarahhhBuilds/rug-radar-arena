# Solana Blitz v11 submission draft: Rug Radar Arena

## Title

Rug Radar Arena: Play the Market, Keep Your Wallet

## One-line description

A real-time safety-first trading arena steered by live SOL/USD from the MagicBlock Price Oracle inside an Ephemeral Rollup: ten rounds of ticking tokens, combo multipliers, badge packs to rip, boss rounds, and a rival leaderboard, teaching the checks that protect real wallets.

## Description for the submission form

Rug Radar Arena turns wallet safety into Entertainment Finance. Players start with 1,000 paper USDC and three lives. Ten tokens trend one by one with live ticking charts and five safety signals: mint authority, liquidity lock, holder concentration, the fee stack, and wallet exposure, which asks what the trade reveals about you. Flagging a rug with red wallet exposure pays a +10% Ghost bonus and earns the Ghost Wallet badge. A countdown ring burns down while the player buys, skips, or flags the token as a rug. Correct calls stack a combo multiplier up to x5 with speed bonuses. Buying a trap costs paper balance and a life. Every three correct calls earns a badge pack to rip open for collectible safety badges and power-ups: Shield, Scanner, and Freeze, with the draw seeded by the live Ephemeral Rollup slot and oracle price at rip time, shown on the reveal and sealed in the run receipt. Rounds 5 and 10 are boss rounds with trickier signals and double points. A live rival leaderboard moves every round, and the final screen ranks the player with a shareable score and a run receipt: arena code, every call, and a SHA-256 hash over the same fields the devnet program records per match, so a shared score can be checked instead of trusted. Every round ends with one real lesson: verify the mint address, check liquidity locks, watch holder concentration, read the sell tax, never sign blind, run from guaranteed returns, and keep your main wallet quiet, because a fresh wallet reveals less.

The demo runs in any browser with zero setup: no wallet, no deposits, no real money. That is the point. New Solana users can feel the speed and pressure of the market and build real safety instincts before real funds are at risk.

Eligibility and judging fit: the Ephemeral Rollup integration is live in the demo today, not only planned. Creativity: wallet-safety checks become a combo, pack-ripping, boss-round arena with a fifth wallet-exposure signal. Technical depth: live oracle state inside an ER steers bonuses, chart drift, deck seed, shareable arena codes, and checkable badge pack draws, with the Anchor delegation and VRF program in the repo. Solana showcase: zero-setup onboarding that teaches new Solana users to keep their wallets before real funds are at risk.

MagicBlock integration, stated honestly: the live demo already runs on MagicBlock state. A Live Market Pulse reads real SOL/USD from the MagicBlock Price Oracle inside an Ephemeral Rollup every five seconds, verifies the oracle owner, and steers gameplay: risk-on pays +15% on correct buys, risk-off pays +15% bounty on correct rug flags, charts drift with live SOL momentum, the deck seeds from live ER slot state, and that seed becomes a shareable arena code so friends face the same deck. Badge pack draws are seeded the same way from the live ER slot and oracle price at rip time, displayed on the reveal and recorded in the run receipt hash: a checkable draw today, with a MagicBlock VRF callback as the production path. The demo also includes a devnet proof panel that checks Solana devnet through the MagicBlock RPC, measures Ephemeral Rollup endpoint latency across Asia, EU, and US, and verifies the VRF program and oracle queue on devnet with explorer links, plus optional read-only wallet connect. Because VRF callbacks and rollup delegation require a deployed program that owns game state, we deployed that program on Solana devnet at 3Ue3WgWh2p5VRY5Wb3EJFSHVpfCndw32xWcuEcgYTi6y (explorer: https://explorer.solana.com/address/3Ue3WgWh2p5VRY5Wb3EJFSHVpfCndw32xWcuEcgYTi6y?cluster=devnet). On 2026-12-17 a full match ran end to end: initialize on the base layer, delegate to the MagicBlock Asia Ephemeral Rollup validator, ten record_call rounds inside the rollup with scoring computed in-program, then commit_and_undelegate back to Solana, final state score 760, 3 correct, 1 badge, round 10. Delegate tx: https://explorer.solana.com/tx/JP5LYA2GKpYd7SBCKCJTgLaxiiNFk9fUmVQbXkGaJj3VxP6PEvteJwVA1qJkJcc5N4vpaBaNc1stNaSAGqrn8Mm?cluster=devnet . Committed player account: https://explorer.solana.com/address/CbBZNQbdf1F8FyfXQ8dgeejq9bLpBa7PotJzTxVv6vQA?cluster=devnet . Honest note: the devnet deployment sits on a free 0tx.io/draft lease through 2026-12-31 that fronts devnet rent and holds upgrade authority during the lease; the source in program/ is ours and redeployable under our own authority. Production rounds run inside an Ephemeral Rollup for zero-fee real-time play, VRF draws the deck and pack drops fairly, Private Ephemeral Rollups hide versus calls, session keys remove wallet popups, and badges settle to Solana as collectibles players own.

Built by Sarahhh Builds, building in public from zero on Solana.

## Links

- Demo: https://sarahhhbuilds.github.io/rug-radar-arena
- Repository: https://github.com/SarahhhBuilds/rug-radar-arena
- Video: record the 60 second demo script below and paste the video URL here.
- X: https://x.com/SarahhhBuilds
- Proof of work: https://github.com/SarahhhBuilds/sarahhh-builds-proof-of-work

## 60 second demo script

- 0 to 8 seconds: Hero screen. "Rug Radar Arena. Play the market, keep your wallet. Ten rounds, paper money, real rug signals." Click Enter the Arena.
- 8 to 22 seconds: Clean token drops, chart ticking. "Read the signals: mint revoked, liquidity locked, holders spread, fees honest, wallet exposure low. Buy." Combo and score pop, confetti on streak.
- 22 to 36 seconds: Trap token. "Active mint, unlocked pool, 81 percent insider supply, hidden sell tax, and it wants your main wallet doxxed. Flag the rug." Bounty plus Ghost bonus lands, lesson card shows.
- 36 to 48 seconds: Badge pack modal. "Three correct calls earn a pack." Rip it open, reveal the badge, show the leaderboard moving and a boss round warning.
- 48 to 60 seconds: Live pulse bar plus final rank. "That SOL price is live from the MagicBlock Price Oracle inside an Ephemeral Rollup, and it steers the arena: bonuses, chart drift, deck seed. The Anchor program in the repo takes rounds fully onchain. Entertainment finance that makes wallets safer."

## Submission checklist for James

1. Register for Solana Blitz v11 on Luma: https://luma.com/9psgd8hp
2. Confirm the upgraded index.html, README, SUBMISSION, and program folder are pushed to the public repo.
3. Open the demo link in a private window and play one full run.
4. Record the demo video with the script above and upload it.
5. Open https://build.magicblock.app/?stage=blitz#submit before 2026-12-22 17:00 Vietnam time. Note: on 2026-12-15 the submit section showed "No open events to submit to right now" before kickoff, so recheck after registering and log in if the form asks.
6. Paste title, description, demo link, repo link, and video link from this file.
7. Add the Solana payout wallet when asked: GKrY7PF9s6r1vm6CEMfu3chYFaNhwyTmjgQD8yJ9xZgA
8. Screenshot the confirmation screen after submitting.
