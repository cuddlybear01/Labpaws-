use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount, Transfer};

declare_id!("LabPaws11111111111111111111111111111111111");

#[program]
pub mod labpaws {
    use super::*;

    pub fn initialize_token(ctx: Context<InitializeToken>, params: InitializeTokenParams) -> Result<()> {
        let token_config = &mut ctx.accounts.token_config;

        token_config.authority = ctx.accounts.authority.key();
        token_config.mint = ctx.accounts.mint.key();
        token_config.development_fund = params.development_fund;
        token_config.animal_welfare_fund = params.animal_welfare_fund;
        token_config.research_fund = params.research_fund;
        token_config.tax_rate = params.tax_rate;
        token_config.max_supply = params.max_supply;
        token_config.total_minted = 0;
        token_config.bump = ctx.bumps.token_config;

        emit!(TokenInitialized {
            mint: ctx.accounts.mint.key(),
            authority: ctx.accounts.authority.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn register_technician(
        ctx: Context<RegisterTechnician>,
        params: RegisterTechnicianParams,
    ) -> Result<()> {
        let technician = &mut ctx.accounts.technician;

        technician.owner = ctx.accounts.owner.key();
        technician.name = params.name;
        technician.license_number = params.license_number;
        technician.level = TechLevel::Trainee as u8;
        technician.certification_date = Clock::get()?.unix_timestamp;
        technician.total_contributions = 0;
        technician.is_verified = false;
        technician.bump = ctx.bumps.technician;

        emit!(TechnicianRegistered {
            technician: ctx.accounts.owner.key(),
            name: technician.name.clone(),
            license: technician.license_number.clone(),
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn verify_technician(ctx: Context<VerifyTechnician>) -> Result<()> {
        let technician = &mut ctx.accounts.technician;
        technician.is_verified = true;

        emit!(TechnicianVerified {
            technician: technician.owner,
            level: technician.level,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn upgrade_technician_level(ctx: Context<UpgradeTechnician>) -> Result<()> {
        let technician = &mut ctx.accounts.technician;
        let current_level = technician.level;

        require!(current_level < TechLevel::Master as u8, ErrorCode::MaxLevelReached);

        let required_contributions = match current_level + 1 {
            1 => 1000 * 10u64.pow(9),
            2 => 5000 * 10u64.pow(9),
            3 => 15000 * 10u64.pow(9),
            4 => 50000 * 10u64.pow(9),
            _ => u64::MAX,
        };

        require!(
            technician.total_contributions >= required_contributions,
            ErrorCode::InsufficientContributions
        );

        technician.level = technician.level.saturating_add(1);

        emit!(TechnicianLevelUpgraded {
            technician: technician.owner,
            old_level: current_level,
            new_level: technician.level,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn stake_tokens(ctx: Context<StakeTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        // Transfer user tokens into stake ATA owned by the stake_account PDA
        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.user_token_account.to_account_info(),
                to: ctx.accounts.stake_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );
        token::transfer(transfer_ctx, amount)?;

        let stake_account = &mut ctx.accounts.stake_account;
        stake_account.owner = ctx.accounts.user.key();
        stake_account.amount = stake_account.amount.checked_add(amount).ok_or(ErrorCode::MathOverflow)?;
        stake_account.stake_timestamp = Clock::get()?.unix_timestamp;
        stake_account.bump = ctx.bumps.stake_account;

        let technician = &mut ctx.accounts.technician;
        if technician.owner == ctx.accounts.user.key() {
            technician.total_contributions = technician
                .total_contributions
                .checked_add(amount)
                .ok_or(ErrorCode::MathOverflow)?;
        }

        emit!(TokensStaked {
            staker: ctx.accounts.user.key(),
            amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn unstake_tokens(ctx: Context<UnstakeTokens>) -> Result<()> {
        let stake_account = &mut ctx.accounts.stake_account;
        require!(stake_account.amount > 0, ErrorCode::NothingStaked);

        // Simple reward: 0 for now (keeps logic deterministic & easy to audit)
        let reward_amount: u64 = 0;
        let total_amount = stake_account.amount.checked_add(reward_amount).ok_or(ErrorCode::MathOverflow)?;

        let seeds = &[
            b"stake".as_ref(),
            ctx.accounts.user.key().as_ref(),
            &[stake_account.bump],
        ];
        let signer = &[&seeds[..]];

        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.stake_token_account.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.stake_account.to_account_info(),
            },
            signer,
        );
        token::transfer(transfer_ctx, total_amount)?;

        let unstaked_amount = stake_account.amount;
        stake_account.amount = 0;

        emit!(TokensUnstaked {
            staker: ctx.accounts.user.key(),
            amount: unstaked_amount,
            reward: reward_amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        let token_config = &mut ctx.accounts.token_config;

        let new_total = token_config
            .total_minted
            .checked_add(amount)
            .ok_or(ErrorCode::MathOverflow)?;
        require!(new_total <= token_config.max_supply, ErrorCode::MaxSupplyExceeded);

        let seeds = &[b"token_config".as_ref(), &[token_config.bump]];
        let signer = &[&seeds[..]];

        let mint_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
                authority: ctx.accounts.token_config.to_account_info(),
            },
            signer,
        );
        token::mint_to(mint_ctx, amount)?;

        token_config.total_minted = new_total;

        emit!(TokensMinted {
            to: ctx.accounts.destination.key(),
            amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn burn_tokens(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        let burn_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.mint.to_account_info(),
                from: ctx.accounts.from.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        );
        token::burn(burn_ctx, amount)?;
        Ok(())
    }

    pub fn transfer_with_tax(ctx: Context<TransferWithTax>, amount: u64) -> Result<()> {
        let token_config = &ctx.accounts.token_config;
        require!(amount > 0, ErrorCode::InvalidAmount);

        let tax_amount = amount
            .checked_mul(token_config.tax_rate as u64)
            .ok_or(ErrorCode::MathOverflow)?
            .checked_div(10_000)
            .ok_or(ErrorCode::MathOverflow)?;

        let transfer_amount = amount.checked_sub(tax_amount).ok_or(ErrorCode::MathOverflow)?;

        let transfer_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.from_token_account.to_account_info(),
                to: ctx.accounts.to_token_account.to_account_info(),
                authority: ctx.accounts.from_authority.to_account_info(),
            },
        );
        token::transfer(transfer_ctx, transfer_amount)?;

        if tax_amount > 0 {
            let dev_amount = tax_amount / 3;
            let welfare_amount = tax_amount / 3;
            let research_amount = tax_amount - dev_amount - welfare_amount;

            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.from_token_account.to_account_info(),
                        to: ctx.accounts.dev_fund_account.to_account_info(),
                        authority: ctx.accounts.from_authority.to_account_info(),
                    },
                ),
                dev_amount,
            )?;
            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.from_token_account.to_account_info(),
                        to: ctx.accounts.welfare_fund_account.to_account_info(),
                        authority: ctx.accounts.from_authority.to_account_info(),
                    },
                ),
                welfare_amount,
            )?;
            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.from_token_account.to_account_info(),
                        to: ctx.accounts.research_fund_account.to_account_info(),
                        authority: ctx.accounts.from_authority.to_account_info(),
                    },
                ),
                research_amount,
            )?;
        }

        emit!(TransferWithTaxExecuted {
            from: ctx.accounts.from_authority.key(),
            to: ctx.accounts.to_token_account.key(),
            amount: transfer_amount,
            tax: tax_amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }

    pub fn update_tax_rate(ctx: Context<UpdateConfig>, new_tax_rate: u16) -> Result<()> {
        require!(new_tax_rate <= 1000, ErrorCode::TaxRateTooHigh);
        ctx.accounts.token_config.tax_rate = new_tax_rate;

        emit!(TaxRateUpdated {
            new_rate: new_tax_rate,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(params: InitializeTokenParams)]
pub struct InitializeToken<'info> {
    #[account(
        init,
        seeds = [b"token_config"],
        bump,
        payer = payer,
        space = 8 + TokenConfig::LEN
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(
        init,
        seeds = [b"mint"],
        bump,
        payer = payer,
        mint::decimals = params.decimals,
        mint::authority = token_config,
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
#[instruction(params: RegisterTechnicianParams)]
pub struct RegisterTechnician<'info> {
    #[account(
        init,
        seeds = [b"technician", owner.key().as_ref()],
        bump,
        payer = payer,
        space = 8 + Technician::LEN
    )]
    pub technician: Account<'info, Technician>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerifyTechnician<'info> {
    #[account(
        mut,
        seeds = [b"technician", technician.owner.as_ref()],
        bump = technician.bump,
    )]
    pub technician: Account<'info, Technician>,

    #[account(
        seeds = [b"token_config"],
        bump = token_config.bump,
        constraint = authority.key() == token_config.authority @ ErrorCode::Unauthorized
    )]
    pub token_config: Account<'info, TokenConfig>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct UpgradeTechnician<'info> {
    #[account(
        mut,
        seeds = [b"technician", technician.owner.as_ref()],
        bump = technician.bump,
        constraint = technician.owner == owner.key() @ ErrorCode::Unauthorized
    )]
    pub technician: Account<'info, Technician>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct StakeTokens<'info> {
    #[account(
        init_if_needed,
        seeds = [b"stake", user.key().as_ref()],
        bump,
        payer = user,
        space = 8 + StakeAccount::LEN
    )]
    pub stake_account: Account<'info, StakeAccount>,

    #[account(
        mut,
        seeds = [b"technician", user.key().as_ref()],
        bump = technician.bump,
    )]
    pub technician: Account<'info, Technician>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = user,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = stake_account,
    )]
    pub stake_token_account: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UnstakeTokens<'info> {
    #[account(
        mut,
        seeds = [b"stake", user.key().as_ref()],
        bump = stake_account.bump,
        constraint = stake_account.owner == user.key() @ ErrorCode::Unauthorized
    )]
    pub stake_account: Account<'info, StakeAccount>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = user,
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = stake_account,
    )]
    pub stake_token_account: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(
        mut,
        seeds = [b"token_config"],
        bump = token_config.bump,
        constraint = authority.key() == token_config.authority @ ErrorCode::Unauthorized
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(
        mut,
        seeds = [b"mint"],
        bump,
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
    )]
    pub destination: Account<'info, TokenAccount>,

    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = authority,
    )]
    pub from: Account<'info, TokenAccount>,

    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct TransferWithTax<'info> {
    #[account(
        seeds = [b"token_config"],
        bump = token_config.bump,
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = from_authority,
    )]
    pub from_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
    )]
    pub to_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        constraint = dev_fund_account.owner == token_config.development_fund @ ErrorCode::InvalidFundAccount
    )]
    pub dev_fund_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        constraint = welfare_fund_account.owner == token_config.animal_welfare_fund @ ErrorCode::InvalidFundAccount
    )]
    pub welfare_fund_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        constraint = research_fund_account.owner == token_config.research_fund @ ErrorCode::InvalidFundAccount
    )]
    pub research_fund_account: Account<'info, TokenAccount>,

    pub mint: Account<'info, Mint>,
    pub from_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        mut,
        seeds = [b"token_config"],
        bump = token_config.bump,
        constraint = authority.key() == token_config.authority @ ErrorCode::Unauthorized
    )]
    pub token_config: Account<'info, TokenConfig>,

    pub authority: Signer<'info>,
}

