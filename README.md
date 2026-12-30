# meta-signal-listener

The meta contract of the Listener Nexus: the inputs to set, read and watch Listener's configuration and to record a past text, and the output that answers each. A client writes an input as a datom to the socket `translator-meta` in the Listener's place; the translator says it as a signal on the socket `nexus-meta`, and writes back each answer the Nexus gives. Another Nexus says its input on `nexus-meta` itself.

Every type is generated from `logos/meta.logos` by the pinned Logos Zero 55.0.0 into `src/generated.rs`; `build.rs` regenerates it during every Cargo or Nix build, compares the bytes and requires an empty typed omission list. `LOGOS` is the authored source. Its own declarations are `Set` and the protocol's `Input` and `Output`; the configuration and every field value `Set` carries are imported from `listener-library` (`Backend`, `BackendName`, `Delivery`, `Sequence`, `Retention`, `Term`, `Source`, `RecordingSettings`, `Configuration` and the rest). It holds no I/O and no behaviour, and does not depend on `signal-listener`, the contract of the ordinary socket.

`DIGEST` composes the declaration with `listener_library::DIGEST`. No greeting is said with it: the Nexus and the translator are of one build.

## Inputs

`Configure.Set` sets one value of the configuration, and `Set` has one case for each: `Backend`, `RemoveBackend.BackendName`, `Order.⟦BackendName⟧`, `Delivery`, `RetranscriptionDelivery`, `Sequence`, `AudioKept`, `TextKept`, `Term`, `RemoveTerm.Term`, `Kilobits`, `Source`, `HistoryLength`, `AudioDirectory`, `Stall`, `StartDeadline`, `DesktopDeadline` and `RecordingSettings`. `RecordingSettings` ends with the level interval, `LevelInterval.Milliseconds`. The words he reads and the programs that are called are not here: they are the translator's. `Configuration` reads the whole configuration. `Remember.{ Moment Text }` records a past text at a moment, and is the one input that is not configuration. `Subscribe` opens a stream of the configuration and its changes.

Four settings are set and read by themselves, each whole: `SetContinuity.Continuity` and `ReadContinuity`, the longest part, the long notice and the longest session; `SetRepeatLimit` and `ReadRepeatLimit`, when a phrase counts as repeated; `SetHearingRules.HearingRules` and `ReadHearingRules`, where a part ends (`PauseSearch` in seconds, `PauseLength` in milliseconds), what can be heard (`Loudness` in dBFS, `AudibleTime` in milliseconds) and which flaws make an answer broken (`BrokenAnswer`); `SetWaitingSound.WaitingSound` and `ReadWaitingSound`, the bytes that may wait for the disk before it is told (`NoticeBytes`) and at most (`HeldBytes`).

```datom
Configure.Kilobits.24
Configure.Delivery.Kept
Configure.Source.SourceName.fixture.monitor
Configuration
Remember.{ 1700000000 «a past text» }
Subscribe
SetHearingRules.{ 30 300 -55 1000 [ EmptyPiece RepeatedPhrase ] }
SetWaitingSound.{ 65536 16777216 }
```

## Outputs

`Configured.Set` answers `Configure` with the value recorded. `Configuration.ConfigurationValue` answers `Configuration`, where `ConfigurationValue` is `listener-library`'s `Configuration` under another name, so that the input and its output keep their own names. `Remembered.JobId` answers `Remember`. A setting set by itself is answered with its value, as `HearingRulesSet` and `WaitingSoundSet`, and one read, as `HearingRulesRead` and `WaitingSoundRead`. `Subscribed` answers `Subscribe` with a `signal::Frame<Configuration, Set>`: `Opened` carries the configuration, `Changed` carries the `Set` made, and `Lagged` carries the whole configuration anew. In the Nexus the stream is a `signal::Stream`, held by the generated `Answer`. The crate also generates the traits `Answering` and `Answerable`; Listener's Nexus does not use them: its owner matches each Input and builds the `Answer` itself, and its dispatcher writes it out.

`Refused.[ UnknownBackend InvalidValue Unwritable ]` may answer any input. `UnknownBackend` carries the name of a backend that `RemoveBackend` removes and that is not there; an `Order` is taken as it is given, and it is the `Begin` that is refused while it names one that is not there; `Unwritable` says that the store did not take the change.

```datom
Configured.Kilobits.24
Remembered.job
Refused.UnknownBackend.missing
Refused.InvalidValue
```

## Features

`default` is empty. `datom` adds the Datom Codec derives to every generated type but `Answer`, and carries `listener-library/datom` and `signal/datom`. The rkyv derives are always on, on the same types. `Answer` lives only inside the Nexus: it can hold a `signal::Stream`, and has neither derive.
