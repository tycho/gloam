# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.7.10](https://github.com/tycho/gloam/compare/0.7.9...0.7.10) - 2026-12-30

### Other

- *(deps)* bump rustsec/audit-check
- move model.rs test module to end of file
- *(cargo)* update locked dependencies
- update bundled specs, headers, and provenance
- update bundled specs, headers, and provenance
- *(cargo)* update locked dependencies

## [0.7.9](https://github.com/tycho/gloam/compare/0.7.8...0.7.9) - 2026-12-07

### Added

- *(ci)* build the examples in the bundled-spec update workflow
- *(ci)* skip update-bundled build if bundles don't change
- warn when a requested extension cannot be generated

### Fixed

- *(ci)* add all SDL-related dependencies to update-bundled build test
- *(examples)* check for `VK_KHR_portability_subset` by name

### Other

- *(examples)* bump SDL3 tag version
- *(cargo)* update locked dependencies
- update bundled specs, headers, and provenance

## [0.7.8](https://github.com/tycho/gloam/compare/0.7.7...0.7.8) - 2026-11-27

### Other

- *(cargo)* update locked dependencies
- update bundled specs, headers, and provenance

## [0.7.7](https://github.com/tycho/gloam/compare/0.7.6...0.7.7) - 2026-11-19

### Other

- *(deps)* bump rusqlite from 0.41.1 to 0.43.0
- *(cargo)* update dependencies
- update bundled specs, headers, and provenance

## [0.7.6](https://github.com/tycho/gloam/compare/0.7.5...0.7.6) - 2026-11-09

### Fixed

- *(rust)* emit opaque types for undefined struct tags in Vulkan

### Other

- update bundled specs, headers, and provenance

## [0.7.5](https://github.com/tycho/gloam/compare/0.7.4...0.7.5) - 2026-10-26

### Added

- *(examples)* AppKit/Metal surface support in vk-cube-rs

### Fixed

- *(c)* find the Vulkan SDK loader on macOS without DYLD_LIBRARY_PATH

### Other

- update bundled specs, headers, and provenance

## [0.7.4](https://github.com/tycho/gloam/compare/0.7.3...0.7.4) - 2026-10-25

### Other

- *(cargo)* upgrade minijinja to v3
- update bundled specs, headers, and provenance
- *(cargo)* update dependencies

## [0.7.3](https://github.com/tycho/gloam/compare/0.7.2...0.7.3) - 2026-10-07

### Other

- update bundled specs, headers, and provenance
- *(cargo)* update depdendencies

## [0.7.2](https://github.com/tycho/gloam/compare/0.7.1...0.7.2) - 2026-09-10

### Fixed

- *(provenance)* bound request phases, repair corrupt cache rows, hermetic corrupt-cache test

### Other

- update bundled specs, headers, and provenance

## [0.7.1](https://github.com/tycho/gloam/compare/0.7.0...0.7.1) - 2026-09-04

### Other

- update bundled specs, headers, and provenance

## [0.7.0](https://github.com/tycho/gloam/compare/0.6.0...0.7.0) - 2026-08-17

### Added

- [**breaking**] scope-exact Vulkan extension detection and a probe API
- capture Vulkan extension scope in the resolver
- *(examples)* adopt the Vulkan probe API for extension checks and device selection
- *(examples)* implement GL 3.3 -> GLES 3.0 fallback

### Other

- document the Vulkan extension probe API and scope-exact flags
- update bundled specs, headers, and provenance
- *(cargo)* update dependencies
- *(doc)* fix some incorrect README statements

## [0.6.0](https://github.com/tycho/gloam/compare/0.5.2...0.6.0) - 2026-07-29

### Added

- *(generator)* add Rust backend implementation
- *(examples)* add C and Rust vk-cube examples
- *(bundled)* embed specs/headers as DEFLATE blobs (~6 MiB smaller binary)

### Other

- add C and Rust loader consumer guides
- regenerate example trees in the weekly bundled-update workflow
- *(ci)* skip running certain workflows on non-GitHub hosting
- *(ci)* run `cargo hack` with --feature-powerset flag
- *(cargo)* bump rust-version to 1.95

