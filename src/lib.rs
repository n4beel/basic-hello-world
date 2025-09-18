use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod basic_hello_world {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let greeting = &mut ctx.accounts.greeting;
        greeting.message = "Hello, World!".to_string();
        greeting.authority = ctx.accounts.user.key();
        Ok(())
    }

    pub fn update_greeting(ctx: Context<UpdateGreeting>, new_message: String) -> Result<()> {
        let greeting = &mut ctx.accounts.greeting;
        greeting.message = new_message;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 4 + 100
    )]
    pub greeting: Account<'info, Greeting>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateGreeting<'info> {
    #[account(mut, has_one = authority)]
    pub greeting: Account<'info, Greeting>,
    pub authority: Signer<'info>,
}

#[account]
pub struct Greeting {
    pub message: String,
    pub authority: Pubkey,
}
