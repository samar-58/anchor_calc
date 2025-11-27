use anchor_lang::prelude::*;
declare_id!("wLh9wcJXXt9ienZ2cZmTca2iGQZcZY8jEZvcyPAkGq5");

#[program]
pub mod anchor_calc{
    use super::*;
  pub fn init(ctx:Context<Initialize>,num:u32)->Result<()>{
    ctx.accounts.account.num = num;
    Ok(())
  }
  pub fn double(ctx:Context<Modify>)->Result<()>{
    ctx.accounts.account.num = ctx.accounts.account.num*2;
    Ok(())
  }
  pub fn half(ctx:Context<Modify>)->Result<()>{
    ctx.accounts.account.num = ctx.accounts.account.num/2;
    Ok(())
  }
  pub fn add(ctx:Context<Modify>,num:u32)->Result<()>{
    ctx.accounts.account.num = ctx.accounts.account.num + num;
    Ok(())
  }
  pub fn sub(ctx:Context<Modify>,num:u32)->Result<()>{
    ctx.accounts.account.num = ctx.accounts.account.num - num;
    Ok(())
  }
}

#[account]
pub struct DataAccount{
    num : u32
}

#[derive(Accounts)]
pub struct Initialize<'info>{
  #[account(init, payer = signer, space = 8 + 4)]
    pub account:Account<'info, DataAccount>,
    pub system_program:Program<'info, System>,
    #[account(mut)]
    signer:Signer<'info>,
}
#[derive(Accounts)]
pub struct Modify<'info>{
    #[account(mut)]
    pub account:Account<'info, DataAccount>,
    pub signer:Signer<'info>,
}