## [0.5.2](https://github.com/tycho/gloam/compare/0.5.1...0.5.2) - 2026-07-24

### Added

- *(examples)* SDL3 GL triangle and headless Vulkan info examples

### Other

- *(provenance)* swap reqwest for ureq (rustls+ring, drop aws-lc)

## [0.5.1](https://github.com/tycho/gloam/compare/0.5.0...0.5.1) - 2026-07-20

### Other

- update bundled specs, headers, and provenance

## [0.5.0](https://github.com/tycho/gloam/compare/0.4.13...0.5.0) - 2026-07-20

### Added

- feat!(provenance): ANGLE sourced from its canonical chromium.googlesource.com repo
- *(provenance)* multi-endpoint clusters with ordered transport fallback
- *(provenance)* fetch content via raw.githubusercontent.com
- *(provenance)* ETag conditional requests for branch-ref resolution
- source glsl_exts.xml from the gloam-registry repository
- [**breaking**] drop the tag-derived describe from upstream provenance
- *(diag)* GLOAM_DEBUG=1 traces network, cache, and resolve activity
- [**breaking**] require canonical GL profile names (core | compatibility)
- [**breaking**] standardize generated naming on canonical short API names
- *(xtask)* add `regen` command for regenerating downstream trees
- *(generate)* implicit provenance baseline from the output tree's manifest

### Fixed

- *(provenance)* honest hint when bundled content misses in no-fetch builds
- *(generate)* end generated files with exactly one trailing newline
- *(provenance)* halve the HEAD TTL to 12h to dodge the daily-CI race
- *(diag)* endpoint-failover warning respects --quiet
- *(generate)* emit the GLES1-only extension query for gles1 builds
- *(parse)* harden extract_base_type and rewrite_line_comments
- validate manifest schema_version on the --lock contract path
- *(provenance)* propagate network errors in describe() instead of degrading
- *(provenance)* verify blob content hashes at every cache and fetch boundary
- *(resolve)* error out when a required command is missing from the spec

### Other

- *(cargo)* update dependencies
- *(provenance)* supplemental_keys comment reflects all supported= mixes
- *(generate)* emit the driver extension query once per body shape
- NodeExt XML helpers, IndexSet sets, command_line extraction
- *(ir)* delete dead IR fields and their struct-level dead_code allows
- *(resolve)* unify build_feature_sets merged/non-merged branches
- *(resolve)* fixture-built unit tests for selection and ordering
- *(resolve)* unified Protect type on all resolved items
- *(resolve)* deduplicate the selection passes' shared derivations
- *(resolve)* split resolve_feature_set into honest phases
- *(generate)* grouped views borrow from the FeatureSet flat arrays
- migrate C naming policy from resolve to the RenderModel
- *(generate)* precompute bootstrap command lookups in RenderModel
- *(generate)* move protection grouping into a RenderModel
- *(resolve)* unify the extension-derived protection builders
- *(cleanup)* 'cargo fmt' and 'cargo clippy --fix'
- *(provenance)* run-scoped SourceStore replaces per-call LoadCtx
- integration coverage for gloam lock and --lock reproduction
- *(provenance)* stop redundantly re-seeding the bundle on every resolve
- remove Spec::from_name, dead since RawSpec carries a typed Spec
- *(templates)* hoist repeated computed names into set variables
- *(templates)* extract repeated load-path blocks in source.c.j2
- *(templates)* extract loader Unload/Reset quad into a macro
- *(templates)* route per-spec signature tails through extra_load_* macros
- *(templates)* add AND-form group_protect_begin/end guard macros
- *(templates)* remove dead macros and dead spec-name list tests
- *(parse)* one malformed-input policy behind a Diag handle
- replace stringly-typed type categories with a TypeCategory enum
- [**breaking**] introduce typed Api/Spec identity layer
- re-bless golden snapshots in the weekly bundle-update PR
- add golden snapshot tests for generated output
- *(tests)* extract shared integration-test harness into tests/common

