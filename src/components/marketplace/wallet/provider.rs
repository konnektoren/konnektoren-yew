use super::*;

pub trait WalletProvider: Clone + PartialEq {
    fn connect(&self) -> impl Future<Output = Result<WalletConnection, String>>;
    fn disconnect(&self) -> impl Future<Output = Result<WalletConnection, String>>;
    fn get_balance(&self, token: &Token) -> impl Future<Output = Result<WalletBalance, String>>;
    fn send_payment(
        &self,
        connection: &WalletConnection,
        recipient: &str,
        amount: u64,
        token: &Token,
    ) -> impl Future<Output = Result<String, String>>;
    fn fetch_token_price(&self, token: &Token) -> impl Future<Output = Result<f64, String>>;
    fn is_connected(&self) -> bool;
    fn get_network(&self) -> Network;
    fn render_ui(
        &self,
        connection: Option<WalletConnection>,
        on_connect: Option<yew::Callback<WalletConnection>>,
        on_update: Option<yew::Callback<Self>>,
    ) -> yew::Html;
}
