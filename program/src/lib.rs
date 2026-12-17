// Rug Radar Arena: MagicBlock program for Solana Blitz v11.
//
// Flow:
// 1. initialize_player creates a player PDA on Solana devnet with an
//    arena seed that fixes the token deck for the match.
// 2. delegate moves the PDA into an Ephemeral Rollup for zero-fee rounds.
// 3. request_draw asks MagicBlock VRF for verifiable randomness.
// 4. consume_draw is the authenticated VRF callback, it stores the draw.
// 5. record_call scores a buy, skip or flag inside the rollup. The token
//    risk for the round is derived in-program from the arena seed, the
//    round number and the last VRF draw, so the client cannot report its
//    own result: it only sends the action.
// 6. commit_result syncs state to Solana, commit_and_undelegate settles
//    score and badges back to Solana and returns account ownership.

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral, vrf, vrf_callback};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::MagicIntentBundleBuilder;
use ephemeral_rollups_sdk::vrf::{
    self,
    instructions::{create_request_scoped_randomness_ix, RequestRandomnessParams},
    types::SerializableAccountMeta,
};

declare_id!("3Ue3WgWh2p5VRY5Wb3EJFSHVpfCndw32xWcuEcgYTi6y");

pub const PLAYER_SEED: &[u8] = b"player";

#[ephemeral]
#[program]
pub mod rug_radar_arena {
    use super::*;

    pub fn initialize_player(ctx: Context<InitializePlayer>, arena_seed: u64) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.authority = ctx.accounts.authority.key();
        player.arena_seed = arena_seed;
        player.score = 0;
        player.streak = 0;
        player.correct = 0;
        player.badges = 0;
        player.round = 0;
        player.last_risk = 0;
        player.last_correct = 0;
        player.last_draw = [0u8; 32];
        msg!(
            "Player {} arena seed {}",
            player.key(),
            arena_seed
        );
        Ok(())
    }

    pub fn delegate(ctx: Context<DelegatePlayer>) -> Result<()> {
        ctx.accounts.delegate_player(
            &ctx.accounts.authority,
            &[PLAYER_SEED, ctx.accounts.authority.key().as_ref()],
            DelegateConfig {
                validator: ctx.remaining_accounts.first().map(|a| a.key()),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    pub fn request_draw(ctx: Context<RequestDraw>, client_seed: u8) -> Result<()> {
        let ix = create_request_scoped_randomness_ix(RequestRandomnessParams {
            payer: ctx.accounts.authority.key(),
            oracle_queue: ctx.accounts.oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::ConsumeDraw::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: ctx.accounts.player.key(),
                is_signer: false,
                is_writable: true,
            }]),
            ..Default::default()
        });
        ctx.accounts
            .invoke_signed_vrf(&ctx.accounts.authority.to_account_info(), &ix)?;
        Ok(())
    }

    pub fn consume_draw(ctx: Context<ConsumeDraw>, randomness: [u8; 32]) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.last_draw = randomness;
        msg!("VRF draw stored for player {}", player.key());
        Ok(())
    }

    // action: 0 buy, 1 skip, 2 flag rug. Token risk for the round is
    // derived here, never supplied by the client.
    pub fn record_call(ctx: Context<RecordCall>, action: u8) -> Result<()> {
        require!(action <= 2, ArenaError::BadAction);
        let player = &mut ctx.accounts.player;
        require!(player.round < 10, ArenaError::MatchOver);

        let risk = round_risk(player.arena_seed, player.round, &player.last_draw);
        let correct = match action {
            0 => risk < 35,
            1 => (35..70).contains(&risk),
            _ => risk >= 70,
        };

        if correct {
            player.streak += 1;
            player.correct += 1;
            let multiplier = core::cmp::min(1 + player.streak, 5);
            player.score += 220 * multiplier as u64;
            if player.correct % 3 == 0 {
                let badge_index = player.correct / 3 - 1;
                if badge_index < 32 {
                    player.badges |= 1 << badge_index;
                }
            }
        } else {
            player.streak = 0;
            player.score = player.score.saturating_sub(80);
        }
        player.last_risk = risk;
        player.last_correct = correct as u8;
        player.round += 1;
        msg!(
            "round {} action {} risk {} correct {} score {}",
            player.round,
            action,
            risk,
            correct,
            player.score
        );
        Ok(())
    }

    pub fn commit_result(ctx: Context<CommitPlayer>) -> Result<()> {
        ctx.accounts.player.exit(&crate::ID)?;
        MagicIntentBundleBuilder::new(
            ctx.accounts.authority.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit(&[ctx.accounts.player.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }

    pub fn commit_and_undelegate(ctx: Context<CommitPlayer>) -> Result<()> {
        ctx.accounts.player.exit(&crate::ID)?;
        MagicIntentBundleBuilder::new(
            ctx.accounts.authority.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.player.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }
}

/// Deterministic token risk 0..100 for a round, from the arena seed, the
/// round number and the last VRF draw. Same inputs, same deck, so friends
/// sharing an arena code face the same tokens.
fn round_risk(arena_seed: u64, round: u32, last_draw: &[u8; 32]) -> u8 {
    let draw_word = u64::from_le_bytes(last_draw[0..8].try_into().unwrap());
    let mut x = arena_seed
        ^ draw_word
        ^ (round as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    // xorshift64*
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    let mixed = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    (mixed % 100) as u8
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + Player::LEN,
        seeds = [PLAYER_SEED, authority.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}

#[delegate]
#[derive(Accounts)]
pub struct DelegatePlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: delegation target PDA, validated by the delegate macro.
    #[account(mut, del, seeds = [PLAYER_SEED, authority.key().as_ref()], bump)]
    pub player: UncheckedAccount<'info>,
}

#[vrf]
#[derive(Accounts)]
pub struct RequestDraw<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [PLAYER_SEED, authority.key().as_ref()], bump)]
    pub player: Account<'info, Player>,
    /// CHECK: MagicBlock VRF oracle queue, base layer or ephemeral.
    #[account(
        mut,
        constraint =
            oracle_queue.key() == vrf::consts::DEFAULT_QUEUE ||
            oracle_queue.key() == vrf::consts::DEFAULT_EPHEMERAL_QUEUE
    )]
    pub oracle_queue: UncheckedAccount<'info>,
}

#[vrf_callback]
#[derive(Accounts)]
pub struct ConsumeDraw<'info> {
    #[account(mut)]
    pub player: Account<'info, Player>,
}

#[derive(Accounts)]
pub struct RecordCall<'info> {
    pub authority: Signer<'info>,
    #[account(mut, seeds = [PLAYER_SEED, authority.key().as_ref()], bump, has_one = authority)]
    pub player: Account<'info, Player>,
}

#[commit]
#[derive(Accounts)]
pub struct CommitPlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [PLAYER_SEED, authority.key().as_ref()], bump)]
    pub player: Account<'info, Player>,
}

#[account]
pub struct Player {
    pub authority: Pubkey,
    pub arena_seed: u64,
    pub score: u64,
    pub streak: u32,
    pub correct: u32,
    pub badges: u32,
    pub round: u32,
    pub last_risk: u8,
    pub last_correct: u8,
    pub last_draw: [u8; 32],
}

impl Player {
    pub const LEN: usize = 32 + 8 + 8 + 4 + 4 + 4 + 4 + 1 + 1 + 32;
}

#[error_code]
pub enum ArenaError {
    #[msg("Action must be 0 buy, 1 skip or 2 flag")]
    BadAction,
    #[msg("Match already has 10 rounds")]
    MatchOver,
}
