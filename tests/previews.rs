//! Renders every preview of the gallery and runs its test cases on every variant.
//!
//! Run with: `just test-previews`

mod providers;

use konnektoren_yew::app::preview_groups;
use providers::Providers;

#[tokio::test]
async fn previews_render_and_pass_their_test_cases() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for group in preview_groups() {
        for item in group.components {
            for (variant, content) in item.render {
                let props = yew::html::ChildrenProps { children: content };
                let html = yew::LocalServerRenderer::<Providers>::with_props(props)
                    .hydratable(false)
                    .render()
                    .await;
                for test_case in &item.test_cases {
                    checked += 1;
                    for matcher in test_case.run(&html).matchers {
                        if !matcher.passed {
                            failures.push(format!(
                                "{} / {} [{variant}] {}: {}",
                                group.name, item.name, test_case.name, matcher.description
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("{checked} checks");
    assert!(checked > 0, "no preview has test cases");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