## [0.4.13](https://github.com/tycho/gloam/compare/0.4.12...0.4.13) - 2026-07-10

### Added

- *(lock)* keep previous commit for repos whose pinned content is unchanged

### Other

- *(cargo)* update all dependencies

## [0.4.12](https://github.com/tycho/gloam/compare/0.4.11...0.4.12) - 2026-07-03

### Fixed

- *(cargo)* roll back rusqlite to 0.39 for rust 1.88 compat

### Other

- update bundled specs, headers, and provenance
- *(cargo)* update all dependencies

## [0.4.11](https://github.com/tycho/gloam/compare/0.4.10...0.4.11) - 2026-06-04

### Other

- *(readme)* document gloam lock, --lock, and provenance

## [0.4.10](https://github.com/tycho/gloam/compare/0.4.9...0.4.10) - 2026-06-04

### Added

- Source provenance tracking. Generated loaders now record exactly which
  upstream sources produced them — each file's repository, `git describe`
  version, upstream commit, and git blob hash. This appears in the generated
  file headers, in `gloam --version`, and in a new machine-readable manifest.
- `.gloam/manifest.json` is written to every output tree: a deterministic,
  pretty-printed bill of materials (gloam version/commit, the source provenance
  pin set, and a per-file git-blob hash for every generated and copied file).
  It contains no timestamps — identical inputs and gloam version produce
  byte-identical output.
- `--lock <manifest>` regenerates against the provenance recorded in a previous
  manifest, for reproducible output. A locked regeneration with otherwise
  identical arguments is byte-identical to the original. Missing provenance is
  refused with actionable guidance.
- `gloam lock` subcommand writes a provenance-only snapshot manifest pinning
  every supported upstream source, for later reuse with `--lock`.
- `gloam --version` now lists the embedded bundle's provenance, grouped by
  repository. `-V` keeps the short one-line form.
- xxHash (BSD-2-Clause) attribution is now included in generated headers, since
  `xxhash.h` ships with every loader.

### Changed

- The generated file header was restructured: a `git describe`-style gloam
  version line, the reproducing command line, the extension summary, one
  copyright notice per contributing rights holder (Khronos repositories collapse
  to a single Apache-2.0 notice), a repository-grouped upstream-sources block,
  and an emphatic `DO NOT EDIT` footer. **Downstream consumers will see a
  one-time large diff in generated headers.**
- `--fetch` now resolves sources through the GitHub API (to capture provenance)
  rather than `raw.githubusercontent.com`, and caches fetched content locally
  (`<cache-dir>/gloam/cache.sqlite`) across runs. Set `GITHUB_TOKEN` to lift the
  API rate limit.
- `--api` is now optional — required only for generation, not for `gloam lock`.

### Fixed

- *(gl)* A `gl:core` (or any non-GLES GL) loader no longer falsely claims to
  include ANGLE extensions. ANGLE's GLES extension XML is now merged — and
  attributed — only when a GLES API is requested, and a GL loader never
  references the EGL ANGLE file (nor vice versa).

### Other

- Refreshing the bundled specs/headers now also records their provenance
  (`bundled/provenance.json`) via a new `cargo xtask bundle` task, which fetches
  through gloam's own acquisition path; `scripts/fetch_bundled.sh` is a thin
  wrapper over it.

## [0.4.9](https://github.com/tycho/gloam/compare/0.4.8...0.4.9) - 2026-05-08

### Other

- cargo update
- update bundled XML specs and headers

## [0.4.8](https://github.com/tycho/gloam/compare/0.4.7...0.4.8) - 2026-04-08

### Fixed

- *(c)* only define XXH_VECTOR if it's not already defined

### Other

- cargo update
- update bundled XML specs and headers

## [0.4.7](https://github.com/tycho/gloam/compare/0.4.6...0.4.7) - 2026-04-02

### Fixed

- *(vulkan)* ensure we don't leak handle on double-gloamVulkanInitialize

### Other

- *(template)* whitespace fixes for generated C headers
- cargo dependency update
- update bundled XML specs and headers

