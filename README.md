# meta-signal-listener

The meta contract of the Listener Nexus: the four inputs to set, read and watch Listener's configuration and to record a past text, and the output that answers each. A client writes an input as a datom to the translator's meta socket, `listener-meta-translator.sock`. The translator carries it to the Nexus's meta socket, `listener-meta.sock`, as a `listener-wire` `meta_call` frame that adds the caller, and carries the answer back the same way. The translator socket takes the inner `Input`; the Nexus socket takes the framed `listener-wire` Call.

Every type is generated from `ethos/meta.ethos` by the pinned Ethos Zero 54.0.0 into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix build, compares the bytes and requires an empty typed omission list. `ETHOS` is the authored source. Its own declarations are `Set` and the protocol's `Input` and `Output`; the configuration and every field value `Set` carries are imported from `listener-library` (`Backend`, `BackendName`, `Delivery`, `Sequence`, `Retention`, `Term`, `Source`, `RecordingSettings`, `Configuration` and the rest). It holds no I/O and no behaviour, and does not depend on `signal-listener`, the contract of the ordinary socket.

`DIGEST` composes the declaration with `listener_library::DIGEST`. The generated `Input` implements `signal::Greeting` with that digest on Signal 20.0.0.

## Inputs

`Configure.Set` sets one value of the configuration, and `Set` has one case for each: `Backend`, `RemoveBackend.BackendName`, `Order.⟦BackendName⟧`, `Delivery`, `RetranscriptionDelivery`, `Sequence`, `AudioKept`, `TextKept`, `Term`, `RemoveTerm.Term`, `Kilobits`, `Source`, `HistoryLength`, `PasteProgram`, `CopyProgram`, `SecretProgram`, `AudioDirectory`, `Stall`, `StartDeadline`, `DesktopDeadline` and `RecordingSettings`. `RecordingSettings` ends with the level interval, `LevelInterval.Milliseconds`. The words he reads are not here: they are the translator's. `Configuration` reads the whole configuration. `Remember.{ Moment Text }` records a past text at a moment, and is the one input that is not configuration. `Subscribe` opens a stream of the configuration and its changes.

```datom
Configure.Kilobits.24
Configure.Delivery.Kept
Configure.Source.SourceName.fixture.monitor
Configuration
Remember.{ 1700000000 «a past text» }
Subscribe
```

## Outputs

`Configured.Set` answers `Configure` with the value recorded. `Configuration.ConfigurationValue` answers `Configuration`, where `ConfigurationValue` is `listener-library`'s `Configuration` under another name, so that the input and its output keep their own names. `Remembered.JobId` answers `Remember`. `Subscribed` answers `Subscribe` with a `signal::Frame<Configuration, Set>`: `Opened` carries the configuration, `Changed` carries the `Set` made, and `Lagged` carries the whole configuration anew. In the Nexus the stream is a `signal::Stream`, held by the generated `Answer`. The crate also generates the traits `Answering` and `Answerable`; Listener's Nexus does not use them: its owner matches each Input and builds the `Answer` itself, and its dispatcher writes it out.

`Refused.[ UnknownBackend InvalidValue Unwritable ]` may answer any input. `UnknownBackend` carries the name of a backend that the `Order` names or `RemoveBackend` removes and that is not there, or that is removed while the `Order` names it; `Unwritable` says that the store did not take the change.

```datom
Configured.Kilobits.24
Remembered.job
Refused.UnknownBackend.missing
Refused.InvalidValue
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every generated type but `Answer`, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on, on the same types. `Answer` lives only inside the Nexus: it can hold a `signal::Stream`, and has neither derive.
