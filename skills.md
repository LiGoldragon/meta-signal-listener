# skills - meta-signal-listener

Before editing this repo, read the contract-repo, Rust, Nix, and testing
discipline named by the primary workspace. This repo owns only Listener's meta
contract, `ethos/meta.ethos`.

A change to `ethos/meta.ethos` comes with its regenerated `src/generated.rs`, a
new version and an entry in UPGRADES.md. `build.rs` pins the generator, compares the committed bytes and requires the
typed omission list to be empty during both Cargo and Nix builds. Run `nix flake check`.
