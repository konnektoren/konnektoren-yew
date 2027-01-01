use super::Token;
use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct TokenSelectorProps {
    pub tokens: Vec<Token>,
    pub selected_token: Option<Token>,
    pub on_select: Callback<Token>,
}

#[function_component(TokenSelector)]
pub fn token_selector(props: &TokenSelectorProps) -> Html {
    html! {
        <div class="token-selector">
            <div class="token-selector__list">
                {for props.tokens.iter().map(|token| {
                    let selected = props.selected_token.as_ref() == Some(token);
                    let on_click = {
                        let token = token.clone();
                        let on_select = props.on_select.clone();
                        Callback::from(move |_| on_select.emit(token.clone()))
                    };
                    html! {
                        <button
                            class={classes!("token-selector__button", if selected { "selected" } else { "" })}
                            onclick={on_click}
                        >
                            <div class="token-selector__token-display">
                                <div class="token-selector__image">
                                    <img src={token.image_url.clone()} alt={token.symbol.clone()} />
                                </div>
                                <div class="token-selector__info">
                                    <span class="token-selector__name">{&token.name}</span>
                                    <span class="token-selector__symbol">{&token.symbol}</span>
                                </div>
                            </div>
                        </button>
                    }
                })}
            </div>
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use crate::components::marketplace::wallet::{Network, TokenType};
    use yew_preview::prelude::*;

    #[cfg(feature = "csr")]
    const NETWORK: Network = Network::Ton;
    #[cfg(all(feature = "solana", not(feature = "csr")))]
    const NETWORK: Network = Network::Solana;
    #[cfg(not(any(feature = "csr", feature = "solana")))]
    const NETWORK: Network = Network::Placeholder;

    fn token(name: &str, symbol: &str, token_type: TokenType) -> Token {
        Token {
            name: name.to_string(),
            symbol: symbol.to_string(),
            image_url: "https://cryptologos.cc/logos/toncoin-ton-logo.svg".to_string(),
            contract_address: String::new(),
            decimals: 9,
            network: NETWORK,
            token_type,
        }
    }

    fn props(selected: Option<usize>) -> TokenSelectorProps {
        let tokens = vec![
            token("Toncoin", "TON", TokenType::Native),
            token("Example Token", "EXT", TokenType::Custom),
        ];
        TokenSelectorProps {
            selected_token: selected.map(|index| tokens[index].clone()),
            tokens,
            on_select: Callback::noop(),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: TokenSelector,
        default_props: props(None),
        variants: [
            ("Selected", props(Some(0))),
        ],
        tests: [
            ("Has selector wrapper", has_class("token-selector")),
            ("Has one button per token", Matcher::ElementCount("button".into(), 2)),
            ("Shows token names", has_text("Toncoin"), has_text("Example Token")),
        ]
    );
}
