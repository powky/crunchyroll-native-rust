# Third-party notices

Crunchy for webOS is MIT-licensed (`LICENSE`). It includes or builds on the following work, each under its own license.

| Component | Author | License | Where |
|---|---|---|---|
| [crunchyroll-rs](https://github.com/crunchy-labs/crunchyroll-rs) 0.19.1 | crunchy-labs | MIT OR Apache-2.0 | `vendor/crunchyroll-rs` (patched, see `PATCHED.md` there) |
| Changes from [zoeysmith37's fork](https://github.com/zoeysmith37/crunchyroll-native-rust) (1.0.5 to 1.4.0) | zoeysmith37 | MIT | `crates`, `docs`, `tools` (since 1.1.0) |
| [Inter](https://rsms.me/inter/) | Rasmus Andersson | SIL Open Font License 1.1 | `assets/fonts` (`Inter-OFL.txt`) |
| [Fira Sans](https://github.com/mozilla/Fira), [Nunito](https://github.com/googlefonts/nunito), [Noto Serif](https://github.com/notofonts/latin-greek-cyrillic) and [Noto Sans Symbols](https://github.com/notofonts/symbols), cut to what subtitles use | The Mozilla Foundation and Telefonica S.A.; The Nunito Project Authors; The Noto Project Authors | SIL Open Font License 1.1 | `assets/fonts` (`*-OFL.txt`) |
| [Bootstrap Icons](https://github.com/twbs/icons) (the HD and letter boxes) | The Bootstrap Authors | MIT | `assets/icons/open-icons.json` (`LICENSE-bootstrap-icons.txt`) |
| [Framework7 Icons](https://github.com/framework7io/framework7-icons) 5.0.5 | Vladimir Kharlampidi | MIT | `assets/icons/open-icons.json` (`LICENSE-framework7-icons.txt`) |
| webOS Wayland protocol definitions from [webosbrew/wayland-protocols](https://github.com/webosbrew/wayland-protocols) | LG Electronics / webosbrew | Apache-2.0 | `crates/tv/protocols` |
| Rust crates (tokio, reqwest, rustls, glow, fontdue, tiny-skia, image, wayland-client, khronos-egl, serde and their dependencies) | their authors | mostly MIT and/or Apache-2.0 | `Cargo.lock` (`cargo tree` lists them) |

"Crunchyroll" and the Crunchyroll logo are trademarks of Crunchyroll, LLC. "LG" and "webOS" are trademarks of
LG Electronics. This project is not affiliated with, endorsed by or sponsored by either of them.
