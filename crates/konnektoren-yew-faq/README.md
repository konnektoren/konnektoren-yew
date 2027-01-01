# konnektoren-yew-faq

FAQ list, search and page components for Konnektoren applications.

`konnektoren-yew` re-exports this crate as `konnektoren_yew::faq` with its `faq`
feature (on by default). `use_faq_data` loads `faqs.yml` through the asset loader
at runtime, and `LazyFaqSearch` builds its index on the first search.

Enable `csr` for browser rendering. Styles: `styles/crates/faq/faq.css`.
