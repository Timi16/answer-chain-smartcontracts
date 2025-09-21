use anchor_lang::prelude::*;

declare_id!("Gko1w7933VwoL28BAECp2sHQE828aNY8TybgrBD5oEjd");

#[program]
pub mod smartcontracts {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
