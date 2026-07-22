#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, String, Vec};

/// A single land title record: who owns it, which plot it represents,
/// and when it was first registered on-chain.
#[contracttype]
#[derive(Clone)]
pub struct TitleRecord {
    pub owner: Address,
    pub plot_id: String,
    pub geo_hash: String,
    pub created_at: u64,
}

/// One entry in a title's immutable sale/transfer history.
#[contracttype]
#[derive(Clone)]
pub struct SaleRecord {
    pub from: Address,
    pub to: Address,
    pub price: i128,
    pub timestamp: u64,
}

/// An active or historical mortgage lien placed on a title.
#[contracttype]
#[derive(Clone)]
pub struct MortgageRecord {
    pub lender: Address,
    pub amount: i128,
    pub active: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    NextId,
    Title(u64),
    History(u64),
    Mortgage(u64),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    TitleNotFound = 3,
    MortgageActive = 4,
    NoMortgage = 5,
    MortgageAlreadyActive = 6,
}

#[contract]
pub struct LandTitleRegistry;

#[contractimpl]
impl LandTitleRegistry {
    /// Sets up the registry with an admin address (e.g. the village cooperative
    /// or land agency) who is the only party authorized to register new titles.
    /// Can only be called once per deployed contract instance.
    pub fn initialize(env: Env, admin: Address) -> Result<(), RegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(RegistryError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextId, &0u64);
        Ok(())
    }

    /// Registers a new land title after the admin (registrar agent) has physically
    /// verified the plot with the landholder. Returns the new title's numeric id.
    pub fn register_title(
        env: Env,
        owner: Address,
        plot_id: String,
        geo_hash: String,
    ) -> Result<u64, RegistryError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RegistryError::NotInitialized)?;
        admin.require_auth();

        let mut next_id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        let title_id = next_id;
        next_id += 1;

        let record = TitleRecord {
            owner,
            plot_id,
            geo_hash,
            created_at: env.ledger().timestamp(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Title(title_id), &record);
        env.storage().instance().set(&DataKey::NextId, &next_id);

        let history: Vec<SaleRecord> = Vec::new(&env);
        env.storage()
            .persistent()
            .set(&DataKey::History(title_id), &history);

        Ok(title_id)
    }

    /// Transfers ownership of a title to a new address. Requires the current
    /// owner's authorization. Blocked while an active mortgage lien exists.
    /// Every successful transfer is appended to the title's on-chain sale history.
    pub fn transfer_title(
        env: Env,
        title_id: u64,
        to: Address,
        price: i128,
    ) -> Result<(), RegistryError> {
        let mut record: TitleRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Title(title_id))
            .ok_or(RegistryError::TitleNotFound)?;

        record.owner.require_auth();

        if let Some(mortgage) = env
            .storage()
            .persistent()
            .get::<DataKey, MortgageRecord>(&DataKey::Mortgage(title_id))
        {
            if mortgage.active {
                return Err(RegistryError::MortgageActive);
            }
        }

        let from = record.owner.clone();
        record.owner = to.clone();
        env.storage()
            .persistent()
            .set(&DataKey::Title(title_id), &record);

        let mut history: Vec<SaleRecord> = env
            .storage()
            .persistent()
            .get(&DataKey::History(title_id))
            .unwrap_or(Vec::new(&env));
        history.push_back(SaleRecord {
            from,
            to,
            price,
            timestamp: env.ledger().timestamp(),
        });
        env.storage()
            .persistent()
            .set(&DataKey::History(title_id), &history);

        Ok(())
    }

    /// Places a mortgage lien on a title, pledging it as loan collateral.
    /// Requires the current owner's authorization. While active, the title
    /// cannot be transferred.
    pub fn create_mortgage(
        env: Env,
        title_id: u64,
        lender: Address,
        amount: i128,
    ) -> Result<(), RegistryError> {
        let record: TitleRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Title(title_id))
            .ok_or(RegistryError::TitleNotFound)?;

        record.owner.require_auth();

        if let Some(existing) = env
            .storage()
            .persistent()
            .get::<DataKey, MortgageRecord>(&DataKey::Mortgage(title_id))
        {
            if existing.active {
                return Err(RegistryError::MortgageAlreadyActive);
            }
        }

        let mortgage = MortgageRecord {
            lender,
            amount,
            active: true,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Mortgage(title_id), &mortgage);
        Ok(())
    }

    /// Releases an active mortgage lien once the loan has been repaid.
    /// Only the lender can release it.
    pub fn release_mortgage(env: Env, title_id: u64) -> Result<(), RegistryError> {
        let mut mortgage: MortgageRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Mortgage(title_id))
            .ok_or(RegistryError::NoMortgage)?;

        mortgage.lender.require_auth();

        if !mortgage.active {
            return Err(RegistryError::NoMortgage);
        }

        mortgage.active = false;
        env.storage()
            .persistent()
            .set(&DataKey::Mortgage(title_id), &mortgage);
        Ok(())
    }

    /// Returns the current owner of a title.
    pub fn get_owner(env: Env, title_id: u64) -> Result<Address, RegistryError> {
        let record: TitleRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Title(title_id))
            .ok_or(RegistryError::TitleNotFound)?;
        Ok(record.owner)
    }

    /// Returns the full title record: owner, plot id, geo hash, creation time.
    pub fn get_title(env: Env, title_id: u64) -> Result<TitleRecord, RegistryError> {
        env.storage()
            .persistent()
            .get(&DataKey::Title(title_id))
            .ok_or(RegistryError::TitleNotFound)
    }

    /// Returns the full ordered sale/transfer history for a title.
    pub fn get_sale_history(env: Env, title_id: u64) -> Vec<SaleRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::History(title_id))
            .unwrap_or(Vec::new(&env))
    }

    /// Returns the current mortgage record for a title, if one exists.
    pub fn get_mortgage(env: Env, title_id: u64) -> Option<MortgageRecord> {
        env.storage().persistent().get(&DataKey::Mortgage(title_id))
    }
}

#[cfg(test)]
mod test;