# Architecture

meta-signal-listener is the meta contract of Listener: the Input a client sends and the Output that answers it. A client writes an Input as a datom to the socket `translator-meta` in the Listener's place; the translator says it as a signal on the socket `nexus-meta`, and the Nexus says its Output, or one after the other for a stream. Nothing wraps either. Ordinary traffic travels the other contract, `signal-listener`.

```text
client -> translator -> Nexus     (Input, without an envelope)
client <- translator <- Nexus     (Output)
```

## What the crate holds

- `logos/meta.logos`, the contract: its imports, its inputs, its outputs, `Set`, which has one arm for each value of the configuration, and the settings that are set by themselves: `Continuity`, `RepeatLimit`, `HearingRules` and `WaitingSound`.
- `src/generated.rs`, generated from it by Logos Zero and committed. `build.rs` regenerates it with the pinned compiler during Cargo and Nix builds, compares the bytes and refuses any typed import omission.
- `src/lib.rs`, which re-exports the generated file and holds the constant `LOGOS`.

The crate holds no I/O, no socket, no state and no behaviour. It generates the traits `Answering` and `Answerable` too, which Listener's Nexus does not use: its owner builds each `Answer` itself. The Nexus, the translator and the clients live in listener. The configuration and the values it is made of, `Configuration` among them, are imported from `listener-library`; `Set` and the protocol types generated from the Logos declaration (`Input`, `Output`, `Refused`, `Answer`) are this crate's own. It does not depend on `signal-listener`. Its generated `DIGEST` composes `listener_library::DIGEST`, and `Input` implements `signal::Greeting`. Listener says neither.

## Versioning

A change of a type, an input or an output is a new version of the crate, written in UPGRADES.md. The Nexus, the translator and the clients are deployed together, each on the version of this crate that Listener pins.
