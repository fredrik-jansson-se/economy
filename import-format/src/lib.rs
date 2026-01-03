#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Transaction {
    /// Date of transaction
    pub date: chrono::NaiveDate,
    /// Other party in the transaction (payer or payee)
    pub party: String,
    /// amount
    pub amount: f32,
}

pub type Transactions = Vec<Transaction>;

// TODO: Fix error handling
pub fn store_transactions<W: std::io::Write>(w: W, transactions: &Transactions) {
    serde_json::to_writer(w, transactions).expect("Serialize transactions");
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Account {
    name: String,
    initial_balance: f32,
}
