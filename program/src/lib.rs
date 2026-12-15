// Rug Radar Arena: minimal MagicBlock program for Solana Blitz v11.
//
// Status: source ready for devnet deployment. The live demo runs in paper
// mode with a read-only devnet proof panel, because VRF callbacks and
// Ephemeral Rollup delegation require a deployed program that owns game
// state. This file is that program.
//
// Flow:
// 1. initialize_player creates a player PDA on Solana devnet.
// 2. delegate moves the PDA into an Ephemeral Rollup for zero-fee rounds.
// 3. request_draw asks MagicBlock VRF for the next token draw and pack drop.
// 4. consume_draw is the VRF callback, it stores the randomness onchain.
// 5. record_call scores a buy, skip or flag inside the rollup.
// 6. commit_and_undelegate settles score and badges back to Solana.

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::instructions::{
    create_request_randomness_ix, RequestRandomnessParams,
};
use ephemeral_vrf_sdk::types::SerializableAccountMeta;

declare_id!("11111111111111111111111111111111");

#[ephemeral]
#[vrf]
#[program]
pub mod rug_radar_arena {
    use super::*;

    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.authority = ctx.accounts.authority.key();
        player.score = 0;
        player.streak = 0;
        player.correct = 0;
        player.badges = 0;
        player.last_draw = [0u8; 32];
        player.round = 0;
        Ok(())
    }

    pub fn delegate(ctx: Context<DelegatePlayer>) -> Result<()> {
        ctx.accounts.delegate_player(
            &ctx.accounts.authority,
            &[b"player", ctx.accounts.authority.key().as_ref()],
            DelegateConfig {
                validator: ctx.remaining_accounts.first().map(|a| a.key()),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    pub fn request_draw(ctx: Context<RequestDraw>, client_seed: u8) -> Result<()> {
        let ix = create_request_randomness_ix(RequestRandomnessParams {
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
        anchor_lang::solana_program::program::invoke_signed(
            &ix,
            &[
                ctx.accounts.authority.to_account_info(),
                ctx.accounts.oracle_queue.to_account_info(),
                ctx.accounts.vrf_program.to_account_info(),
                ctx.accounts.slot_hashes.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            &[],
        )?;
        Ok(())
    }

    pub fn consume_draw(ctx: Context<ConsumeDraw>, randomness: [u8; 32]) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.last_draw = randomness;
        player.round += 1;
        Ok(())
    }

    // action: 0 buy, 1 skip, 2 flag. correct is computed by the client from
    // the VRF draw in the demo, and by program rules in production.
    pub fn record_call(ctx: Context<RecordCall>, action: u8, correct: bool) -> Result<()> {
        let player = &mut ctx.accounts.player;
        require!(action <= 2, ArenaError::BadAction);
        if correct {
            player.streak += 1;
            player.correct += 1;
            let multiplier = core::cmp::min(1 + player.streak, 5);
            player.score += 220 * multiplier as u64;
            if player.correct % 3 == 0 {
                player.badges |= 1 << (player.correct / 3 - 1);
            }
        } else {
            player.streak = 0;
            player.score = player.score.saturating_sub(80);
        }
        Ok(())
    }

    pub fn commit_and_undelegate(ctx: Context<CommitPlayer>) -> Result<()> {
        ctx.accounts.commit_and_undelegate(&ctx.accounts.authority)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + Player::LEN,
        seeds = [b"player", authority.key().as_ref()],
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
    #[account(mut, del, seeds = [b"player", authority.key().as_ref()], bump)]
    pub player: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct RequestDraw<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"player", authority.key().as_ref()], bump)]
    pub player: Account<'info, Player>,
    /// CHECK: MagicBlock VRF oracle queue, devnet default queue.
    #[account(mut)]
    pub oracle_queue: AccountInfo<'info>,
    /// CHECK: MagicBlock VRF program.
    pub vrf_program: AccountInfo<'info>,
    /// CHECK: slot hashes sysvar used by the VRF request.
    pub slot_hashes: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ConsumeDraw<'info> {
    #[account(mut)]
    pub player: Account<'info, Player>,
}

#[derive(Accounts)]
pub struct RecordCall<'info> {
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"player", authority.key().as_ref()], bump, has_one = authority)]
    pub player: Account<'info, Player>,
}

#[commit]
#[derive(Accounts)]
pub struct CommitPlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut, seeds = [b"player", authority.key().as_ref()], bump)]
    pub player: Account<'info, Player>,
}

#[account]
pub struct Player {
    pub authority: Pubkey,
    pub score: u64,
    pub streak: u32,
    pub correct: u32,
    pub badges: u32,
    pub round: u32,
    pub last_draw: [u8; 32],
}

impl Player {
    pub const LEN: usize = 32 + 8 + 4 + 4 + 4 + 4 + 32;
}

#[error_code]
pub enum ArenaError {
    #[msg("Action must be 0 buy, 1 skip or 2 flag")]
    BadAction,
}
