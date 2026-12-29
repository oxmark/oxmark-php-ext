# Changelog

## [0.7.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.5...v0.7.0) (2026-12-29)


### Features

* **mermaid:** draw diagrams like Mermaid 13 ([#39](https://github.com/oxmark/oxmark-php-ext/issues/39)) ([5313a56](https://github.com/oxmark/oxmark-php-ext/commit/5313a5607aaf348ec8a14e9776590075bbe3ede5))

## [0.6.5](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.4...v0.6.5) (2026-12-29)


### Bug Fixes

* **deps:** require oxmaid 0.7.1 and oxlight 0.3.4 ([#35](https://github.com/oxmark/oxmark-php-ext/issues/35)) ([c638c3f](https://github.com/oxmark/oxmark-php-ext/commit/c638c3fa8af314ade3556a19cd4d53405d8039c4))
* **deps:** require oxmark 0.8.1 ([#38](https://github.com/oxmark/oxmark-php-ext/issues/38)) ([c3585cd](https://github.com/oxmark/oxmark-php-ext/commit/c3585cd49df5c62130566822a060d137e6ab6e4b))

## [0.6.4](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.3...v0.6.4) (2026-12-25)


### Bug Fixes

* bound grammar memory and support PHP 8.6 in the release binaries ([#33](https://github.com/oxmark/oxmark-php-ext/issues/33)) ([af1c9e3](https://github.com/oxmark/oxmark-php-ext/commit/af1c9e35289e7fe5719280de645a041461354648))

## [0.6.3](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.2...v0.6.3) (2026-12-23)


### Bug Fixes

* support glibc 2.28 and later in the Linux binaries ([#30](https://github.com/oxmark/oxmark-php-ext/issues/30)) ([9462fff](https://github.com/oxmark/oxmark-php-ext/commit/9462fffe8649e6610062f2cd2947abc2c55a70b6))

## [0.6.2](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.1...v0.6.2) (2026-12-22)


### Performance Improvements

* update to oxmark 0.8, oxlight 0.3.3 and oxmaid 0.7 ([#28](https://github.com/oxmark/oxmark-php-ext/issues/28)) ([6591ebb](https://github.com/oxmark/oxmark-php-ext/commit/6591ebb7ac1517b29b55d1eba093ac4391fd1860))

## [0.6.1](https://github.com/oxmark/oxmark-php-ext/compare/v0.6.0...v0.6.1) (2026-12-17)


### Performance Improvements

* recognize a known grammar catalog without parsing it again ([#25](https://github.com/oxmark/oxmark-php-ext/issues/25)) ([ca69be6](https://github.com/oxmark/oxmark-php-ext/commit/ca69be627b7ca6ce406c3577005bea2501764e15))

## [0.6.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.5.0...v0.6.0) (2026-12-14)


### Features

* update to oxmark 0.6 with oxmaid 0.6 ([#23](https://github.com/oxmark/oxmark-php-ext/issues/23)) ([b931f4d](https://github.com/oxmark/oxmark-php-ext/commit/b931f4db0c28cd75c61c9dbf514e53b78bbd52c3))

## [0.5.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.4.0...v0.5.0) (2026-12-14)


### Features

* update to oxmark 0.5 and expose all 14 Shiki transformers ([#21](https://github.com/oxmark/oxmark-php-ext/issues/21)) ([f5c3239](https://github.com/oxmark/oxmark-php-ext/commit/f5c3239169d64e22fb8f0dca0b822e687ac4e38f))

## [0.4.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.3.0...v0.4.0) (2026-12-11)


### Features

* add a transformers option for Shiki code annotations ([#18](https://github.com/oxmark/oxmark-php-ext/issues/18)) ([7446323](https://github.com/oxmark/oxmark-php-ext/commit/74463239ef06d4743503fc72fa719a6a29024202))


### Bug Fixes

* **build:** find the PHP binary when php-config reports none ([#14](https://github.com/oxmark/oxmark-php-ext/issues/14)) ([de6b854](https://github.com/oxmark/oxmark-php-ext/commit/de6b854761649e701d7cd3db277c19f3fc9b2311))
* **ci:** name PIE binaries after the release tag ([#17](https://github.com/oxmark/oxmark-php-ext/issues/17)) ([255efe9](https://github.com/oxmark/oxmark-php-ext/commit/255efe90bff2883a2c4035efb4b886818e886905))

## [0.3.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.2.0...v0.3.0) (2026-12-09)


### Features

* **deps:** update oxmark to 0.3 ([#13](https://github.com/oxmark/oxmark-php-ext/issues/13)) ([60c4cdb](https://github.com/oxmark/oxmark-php-ext/commit/60c4cdbad1a252e2106f57abf38730ef7560f9ed))


### Performance Improvements

* hash the Markdown only when it may hold a Mermaid diagram ([#10](https://github.com/oxmark/oxmark-php-ext/issues/10)) ([4168762](https://github.com/oxmark/oxmark-php-ext/commit/41687629daecf8e07fb55c04c47da8fe36bd4f92))

## [0.2.0](https://github.com/oxmark/oxmark-php-ext/compare/v0.1.1...v0.2.0) (2026-12-06)


### Features

* add oxmark_render with options, frontmatter and headings ([#5](https://github.com/oxmark/oxmark-php-ext/issues/5)) ([c0beb08](https://github.com/oxmark/oxmark-php-ext/commit/c0beb08a40295fa1579c6bbff74513e0f87bdbc3))
* highlight code out of the box with embedded Shiki grammars ([#6](https://github.com/oxmark/oxmark-php-ext/issues/6)) ([b0f025e](https://github.com/oxmark/oxmark-php-ext/commit/b0f025e9e6135248051ed2b5859022cc98aa7726))


### Bug Fixes

* derive Mermaid SVG ids from the Markdown ([#4](https://github.com/oxmark/oxmark-php-ext/issues/4)) ([47ba32f](https://github.com/oxmark/oxmark-php-ext/commit/47ba32fd102f9fd30cb70708d3136a220d9beb72))


### Build

* attach PIE prebuilt binaries to each release ([#7](https://github.com/oxmark/oxmark-php-ext/issues/7)) ([3a9acce](https://github.com/oxmark/oxmark-php-ext/commit/3a9acce35356db490a791eb94f06256f1282090c))

## [0.1.1](https://github.com/oxmark/oxmark-php-ext/compare/v0.1.0...v0.1.1) (2026-12-01)


### Build

* depend on oxmark from crates.io and track its releases ([#2](https://github.com/oxmark/oxmark-php-ext/issues/2)) ([ec9799f](https://github.com/oxmark/oxmark-php-ext/commit/ec9799f61e96cffa4ea75ff4fdfd3218dd1d6f9f))
* support PHP 8.4 and 8.5 ([56bd175](https://github.com/oxmark/oxmark-php-ext/commit/56bd17528e78e129299d39846627b39fa2f8b06c))
