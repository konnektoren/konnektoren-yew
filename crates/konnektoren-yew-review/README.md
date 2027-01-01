# konnektoren-yew-review

Challenge reviews for Konnektoren applications: star ratings, an optional comment
and the average rating.

The host app provides a `ReviewClient`, which sends the reviews, and the
translated `ReviewLabels`. With the `web-analytics` feature, the form reports
submitted and failed reviews; comment text is never tracked.

Enable `csr` for browser rendering. Styles: `styles/crates/review/review.css`.
