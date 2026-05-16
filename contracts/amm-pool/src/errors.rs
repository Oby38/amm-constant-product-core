use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PoolError {
    AlreadyInitialized = 1,
    InvalidAmount = 2,
    InvalidToken = 3,
    InsufficientLiquidity = 4,
    InsufficientBalance = 5,
    InsufficientOutput = 6,
    SlippageExceeded = 7,
}
