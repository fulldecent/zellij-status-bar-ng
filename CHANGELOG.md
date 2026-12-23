# Changelog

## [1.3.2](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.3.1...v1.3.2) (2026-12-23)


### Bug Fixes

* match mixed-case feat, fix, and perf subjects ([5516a23](https://github.com/fulldecent/zellij-status-bar-ng/commit/5516a23da88c2608803a30406f4d45e1d117b7fe))

## [1.3.1](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.3.0...v1.3.1) (2026-12-23)


### Bug Fixes

* drop prefix spaces and return to normal from headings ([140770d](https://github.com/fulldecent/zellij-status-bar-ng/commit/140770d6f4152ce40bf90fe8be31563981f2d8f2))

## [1.3.0](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.2.0...v1.3.0) (2026-12-22)


### Features

* dim a nested session ([cc1b9d1](https://github.com/fulldecent/zellij-status-bar-ng/commit/cc1b9d189e630f99bbe37946a6b8016b8e6ed6a4))
* dim a nested session ([6af4daf](https://github.com/fulldecent/zellij-status-bar-ng/commit/6af4daf83e4ece1a722917f1f6562e095db69a8e))


### Bug Fixes

* dim a nested session with unselected italic styles ([240d42f](https://github.com/fulldecent/zellij-status-bar-ng/commit/240d42fa054db9d6fa86fb5122a233b3ea861937))
* keep nested-session italic after SGR resets ([f128bd0](https://github.com/fulldecent/zellij-status-bar-ng/commit/f128bd0093d1b01e69c622a6b3eda07d7c407f3f))

## [1.2.0](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.1.1...v1.2.0) (2026-12-02)


### Features

* attest the download URL and the latest manifest ([3fa280a](https://github.com/fulldecent/zellij-status-bar-ng/commit/3fa280a4aa258352957824a3358014c9d465978e))
* paint hover from the theme ribbon ([d27c541](https://github.com/fulldecent/zellij-status-bar-ng/commit/d27c541e7262e090593636f3f5bb446f7d33b0df))
* paint hover from the theme ribbon ([e14e145](https://github.com/fulldecent/zellij-status-bar-ng/commit/e14e145456551429f79f3b7be8cca937eb012978))


### Bug Fixes

* guard draft recovery against the wrong release ([fe6b4a5](https://github.com/fulldecent/zellij-status-bar-ng/commit/fe6b4a5d1b431f4923f946388f0140e16c33d34e))
* make the latest reference a valid resource descriptor ([207d351](https://github.com/fulldecent/zellij-status-bar-ng/commit/207d3517fb692c01364f9e5cdae338a9e3bd4602))
* page through stored bundles and keep a valid draft ([fc31e83](https://github.com/fulldecent/zellij-status-bar-ng/commit/fc31e8309bdb1145f64eaa41f34fd474473076ef))
* publish a recovered draft on the verified commit ([f888445](https://github.com/fulldecent/zellij-status-bar-ng/commit/f88844561863c85bf119f11cedfc0bd24a9ac41c))
* publish a verified draft and delete a broken one ([066cf89](https://github.com/fulldecent/zellij-status-bar-ng/commit/066cf894c812f2bbb4aaab4a4a4b0147dde2fca7))
* publish the release before storing its attestations ([0433aac](https://github.com/fulldecent/zellij-status-bar-ng/commit/0433aace9ccab4bd12962347a14cde6861ed71f0))
* recover a draft before its tag exists ([fa37294](https://github.com/fulldecent/zellij-status-bar-ng/commit/fa372946555c59ec442de563d6f40422c2e6a734))
* require the stored attestation to match the local bundle ([6d9e955](https://github.com/fulldecent/zellij-status-bar-ng/commit/6d9e9550b076b98e5b98dae11090022db8a4477e))
* resume attestation upload from the published sidecar ([5edb20a](https://github.com/fulldecent/zellij-status-bar-ng/commit/5edb20aa05cdf75e473ed28d6d7601a87eb1132b))

## [1.1.1](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.1.0...v1.1.1) (2026-11-19)


### Bug Fixes

* build wasm when PATH rustc has no wasm target ([880fc26](https://github.com/fulldecent/zellij-status-bar-ng/commit/880fc26d5a785ba2ca1e032b1b481609be7ffc72))
* install the toolchain before selecting cargo ([94d2ce1](https://github.com/fulldecent/zellij-status-bar-ng/commit/94d2ce1b84603782d21227ac0ecb773a99406411))
* keep one space on each side of a labeled chip ([a1f835b](https://github.com/fulldecent/zellij-status-bar-ng/commit/a1f835b42cf96a59919d7dd739c4183c2877ec82))
* keep the space before ESC when the help title is hidden ([0122538](https://github.com/fulldecent/zellij-status-bar-ng/commit/0122538ffb0a194563e3a836cf32cca470973a5c))
* reverse a labeled chip as one target ([20b27aa](https://github.com/fulldecent/zellij-status-bar-ng/commit/20b27aa0eaa22bebf89cfca33b0366581d812692))
* stop the snapshot script when rustup which fails ([8cef6b8](https://github.com/fulldecent/zellij-status-bar-ng/commit/8cef6b8ef63b46780fcc302bf1475410e466540f))

## [1.1.0](https://github.com/fulldecent/zellij-status-bar-ng/compare/v1.0.0...v1.1.0) (2026-10-10)


### Features

* put the active mode name left of Ctrl + ([9c84be4](https://github.com/fulldecent/zellij-status-bar-ng/commit/9c84be4d9dc80e869f5242f5687cd055f3a94070))
* put the active mode name left of Ctrl + ([67f983f](https://github.com/fulldecent/zellij-status-bar-ng/commit/67f983f59e200244248728c766c6fb51dc889b90))


### Bug Fixes

* copy screenshot.svg to the repository root in the refresh hint ([b0a0a8f](https://github.com/fulldecent/zellij-status-bar-ng/commit/b0a0a8f42c99a3b8de1f12fdfd058e5f34ff7ba5))
* keep compact heading fallbacks off Normal and Locked ([ce83dfa](https://github.com/fulldecent/zellij-status-bar-ng/commit/ce83dfa76a6f9277ec30fa7ad0c1285303a836b7))
* keep the mode heading on narrow panes ([fea2663](https://github.com/fulldecent/zellij-status-bar-ng/commit/fea26636bf916e205d97f740997738418466068a))
* unchorded in-mode keys and floating plugin clicks ([9b5ad0a](https://github.com/fulldecent/zellij-status-bar-ng/commit/9b5ad0a6f63f8fe544531e6530c80a0e4e405acc))
* unchorded in-mode keys and floating plugin clicks ([def16c3](https://github.com/fulldecent/zellij-status-bar-ng/commit/def16c324d6ea03ac58e04bfbeafef374e7d94ea))

## 1.0.0 (2026-10-09)


### Features

* clickable buttons ([f31755a](https://github.com/fulldecent/zellij-status-bar-ng/commit/f31755adabd1df310af1750ec44efb75667a1dd6))
* initial implementation ([cc358ad](https://github.com/fulldecent/zellij-status-bar-ng/commit/cc358ade9987ddf5763fed4433536e6957d705c0))


### Bug Fixes

* allow to select permission prompt ([62610a8](https://github.com/fulldecent/zellij-status-bar-ng/commit/62610a871b152a18398de910f544ac73737b279a))

## Changelog

## Unreleased

- A labeled chip such as `^N Resize` reverses the key and the name together on hover. Exactly one space on each side is part of that target. A key with no name is reversed, and it turns normal on hover.
- Letter combos such as `HJKL` and `⌥←↓↑→` still highlight and click one glyph.
- Gallery pictures for Session mode, Tab mode, a hovered Resize chip, and a hovered focus arrow.
- In-mode shortcuts drop the `^` caret. Session shows `L Layout Manager`, because the extra key is unmodified once the mode is active.
- Clicking Session chips such as Layout Manager launches the floating plugin instead of only leaving the mode.
- Active modes (Tab, Session, Pane, and the rest) put that name at the far left, before `Ctrl +`, so the following shortcuts read as that mode’s commands.
- Rebuild from the prior status-bar-ng tree on the zellij-plugin-template layout, reverse-DNS wasm names, and signed releases.
- README pictures are SVG from Zellij Plugin Snapshot. The PNG Chrome gallery is gone.
- Clickable shortcut chips with inverted hover. Letter combos hit one glyph; `^N Resize` is nine cells.
