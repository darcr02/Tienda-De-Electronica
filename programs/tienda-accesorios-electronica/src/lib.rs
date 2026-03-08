use anchor_lang::prelude::*;

declare_id!("GyR9RQhjoCqj3Bie8cv49hWaCJegUD7r83iWBd8af11t");

#[program]
pub mod tienda_accesorios_electronica {
    use super::*;

    pub fn crear_tienda(ctx: Context<CrearTienda>, nombre: String) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;
        tienda.nombre = nombre;
        tienda.owner = *ctx.accounts.owner.key;
        tienda.accesorios = Vec::new();
        Ok(())
    }

    pub fn agregar_accesorio(
        ctx: Context<AgregarAccesorio>,
        marca: String,
        modelo: String,
        precio: u64,
        en_stock: bool,
    ) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;

        let nuevo_accesorio = Accesorio {
            marca,
            modelo,
            precio,
            en_stock,
        };

        tienda.accesorios.push(nuevo_accesorio);
        Ok(())
    }

    pub fn eliminar_accesorio(
        ctx: Context<EliminarAccesorio>,
        modelo: String,
    ) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;

        if let Some(pos) = tienda
            .accesorios
            .iter()
            .position(|a| a.modelo == modelo)
        {
            tienda.accesorios.swap_remove(pos);
            Ok(())
        } else {
            Err(ErrorCode::AccesorioNoEncontrado.into())
        }
    }

    pub fn cambiar_disponibilidad(
        ctx: Context<CambiarDisponibilidad>,
        modelo: String,
    ) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;

        if let Some(accesorio) = tienda
            .accesorios
            .iter_mut()
            .find(|a| a.modelo == modelo)
        {
            accesorio.en_stock = !accesorio.en_stock;
            Ok(())
        } else {
            Err(ErrorCode::AccesorioNoEncontrado.into())
        }
    }

    pub fn ver_accesorios(ctx: Context<VerAccesorios>) -> Result<()> {
        let tienda = &ctx.accounts.tienda;

        if tienda.accesorios.is_empty() {
            msg!("La tienda de accesorios electrónicos está vacía.");
            return Ok(());
        }

        msg!("Listado de accesorios en la tienda '{}':", tienda.nombre);

        for (i, acc) in tienda.accesorios.iter().enumerate() {
            msg!(
                "#{}: {} {} | Precio: {} | Stock: {}",
                i + 1,
                acc.marca,
                acc.modelo,
                acc.precio,
                acc.en_stock
            );
        }

        Ok(())
    }
}

#[error_code]
pub enum ErrorCode {
    #[msg("Accesorio no encontrado en el inventario.")]
    AccesorioNoEncontrado,
}

#[derive(Accounts)]
pub struct CrearTienda<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + TiendaElectronica::INIT_SPACE,
        seeds = [b"tienda", owner.key().as_ref()],
        bump
    )]
    pub tienda: Account<'info, TiendaElectronica>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct TiendaElectronica {

    #[max_len(100)]
    pub nombre: String,

    pub owner: Pubkey,

    #[max_len(20)]
    pub accesorios: Vec<Accesorio>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Accesorio {

    #[max_len(60)]
    pub marca: String,

    #[max_len(60)]
    pub modelo: String,

    pub precio: u64,

    pub en_stock: bool,
}

#[derive(Accounts)]
pub struct AgregarAccesorio<'info> {

    #[account(mut, has_one = owner)]
    pub tienda: Account<'info, TiendaElectronica>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct EliminarAccesorio<'info> {

    #[account(mut, has_one = owner)]
    pub tienda: Account<'info, TiendaElectronica>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct CambiarDisponibilidad<'info> {

    #[account(mut, has_one = owner)]
    pub tienda: Account<'info, TiendaElectronica>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerAccesorios<'info> {

    pub tienda: Account<'info, TiendaElectronica>,
}