#[account]
pub struct TokenConfig {
    pub authority: Pubkey,
    pub mint: Pubkey,
    pub development_fund: Pubkey,
    pub animal_welfare_fund: Pubkey,
    pub research_fund: Pubkey,
    pub tax_rate: u16,
    pub max_supply: u64,
    pub total_minted: u64,
    pub bump: u8,
}

impl TokenConfig {
    pub const LEN: usize = 32 + 32 + 32 + 32 + 32 + 2 + 8 + 8 + 1;
}

#[account]
pub struct Technician {
    pub owner: Pubkey,
    pub name: String,
    pub license_number: String,
    pub level: u8,
    pub certification_date: i64,
    pub total_contributions: u64,
    pub is_verified: bool,
    pub bump: u8,
}

impl Technician {
    // Conservative allocation for strings
    pub const LEN: usize = 32 + (4 + 64) + (4 + 64) + 1 + 8 + 8 + 1 + 1;
}

#[account]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub amount: u64,
    pub stake_timestamp: i64,
    pub bump: u8,
}

impl StakeAccount {
    pub const LEN: usize = 32 + 8 + 8 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitializeTokenParams {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub decimals: u8,
    pub development_fund: Pubkey,
    pub animal_welfare_fund: Pubkey,
    pub research_fund: Pubkey,
    pub tax_rate: u16,
    pub max_supply: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct RegisterTechnicianParams {
    pub name: String,
    pub license_number: String,
}

#[derive(PartialEq, Clone, Copy)]
pub enum TechLevel {
    Trainee,
    Junior,
    Senior,
    Specialist,
    Master,
}

#[event]
pub struct TokenInitialized {
    pub mint: Pubkey,
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct TechnicianRegistered {
    pub technician: Pubkey,
    pub name: String,
    pub license: String,
    pub timestamp: i64,
}

#[event]
pub struct TechnicianVerified {
    pub technician: Pubkey,
    pub level: u8,
    pub timestamp: i64,
}

#[event]
pub struct TechnicianLevelUpgraded {
    pub technician: Pubkey,
    pub old_level: u8,
    pub new_level: u8,
    pub timestamp: i64,
}

#[event]
pub struct TokensStaked {
    pub staker: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct TokensUnstaked {
    pub staker: Pubkey,
    pub amount: u64,
    pub reward: u64,
    pub timestamp: i64,
}

#[event]
pub struct TokensMinted {
    pub to: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct TransferWithTaxExecuted {
    pub from: Pubkey,
    pub to: Pubkey,
    pub amount: u64,
    pub tax: u64,
    pub timestamp: i64,
}

#[event]
pub struct TaxRateUpdated {
    pub new_rate: u16,
    pub timestamp: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Max level already reached")]
    MaxLevelReached,
    #[msg("Insufficient contributions for level upgrade")]
    InsufficientContributions,
    #[msg("Max supply exceeded")]
    MaxSupplyExceeded,
    #[msg("Tax rate too high (max 10%)")]
    TaxRateTooHigh,
    #[msg("Invalid fund account")]
    InvalidFundAccount,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Nothing staked")]
    NothingStaked,
    #[msg("Math overflow")]
    MathOverflow,
}

