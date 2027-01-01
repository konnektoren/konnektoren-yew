# konnektoren-yew-history

Searchable, filterable and sortable history pages for Konnektoren applications.

`konnektoren-yew` re-exports this crate as `konnektoren_yew::history` with its
`history` feature (on by default). Apps implement the `History` trait to describe
a page; the crate renders it.

Enable `csr` or `ssr` for the corresponding rendering mode, and `challenge` to
show challenge attempts as history items.
