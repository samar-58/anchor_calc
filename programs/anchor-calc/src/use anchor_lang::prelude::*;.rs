use anchor_lang::prelude::*;

declare_id!("wLh9wcJXXt9ienZ2cZmTca2iGQZcZY8jEZvcyPAkGq5");

#[program]
pub mod anchor_calc {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>,init_num: u32)->Result<()>{
     ctx.accounts.account.num = init_num;
     Ok(())
    }
    pub fn double(ctx: Context<Double>)->Result<()>{
     ctx.accounts.account.num = ctx.accounts.account.num * 2;
     Ok(())
    }
    pub fn add(ctx: Context<Add>,num: u32)->Result<()>{
        ctx.accounts.account.num = ctx.accounts.account.num + num;
        Ok(())
    }
    pub fn sub(ctx: Context<Sub>,num: u32)->Result<()>{
        ctx.accounts.account.num = ctx.accounts.account.num - num;
        Ok(())
    }
    pub fn half(ctx: Context<Half>)->Result<()>{
        ctx.accounts.account.num = ctx.accounts.account.num / 2;
        Ok(())
    }
}


#[account]
struct DataAccount {
    pub num: u32,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = signer, space = 8 + 4)]
    pub account:Account<'info, DataAccount>,
    pub system_program:Program<'info, System>,
    #[account(mut)]
    signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct Double<'info> {
    #[account(mut)]
    pub account:Account<'info, DataAccount>,
    #[account(mut)]
    pub signer:Signer<'info>,
}


#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    pub account:Account<'info, DataAccount>,
    #[account(mut)]
    pub signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct Sub<'info> {
    #[account(mut)]
    pub account:Account<'info, DataAccount>,
    #[account(mut)]
    pub signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct Half<'info> {
    #[account(mut)]
    pub account:Account<'info, DataAccount>,
    #[account(mut)]
    pub signer:Signer<'info>,
}