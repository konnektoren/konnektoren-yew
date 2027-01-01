# Konnektoren-Yew

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Component Catalog](https://img.shields.io/badge/Component%20Catalog-📄-blue)](https://konnektoren.github.io/konnektoren-yew/catalog.html)

**Konnektoren-Yew** is the interactive web frontend for the Konnektoren language learning platform. Built with Rust and Yew, it provides a performant and type-safe user interface for engaging grammar challenges, vocabulary exercises, and learning tools. This repository focuses on the UI components and their integration with the `konnektoren-core` logic.

## ✨ Features

*   **Interactive Challenges:** Multiple choice, gap fill, ordering, and contextual choice exercises.
*   **Dynamic UI:** Components for profiles, progress, achievements, and game maps.
*   **Internationalization (i18n):** Full support for multiple languages with a flexible translation system.
*   **Theming & Design Modes:** Switch between light/dark themes and desktop/mobile layouts, with automatic mobile/desktop detection.
*   **Component Preview:** Integrated `yew-preview` for isolated component development and testing.
*   **Component Catalog:** Auto-generated static HTML catalog of all components — browsable offline and linkable in PRs.
*   **Progress Persistence:** Uses local storage for saving user progress and settings.
*   **Server-Side Rendering (SSR):** Supports SSR for improved SEO and initial load performance.
*   **Build-time SBOM:** Generates a Software Bill of Materials for enhanced supply chain security.
*   **Optional Integrations:**
    *   **Chat:** Real-time chat functionality.
    *   **Marketplace:** Web3 wallet integration (TON, Solana) for in-app purchases.
    *   **Google Drive Backup:** User data backup and restore.
    *   **Text-to-Speech:** Read aloud functionality for challenge content.

## 🚀 Getting Started

To get the project up and running for development or to build for production.

### Prerequisites

*   [Rust toolchain](https://www.rust-lang.org/tools/install) (latest stable recommended)
*   [Just](https://github.com/casey/just) (a command runner, similar to Make)

### Setup

Install the necessary `cargo` tools and Rust target:

```bash
just setup
```

### Development Server

Start a local development server with hot-reloading. This will enable client-side rendering (CSR) and the `yew-preview` feature, useful for developing individual components.

```bash
just serve
```

`just preview` does the same; the app is the component preview gallery.

Then, open your browser to `http://localhost:8080`.

### Building for Release

To create a production-ready static build, including Static Site Generation (SSG) for SEO:

```bash
just build
```
The output will be generated in the `dist/` directory.

### Component Catalog

Generate a self-contained HTML file showing every component with all its variants and test cases:

```bash
# Full build (compiles CSS via trunk, then generates catalog)
just catalog

# Fast path — reuse CSS already in dist/ from a previous build
just catalog-quick
```

The catalog is written to `dist/catalog.html` and is also deployed automatically to GitHub Pages on every push to `main`:

🔗 **[konnektoren.github.io/konnektoren-yew/catalog.html](https://konnektoren.github.io/konnektoren-yew/catalog.html)**

### Running the SSR Server (Optional)

You can run a local server that demonstrates server-side rendering of individual components:

```bash
just server
```
Visit `http://localhost:3000` in your browser.

## 🧪 Testing

Run all types of tests:

```bash
just test
```

### Unit & Integration Tests

Run Rust unit and integration tests:

```bash
just test-cargo
```

### WebAssembly Tests

Run headless browser tests for WebAssembly code (requires Firefox):

```bash
just test-wasm
```

### Internationalization Completeness Check

Check for missing translations across supported languages, in the library and its crates
(requires [k9n](https://gitlab.com/konnektoren/konnektoren-tools)):

```bash
just test-i18n
```

### Style Completeness Check

Runs with `just test-cargo`. It fails for a component style that no component uses, and for a
BEM class without a style. Known findings are listed in `tests/fixtures/styles/`; after
fixing some, update the lists:

```bash
UPDATE_STYLE_BASELINE=1 cargo test --test style_completeness
```

## 🧹 Maintenance

*   **Clean build artifacts:** `just clean`
*   **Format code:** `just fmt`
*   **Check formatting:** `just fmt-check`
*   **Lint code:** `just lint` (runs `clippy` on the browser and server-side builds with warnings as errors)
*   **Check everything:** `just check` (formatting, lint and tests)
*   **Release:** `just release`, see [RELEASING.md](RELEASING.md)
*   **Update dependencies:** `just update`

## 📦 Project Structure

```
konnektoren-yew/
├── assets/                  # Static assets (images, i18n files, custom challenge resources)
├── src/
│   ├── app.rs               # Main Yew application for Client-Side Rendering (CSR)
│   ├── app_ssr.rs           # Main Yew application for Server-Side Rendering (SSR)
│   ├── bin/                 # Executable binaries (server, ssg, catalog)
│   │   ├── catalog.rs       # Generates static HTML component catalog
│   │   ├── server.rs        # Axum server for SSR demonstration
│   │   └── ssg.rs           # Static Site Generation tool
│   ├── components/          # Reusable Yew UI components (structured by domain)
│   │   ├── ads/
│   │   ├── analytics/
│   │   ├── challenge/
│   │   ├── certificates/
│   │   ├── marketplace/
│   │   ├── map/
│   │   ├── navigation/
│   │   ├── profile/
│   │   ├── settings/
│   │   └── ...              # Other generic components
│   ├── effects/             # UI-specific effects (e.g., animations, text-to-speech)
│   ├── i18n/                # Internationalization logic and utilities
│   ├── managers/            # Connects components to global state; the components live in components/
│   ├── model/               # Application-specific data structures
│   ├── providers/           # Yew Context Providers for global state and dependency injection
│   ├── repository/          # Data persistence layer (local storage, GDrive, traits)
│   ├── tools/               # Utility functions (e.g., HTTP tracing)
│   └── lib.rs               # Crate root, defines public modules and prelude
├── build.rs                 # Custom build script (versioning, SBOM)
├── Cargo.toml               # Project dependencies and features
├── justfile                 # Task automation scripts
└── README.md                # This file
```

## 🏗️ Architecture Highlights

Konnektoren-Yew is designed with a layered architecture:

*   **Presentation Layer (`components/`):** Yew components responsible for rendering the UI and handling user interactions. They receive data via props or consume contexts from providers.
*   **Application Layer (`managers/`, `providers/`, `model/`, `i18n/`):** Manages application-specific logic, state, and services. Providers inject dependencies and share state across the component tree. Managers interact with these providers to coordinate more complex UI behaviors.
*   **Domain/Core Layer (`konnektoren-core` crate - external):** Contains the core business logic, game mechanics, challenge definitions, and domain models, independent of the UI framework.
*   **Infrastructure Layer (`repository/`, `tools/`):** Handles external concerns like data persistence (local storage, cloud backups), network communication, and utility functions.

This separation promotes maintainability, testability, and scalability.

## Design Provider

`DesignProvider` exposes two related pieces of state:

*   `use_design()` returns the effective `Design` used by components such as navigation.
*   `use_design_mode()` returns the configuration: `Auto` or `Fixed(Design)`.

The provider resolves the effective design in this order:

1.  `forced` prop on `DesignProvider`, for app-level hard overrides.
2.  Explicit `<body class="design-*">` from HTML or an SSG template.
3.  Persisted user setting from `localStorage` key `konnektoren.design.mode`.
4.  Automatic detection.

Automatic detection uses the `mobile_breakpoint` prop, defaulting to `768`, and listens to media-query changes, window resize, and orientation changes. It also checks the physical screen width so mobile devices still get `Design::Mobile` if a page forgets the standard viewport meta tag.

`SelectDesign` cycles through `Auto`, `Desktop`, and `Mobile` by default. In `Auto`, the label shows the current effective design, for example `Auto (Mobile Design)`. Provider-written body classes are marked as managed, so a provider remount does not accidentally turn auto detection into a fixed body configuration.

Apps should include:

```html
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
```

### Component Example

Use `use_design()` when the component structure differs between desktop and mobile. Keep the shared root class stable, and add a BEM modifier for design-specific styling:

```rust
use crate::model::Design;
use crate::providers::use_design;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct LessonToolbarProps {
    pub title: String,
    pub on_back: Callback<MouseEvent>,
}

#[function_component(LessonToolbar)]
pub fn lesson_toolbar(props: &LessonToolbarProps) -> Html {
    let design = use_design();
    let is_mobile = matches!(*design, Design::Mobile);

    let root_class = classes!(
        "lesson-toolbar",
        is_mobile.then_some("lesson-toolbar--mobile"),
        (!is_mobile).then_some("lesson-toolbar--desktop"),
    );

    if is_mobile {
        html! {
            <header class={root_class}>
                <button class="lesson-toolbar__icon-button" onclick={props.on_back.clone()}>
                    <i class="fas fa-arrow-left lesson-toolbar__icon"></i>
                </button>
                <h1 class="lesson-toolbar__title">{ &props.title }</h1>
            </header>
        }
    } else {
        html! {
            <header class={root_class}>
                <button class="lesson-toolbar__button" onclick={props.on_back.clone()}>
                    <i class="fas fa-arrow-left lesson-toolbar__icon"></i>
                    <span>{ "Back" }</span>
                </button>
                <h1 class="lesson-toolbar__title">{ &props.title }</h1>
                <div class="lesson-toolbar__actions"></div>
            </header>
        }
    }
}
```

```css
.lesson-toolbar {
    @apply flex items-center gap-3 bg-base-100 text-base-content border-b border-base-200;
}

.lesson-toolbar--desktop {
    @apply min-h-16 px-6;
}

.lesson-toolbar--mobile {
    @apply min-h-14 px-3;
}

.lesson-toolbar__title {
    @apply text-adaptive-base font-semibold truncate;
}

.lesson-toolbar--desktop .lesson-toolbar__title {
    @apply flex-1;
}

.lesson-toolbar--mobile .lesson-toolbar__title {
    @apply flex-1 text-center;
}

.lesson-toolbar__button {
    @apply btn btn-ghost gap-2;
}

.lesson-toolbar__icon-button {
    @apply btn btn-ghost btn-square;
}

.lesson-toolbar__icon {
    @apply transition-transform duration-300;
}

.lesson-toolbar__button:hover .lesson-toolbar__icon,
.lesson-toolbar__icon-button:hover .lesson-toolbar__icon {
    @apply scale-110;
}

.lesson-toolbar__actions {
    @apply flex min-w-24 justify-end gap-2;
}
```

## Manifest-driven game loader preview

Run `env -u NO_COLOR trunk serve --features csr,yew-preview`, open
<http://localhost:8080> and select **Game → GameLoaderPreview → Default**.

The preview uses `konnektoren_platform::game_loader::GameLoader` with the small
embedded catalogue in `assets/konnektoren.manifest.yml`. Level metadata is fetched
from `assets/challenges/level_preview.yml` on mount. Dataset loading starts only
when you select an entry:

- **Konnektoren (embedded)** uses core's existing embedded dataset.
- **Multiple Choice (HTTP)** fetches `assets/challenges/multiple_choice.yml`.
- **Preload game** explicitly loads all referenced content and reports level and
  unique dataset counts. The resulting assets share the same cache as the
  selected challenge.

`GameLoaderHandle` is a stable, cloneable Yew handle for a platform loader. Pass
`loader={handle.clone()}` to `AssetChallenge` to share its cache across components.
The platform loader owns parsing and content-ID validation; Yew no longer has a
separate challenge YAML parser. `config.challenge` must match the dataset's ID.
Source paths are relative to the asset root and use `challenges/...`; the preview
adapts core's flat embedded keys to this namespace and explicitly maps the
`multiple-choice` ID to the existing `multiple_choice.yml` filename.

## Multiple-choice challenge preview

Run `env -u NO_COLOR trunk serve --features csr,yew-preview` and open
<http://localhost:8080>. Select **Challenge → Multiple Choice (Embedded + HTTP) → Default**.
Both variants use one ordered source chain: `konnektoren_core::assets::DEFAULT_ASSETS`
first, then HTTP from `/assets/` for paths missing from the embedded source.

- **Default** loads `assets/challenges/multiple_choice.yml` via HTTP. This sample
  is not embedded in WASM; selecting it triggers the first request.
- **Embedded** loads `konnektoren.yml` from core's embedded defaults, without an
  HTTP request. No duplicate of that file is copied into Yew's assets folder.

Loader controls remain available:

- **Load again** reuses the parsed asset cache of the mounted component.
- **Clear cache and reload** invalidates that entry and fetches again. Edit the
  served YAML to try new questions without rebuilding the WASM. Browser HTTP
  caching still applies; disable cache in DevTools when testing edits.
- **Missing file** and **Invalid dataset** demonstrate errors and retry.

Use the same component in a normal CSR application beneath `I18nProvider`:

```rust,ignore
use konnektoren_yew::components::AssetChallenge;

html! {
    <AssetChallenge asset_path="challenges/multiple_choice.yml" config={challenge_config} />
}
```

`config` selects tasks and variant and supplies challenge metadata. Without a
`source` or `loader` prop, the component uses HTTP and `base_url` defaults to `/assets/`;
absolute HTTP(S) asset URLs also work. To use a combined or custom source, pass
`source={ChallengeSource::new(source)}`. The source defines its own paths and HTTP
base URL; `base_url` configures only the default HTTP source. Clone an existing
`ChallengeSource` handle when re-rendering to preserve its identity and cache.
`on_command`, `on_event` and `language` are forwarded to the normal challenge renderer.
A supplied `loader` takes precedence over `source` and `base_url`. Loading starts
on mount or when the loader, source, content ID, asset path or base URL changes.
Without a shared loader, unmounting releases the component's cache. Loader diagnostics and reload buttons appear
only with `show_loader_controls={true}`.

The Cargo patches currently select the updated sibling `../konnektoren-rs`
checkout. Remove the patch section after its loader changes are pushed to the
configured git branch. Trunk copies `assets/` into the served directory; keep
that copy step in deployments using this component.

### Application build and dependency information

`AppVersionComponent` accepts a `version` and an `AppBuildInfo` through its
`build_info` prop. Populate the fields from the application's own build script;
without an override, the component retains the library's build metadata.

`AppDependenciesComponent` accepts CycloneDX JSON through its optional `sbom_json`
prop. This rendering API is available without the `sbom` feature. Generate the
inventory in the consuming application with `cargo cyclonedx`, then embed it:

```rust,ignore
html! {
    <AppDependenciesComponent
        sbom_json={include_str!("../assets/build/dependencies.json")}
    />
}
```

When `sbom_json` is omitted, the component uses the existing library SBOM generated
by the `sbom` feature, or an empty inventory when that feature is disabled.

### Lazy credits and license files

`LicenseCredits` loads a `CreditsCatalog` YAML manifest through the existing
`AssetServer`. Pass a URL, embedded, filesystem or layered `SourceLayer` and the
manifest path within that source. `base_url` supplies the matching public root for
links that open license files directly.

```rust,ignore
use konnektoren_asset_loader::{AssetCollection, UrlSource};
use konnektoren_yew::components::LicenseCredits;
use std::rc::Rc;

#[derive(AssetCollection)]
#[asset(folder = "assets")]
struct AppAssets;

html! {
    <LicenseCredits
        source={Rc::new(UrlSource::new("/")) as Rc<dyn konnektoren_asset_loader::SourceLayer>}
        manifest={AppAssets::asset_path("credits.yml")}
        base_url="/"
    />
}
```

The manifest contains `groups`, each with an `id`, `name`, `credits` and optional
`notes`. A credit has an `id`, `name`, optional `description` paragraphs, `links`
(`name` and `url`) and `licenses` (`name` and `file`). See
[`assets/credits.example.yml`](assets/credits.example.yml). Text fields are passed
through i18n; product names can use its plain-text fallback. File paths are
relative to the source root, even when the manifest is in a subfolder.

Only the manifest loads on mount. Group contents mount on opening, and each
license file loads only when its own disclosure is opened. Parsed files are cached
for the component's lifetime. Failed requests offer retry and a direct-file link.
License contents render as escaped plain text. SSR renders a loading placeholder;
loading begins in the hydrated client. The preview uses an embedded source.

The optional `styles/vendors.css` CDN imports have their own reusable catalog at
`assets/vendor-credits.yml`. Include it when those vendor styles are used; apps
that provide their own fonts or icon assets can omit it. The catalog links to the
upstream license texts, so it does not fetch or redistribute those texts.