## [0.4.6](https://github.com/tycho/gloam/compare/0.4.5...0.4.6) - 2026-03-27

### Fixed

- *(vulkan)* make VK_NO_PROTOTYPES only apply to upstream Vulkan headers

## [0.4.5](https://github.com/tycho/gloam/compare/0.4.4...0.4.5) - 2026-03-27

### Fixed

- *(vulkan)* move vk_platform.h to vulkan/vk_platform.h
- *(vulkan)* define VK_NO_PROTOTYPES for --external-headers

### Other

- *(template)* loader template style and ownership cleanup

## [0.4.4](https://github.com/tycho/gloam/compare/0.4.3...0.4.4) - 2026-03-27

### Added

- *(vulkan)* add new --external-headers option for Vulkan

### Fixed

- *(generator)* clean up whitespace usage for function declarations
- *(vulkan)* unbreak loading device functions in enabled-list path
- *(vulkan)* load instance functions when enabling device extensions
- *(c)* use correct naming for gloamVulkanGetInstanceVersion
- *(generator)* ensure trailing newline at end of generated sources

### Other

- *(doc)* ensure documentation matches reality
- *(vulkan)* simplify internals, unify pfn range loading functions

## [0.4.3](https://github.com/tycho/gloam/compare/0.4.2...0.4.3) - 2026-03-26

### Added

- *(c)* implement GetInstanceVersion/GetLoadedInstance/GetLoadedDevice for Vulkan

## [0.4.2](https://github.com/tycho/gloam/compare/0.4.1...0.4.2) - 2026-03-26

### Fixed

- *(fetch)* use correct URL for vk_video headers

## [0.4.1](https://github.com/tycho/gloam/compare/0.4.0...0.4.1) - 2026-03-26

### Added

- *(tests)* add better integration test coverage

### Fixed

- *(c)* Visual Studio warnings about APIENTRY redefinition and implicit int-to-char conversion
- *(c)* build on Visual Studio in C11 mode (enum aliasing)
- *(c)* 'cargo test' from within Cygwin

### Other

- *(doc)* improve README and add contribution guides

## [0.4.0](https://github.com/tycho/gloam/compare/0.3.0...0.4.0) - 2026-03-24

### Added

- *(vulkan)* [**breaking**] remove the --unchecked experiment
- *(vulkan)* [**breaking**] add three-phase enabled-path loader API, simplify public surface

### Fixed

- *(vulkan)* only enumerate instance and device extensions once

## [0.3.0](https://github.com/tycho/gloam/compare/0.2.4...0.3.0) - 2026-03-24

### Added

- *(vulkan)* implement **--unchecked** mode: allows creating a Vulkan loader
  similar to Volk, with no extension or version detection. Many Vulkan users
  prefer to do extension detection themselves, because they need to set up
  various per-extension context creation structures anyway. This version is
  much smaller in terms of binary size (even though we are already very small).
  We're roughly half the size of Volk overall right now.

### Fixed

- *(header)* add protections around VK extension guard macros and extension
  version/name

### Other

- *(bundled)* treat `glsl_exts.xml` in this repo as the canon version, since it
  doesn't exist in any real upstream source. It's just a list of GLSL-only
  extensions that aren't represented in the Khronos XML files.
- *(template)* move extension string hashing to common function
- *(refactoring)* refactored much of the Rust code to be easier to reason about

## [0.2.4](https://github.com/tycho/gloam/compare/0.2.3...0.2.4) - 2026-03-23

### Added

- *(generator)* coalesce consecutive identical #ifdef/#endif blocks in generated header

### Other

- *(c)* ensure 'return'/'break' statements are on their own line

## [0.2.3](https://github.com/tycho/gloam/compare/0.2.2...0.2.3) - 2026-03-23

### Fixed

- *(generator)* simplify concatenated extension construction for EGL
- *(types)* drop 'enum' keyword from enum alias typedefs

## [0.2.2](https://github.com/tycho/gloam/compare/0.2.1...0.2.2) - 2026-03-23

### Added

