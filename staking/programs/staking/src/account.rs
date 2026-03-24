use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::*;

#[account]
#[derive(Default)]
pub struct GlobalPool {
    pub admin: Pubkey,
    pub count: u64,
    pub staked_amount: u64,
}

#[zero_copy]
#[derive(Default, PartialEq)]
pub struct StakedFlowers {
    pub amount: u64,
    pub stake_time: i64,
    pub lock_time: i64,
}

#[account(zero_copy)]
pub struct UserPool {
    pub owner: Pubkey,
    pub item_count: u64,
    pub items: [StakedFlowers; FLOWERS_STAKE_MAX_COUNT],
}

impl Default for UserPool {
    fn default() -> Self {
        Self {
            owner: Pubkey::default(),
            item_count: 0,
            items: [StakedFlowers {
                ..Default::default()
            }; FLOWERS_STAKE_MAX_COUNT],
        }
    }
}

impl UserPool {
    pub fn add_data(&mut self, item: StakedFlowers) {
        let idx = self.item_count as usize;
        self.items[idx] = item;
        self.item_count += 1;
    }

    pub fn unstake(&mut self, owner: Pubkey, now: i64) -> Result<u64> {
        require!(self.owner.eq(&owner), StakingError::InvalidOwner);

        let mut reward: u64 = 0;
        for i in 0..self.item_count {
            let entry = &self.items[i as usize];
            let rate = reward_rate(entry, now);
            reward += entry.amount * rate / 100;
        }

        self.item_count = 0;
        Ok(reward)
    }
}

/// Returns the percentage multiplier (e.g. 103 => +3%) for one stake entry at `now`.
fn reward_rate(entry: &StakedFlowers, now: i64) -> u64 {
    let matured = now - entry.stake_time >= entry.lock_time;
    match entry.lock_time {
        FOUR if matured => 103,
        FOUR => 94,
        SIX if matured => 106,
        SIX => 88,
        YEAR if matured => 110,
        YEAR => 76,
        _ => 100,
    }
}
