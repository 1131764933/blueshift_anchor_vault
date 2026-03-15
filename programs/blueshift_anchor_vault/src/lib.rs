// 1. 导入必要的依赖
use anchor_lang::prelude::*;
use anchor_lang::system_program;

// 2. 声明程序ID（必须按要求改为指定值）
declare_id!("22222222222222222222222222222222222222222222");

// 3. 程序核心逻辑
#[program]
pub mod blueshift_anchor_vault {
    use super::*;

    /// 存款指令：把Lamport从用户账户转到PDA保险库
    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        // 检查1：保险库必须是空的（防止重复存款）
        require_eq!(ctx.accounts.vault.lamports(), 0, VaultError::VaultAlreadyExists);
        
        // 检查2：存款金额必须超过系统账户的免租金最低限额
        let rent = Rent::get()?;
        let min_rent = rent.minimum_balance(0); // 空账户的免租金下限
        require_gt!(amount, min_rent, VaultError::InvalidAmount);

        // 执行CPI：调用系统程序，把Lamport从用户转到保险库
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.signer.to_account_info(), // 转出账户（用户）
                    to: ctx.accounts.vault.to_account_info(),    // 转入账户（保险库）
                },
            ),
            amount, // 转账金额
        )?;

        Ok(())
    }

    /// 取款指令：把保险库的所有Lamport转回用户账户
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        // 检查：保险库不能是空的（有Lamport可取）
        require_neq!(ctx.accounts.vault.lamports(), 0, VaultError::InvalidAmount);

        // 构造PDA签名种子（用于授权PDA账户转账）
        let signer_key = ctx.accounts.signer.key();
        let signer_seeds = &[
            b"vault",          // 固定种子1
            signer_key.as_ref(),// 种子2：用户公钥
            &[ctx.bumps.vault] // PDA的bump值（Anchor自动计算）
        ];

        // 执行带PDA签名的CPI：把保险库的所有Lamport转回用户
        let vault_balance = ctx.accounts.vault.lamports();
        system_program::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                system_program::Transfer {
                    from: ctx.accounts.vault.to_account_info(), // 转出账户（保险库）
                    to: ctx.accounts.signer.to_account_info(),  // 转入账户（用户）
                },
                &[&signer_seeds[..]] // PDA签名种子（核心：只有知道种子的人才能操作保险库）
            ),
            vault_balance, // 转账金额：保险库的全部余额
        )?;

        Ok(())
    }
}

// 4. 账户上下文定义（deposit/withdraw共用）
#[derive(Accounts)]
pub struct VaultAction<'info> {
    /// 签名者（保险库所有者，可修改余额）
    #[account(mut)]
    pub signer: Signer<'info>,

    /// 保险库账户（PDA派生，可修改余额）
    #[account(
        mut,
        seeds = [b"vault", signer.key().as_ref()], // PDA种子：固定字符 + 用户公钥
        bump, // Anchor自动计算bump值，无需手动传
    )]
    pub vault: SystemAccount<'info>,

    /// 系统程序（用于CPI转账）
    pub system_program: Program<'info, System>,
}

// 5. 自定义错误码（挑战要求的两个错误）
#[error_code]
pub enum VaultError {
    /// 保险库已存在（重复存款）
    #[msg("Vault already exists")]
    VaultAlreadyExists,

    /// 金额无效（存款不足免租金/取款时保险库为空）
    #[msg("Invalid amount")]
    InvalidAmount,
}
