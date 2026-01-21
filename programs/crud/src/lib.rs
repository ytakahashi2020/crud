use anchor_lang::prelude::*;

declare_id!("H9yWhx9A4nVzmDSHPvEHvX47QmgPS4k7edZu4LqUtn9b");

const ANCHOR_DISCRIMINATOR_LENGTH: usize = 8;

#[program]
pub mod crud {
    use super::*;

    pub fn create_crud(ctx: Context<CreateCrud>, memo_id: u64, title: String, message: String) -> Result<()> {
        ctx.accounts.crud_account.set_inner(CrudAccount {
            id: memo_id,
            title,
            message,
        });
        Ok(())
    }

    pub fn update_crud(ctx: Context<UpdateCrud>, memo_id: u64, title: String, message: String) -> Result<()> {
        ctx.accounts.crud_account.set_inner(CrudAccount {
            id: memo_id,
            title,
            message,
        });
        Ok(())
    }

    pub fn delete_crud(_ctx: Context<DeleteCrud>, _memo_id: u64) -> Result<()> {
        Ok(())
    }


}

#[derive(Accounts)]
#[instruction(memo_id: u64)]
pub struct CreateCrud<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        space = ANCHOR_DISCRIMINATOR_LENGTH + CrudAccount::INIT_SPACE,
        seeds = [b"memo", memo_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub crud_account: Account<'info, CrudAccount>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(memo_id: u64, title: String, message: String)]
pub struct UpdateCrud<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"memo", memo_id.to_le_bytes().as_ref()],
        bump,
        realloc = ANCHOR_DISCRIMINATOR_LENGTH + 8 + 4 + title.len() + 4 + message.len(),
        realloc::payer = payer,
        realloc::zero = true,
    )]
    pub crud_account: Account<'info, CrudAccount>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(memo_id: u64)]
pub struct DeleteCrud<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"memo", memo_id.to_le_bytes().as_ref()],
        bump,
        close = payer,
    )]
    pub crud_account: Account<'info, CrudAccount>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct CrudAccount {
    pub id: u64,
    #[max_len(32)]
    pub title: String,
    #[max_len(280)]
    pub message: String,

}