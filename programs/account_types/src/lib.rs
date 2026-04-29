use anchor_lang::prelude::*;

declare_id!("AXqzWveVoq9sDeEMVHjBAjbwUQ64LQfFyuaiUjhb9sTh");

#[program]
pub mod account_types {
    use super::*;

    pub fn foo(_ctx: Context<Foo>) -> Result<()> {
        Ok(())   
    }

    pub fn foo2(ctx: Context<Foo2>) -> Result<()> {        
        let data = &ctx.accounts.some_account.try_borrow_data()?;        
        msg!("{:?}", data);        
        Ok(())    
    }

     pub fn hello(ctx: Context<Hello>) -> Result<()> {        
        let lamports = ctx.accounts.signer.lamports();        
        let address = &ctx.accounts
            .signer
            .signer_key().unwrap();        
        msg!(
            "hello {:?} you have {} lamports", 
            address, 
            lamports
        );        
        Ok(())    
    }
}

#[derive(Accounts)]
pub struct Foo<'info> {    
    some_account: Account<'info, SomeAccount>,
    
}


#[derive(Accounts)]
pub struct Foo2<'info> {    
    /// CHECK: we are just printing the data    
    some_account: AccountInfo<'info>,
}


#[derive(Accounts)]
pub struct Hello<'info> {    
    pub signer: Signer<'info>,
}

#[account]
pub struct SomeAccount {}