- *(build)* support building without --fetch enabled
- *(cli)* allow explicit extension names to override --baseline exclusion
- *(cli)* add extension exclusion syntax and --baseline flag

### Fixed

- *(baseline)* exclusion must check all APIs in merged builds
- *(preamble)* ensure sorted order for extension listings

### Other

- *(cleanup)* ensure -std=c99 -Wall compiles with no warnings

## [0.2.1](https://github.com/tycho/gloam/compare/0.2.0...0.2.1) - 2026-03-22

### Added

- *(gen)* replace function name pointer array with blob + offset table
- *(resolve)* optimize PFN array ordering to minimize range fragmentation

### Fixed

- *(build.rs)* ensure detected git repo root is ours

### Other

- add 'cargo hack check' step
- use correct minimum Rust version
- *(ci)* bump rustsec/audit-check to current HEAD

## [0.2.0](https://github.com/tycho/gloam/compare/0.1.7...0.2.0) - 2026-03-22

### Removed

- [**breaking**] Removing incomplete and untested Rust loader generator.
  I hadn't been building and testing around the Rust output target, and I don't
  want to keep shipping code that I am not using or testing myself. If someone
  wants to implement a Rust loader generator using some of the same principles
  from the C loader generator, contributions would be welcome.

### Fixed

- *(build)* Try to fix version numbering in release builds.

### Other

- remove LICENSE.asc, add Apache license

## [0.1.7](https://github.com/tycho/gloam/compare/0.1.6...0.1.7) - 2026-03-21

### Added

- *(resolve)* tag extensions with selection reason, show in preamble
- *(gen)* add copyright and provenance preamble to generated files
- *(build)* embed git version info at build time

### Fixed

- *(resolve)* follow extension-to-extension dependencies

### Other

- *(cleanup)* fix some clippy warnings

## [0.1.6](https://github.com/tycho/gloam/compare/0.1.5...0.1.6) - 2026-03-21

### Fixed

- *(vulkan)* ensure we use the proper spec name in the generated file
- *(resolve)* avoid double-inclusion of dependent headers
- *(vulkan)* ensure we include the vk_video headers we need
- *(cli)* treat `--api vk=` and `--api vulkan=` as equivalent
- *(tests)* add test coverage for vulkan generation
- *(fetch)* fall back to bundled file for unmatched upstream URLs
- *(resolve)* algorithmic and readability improvements
- *(tests)* ensure that 'compatibility' profile has features we expect
- *(tests)* check for version and extension support macros

## [0.1.5](https://github.com/tycho/gloam/compare/0.1.4...0.1.5) - 2026-03-21

### Fixed

- *(gl)* use GL_NUM_EXTENSIONS constant instead of magic value
- *(header)* add missing version/extension compile-time guard macros
- *(cli)* make CLI argument descriptions slightly more clear

### Other

- *(c)* fix some generated formatting issues

## [0.1.4](https://github.com/tycho/gloam/compare/0.1.3...0.1.4) - 2026-03-21

### Fixed

- *(doc)* use correct syntax for --predecessors and --promoted examples
- *(doc)* update README to reflect new command line arguments

### Other

- *(github)* use correct branch name for CI workflow
- *(tests)* add tests for --promoted and --predecessors

## [0.1.3](https://github.com/tycho/gloam/compare/0.1.2...0.1.3) - 2026-03-21

### Added

- *(resolve)* add --promoted and --predecessors extension selection flags

### Fixed

- *(resolve)* include enums in predecessor check too
- *(resolve)* seed req_types from command parameter types for Vulkan

## [0.1.2](https://github.com/tycho/gloam/compare/0.1.1...0.1.2) - 2026-03-20

### Fixed

- *(resolve)* avoid removing enums needed by extensions

### Other

- *(cargo)* update rustls-webpki dependency

## [0.1.1](https://github.com/tycho/gloam/compare/0.1.0...0.1.1) - 2026-03-20

### Fixed

- *(c-generator)* add missing xxhash.h dependency to include tree

### Other

- *(ci)* add rust format checking
