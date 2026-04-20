use anchor_lang::prelude::*;

declare_id!("PERCO1111111111111111111111111111111111111");

#[program]
pub mod percolator_lottery {
    use super::*;

    /// Step1: 用户发起抽奖，记录请求（抽奖参数包含需要传给 percolator 的配置）
    pub fn initiate_draw(ctx: Context<InitiateDraw>, user_seed: u64, slot_id: u64) -> Result<()> {
        let draw_req = &mut ctx.accounts.draw_request;
        draw_req.user = ctx.accounts.user.key();
        draw_req.user_seed = user_seed;
        draw_req.slot_id = slot_id;
        draw_req.status = 0; // 未开奖
        draw_req.result = 0;
        draw_req.entropy = [0u8; 32];
        draw_req.proof = vec![];
        Ok(())
    }

    /// Step2: keeper将percolator服务返回的开奖数据回写
    pub fn finalize_draw(
        ctx: Context<FinalizeDraw>,
        prize: u64,
        proof: Vec<u8>,
        entropy: [u8; 32],
    ) -> Result<()> {
        let req = &mut ctx.accounts.draw_request;
        require!(req.status == 0, ErrorCode::AlreadyFinalized);

        // TODO: 可以用 percolator rust lib 在链下提前验证 proof 并在链上简易 check
        req.status = 1;
        req.result = prize;
        req.proof = proof;
        req.entropy = entropy;

        // 这里可自动发奖
        // transfer_prize_to_winner(...);

        Ok(())
    }
}

#[account]
#[derive(Default)]
pub struct DrawRequest {
    pub user: Pubkey,
    pub user_seed: u64,
    pub slot_id: u64,        // 插槽编号，对应不同奖池参数
    pub status: u8,          // 0未开奖 1开奖完毕
    pub result: u64,         // percolator分配的奖品编号
    pub entropy: [u8; 32],   // percolator随机熵
    pub proof: Vec<u8>,      // percolator 返回的风控proof数据
    // 可扩展更多参数
}

#[derive(Accounts)]
#[instruction(user_seed: u64, slot_id: u64)]
pub struct InitiateDraw<'info> {
    #[account(init, payer = user, space = 8 + 256)]
    pub draw_request: Account<'info, DrawRequest>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FinalizeDraw<'info> {
    #[account(mut)]
    pub draw_request: Account<'info, DrawRequest>,
    // 可以加Keeper签名或预言机白名单
}

// error
#[error_code]
pub enum ErrorCode {
    #[msg("Draw was already finalized")]
    AlreadyFinalized,
}
