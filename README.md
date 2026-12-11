# meta-signal-listener

The Signal of the Listener Nexus's meta socket: the four inputs a client sends to set, read and watch Listener's configuration and to record a past text, and the output that answers each.

Every type is generated from `ethos/meta.ethos` by the pinned Ethos Zero 41.0.1
into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix
build, compares the bytes and requires an empty typed omission list. `ETHOS` is
the authored source. The crate declares one type of its own, `Set`; every value it
carries is imported from `listener-library` (`Backend`, `BackendName`,
`Delivery`, `Sequence`, `Retention`, `Term`, `Source`, `Segmenting`,
`TextBudget`, `RecordingSettings`, `Configuration` and the rest). It holds no
I/O and no behaviour, and does not depend on `signal-listener`, the contract of
the ordinary socket.

`DIGEST` is the generated digest of this declaration composed with
`listener_library::DIGEST`. The generated `Input` implements
`signal::Contracted` with that digest.

## Inputs

`Configure.Set` sets one value of the configuration, and `Set` has one case for each: `Backend`, `RemoveBackend.BackendName`, `Order.⟦BackendName⟧`, `Delivery`, `Sequence`, `AudioKept.Retention`, `TextKept.Retention`, `AddTerm.Term`, `RemoveTerm.Term`, `Kilobits`, `Source`, `HistoryLength`, `PasteProgram.Program`, `CopyProgram.Program`, `SecretProgram.Program`, `AudioDirectory.Directory`, `LiveDirectory.Directory`, `Segmenting`, `Stall`, `Reopenings`, `StartDeadline`, `DesktopDeadline`, `Budget.TextBudget` and `RecordingSettings`. `Configuration` reads the whole configuration. `Remember.{ Moment Text }` records a past text at a moment, and is the one input that is not configuration. `Subscribe` opens a stream of the configuration and its changes.

```datom
Configure.Budget.{ 65536 32 }
Configure.Delivery.Kept
Configure.Source.Named.fixture.monitor
Configuration
Remember.{ 1700000000 «a past text» }
Subscribe
```

## Outputs

`Configured.Set` answers `Configure` with the value recorded. `Configuration.ConfigurationValue` answers `Configuration`, where `ConfigurationValue` is `listener-library`'s `Configuration` under another name, so that the input and its output keep their own names. `Remembered.JobId` answers `Remember`. `Subscribed` answers `Subscribe` with a `signal::Frame<Configuration, Set>`: `Opened` carries the configuration, `Changed` carries the `Set` made, and `Lagged` carries the whole configuration anew. The Nexus holds the same stream as `signal::Stream`, in the `Answer` the generated `Answerable` returns after the Nexus implements the generated `Answering`.

`Refused.[ UnknownBackend InvalidValue ]` may answer any input; `UnknownBackend` carries the backend name.

```datom
Configured.Budget.{ 65536 32 }
Remembered.job
Refused.UnknownBackend.missing
Refused.InvalidValue
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every type, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on.
