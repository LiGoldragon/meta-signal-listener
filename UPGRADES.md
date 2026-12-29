# Upgrades

## 6.1.0 — the declaration is Logos

Rust callers use `meta_signal_listener::LOGOS` instead of `meta_signal_listener::ETHOS`.
Logos Zero 55.0.0 replaces Ethos Zero 54.0.0. The contract types, digests and wire
are unchanged from 6.0.0.
Use this release with listener-library 0.13.1.

When upgrading Listener itself to 5.x, a store older than format 6 must first
be opened once by Listener 1.9.0.

## 6.0.0 — the Order is taken as it is given

The meta contract of Listener 5.0.0, on listener-library 0.13.0.

- `Set` loses `PublicationCapacity`: how far a reader may fall behind is no setting.
- An `Order` that names a backend that is not there is `Configured`, and so is the removal of a backend that the
  `Order` names. A `Begin` is then `Refused.UnknownBackend.<name>`.
- `OpenAiRealtimeTranscription` has two values, the sample rate and the chunk.

Deploy the Nexus, the translator and the clients together.

## 5.0.1 — the translator's mends

listener-library 0.12.1, which pins the chosen translator at its mended revision. No type changes.

## 5.0.0 — said as it is

The meta contract of Listener 4.0.0, on listener-library 0.12.0. `Set` gains `PublicationCapacity`, which is taken
at the next start of the Nexus. The Nexus reads an `Input` and says an `Output` with no greeting before it, and no
envelope around it, on the socket `nexus-meta` in the Listener's place.

Deploy the Nexus and the translator together: nothing checks that they fit.

## 4.0.0 — the programs are set at the translator

The meta contract of Listener 3.0.0, on listener-library 0.11.0. `Set` loses `PasteProgram`, `CopyProgram` and
`SecretProgram`: they are set on the translator's tuning socket, in its own type.

The digest changes with the types: deploy the Nexus, the translator and the clients together.

## 3.0.0 — the settings that were for cutting are gone

The meta contract of Listener 2.0.0, on listener-library 0.10.0.

- `Set` loses `LiveDirectory`, `Segmenting` and `Reopenings`.
- `Refused.Unwritable`: the store did not take the change. It was `InvalidValue`.
- `RemoveBackend` of a backend that is not there, or that the `Order` names, is refused `UnknownBackend`.

The digest changes with the types: deploy the Nexus, the translator and the clients together.

## 2.0.0 — typed settings with the new Ethos

Write `Configure.Term.<term>` in place of `Configure.AddTerm.<term>`.
The eight existing settings keep their Datom heads and now carry the
named wrappers from listener-library: `RetranscriptionDelivery`,
`AudioKept`, `TextKept`, `PasteProgram`, `CopyProgram`, `SecretProgram`,
`AudioDirectory` and `LiveDirectory`. Use these wrappers in Rust; the
archived layout is unchanged.

Regenerate and deploy the paired Listener and clients together with
listener-library 0.9.0, Ethos Zero 54.0.0, Datom Codec 0.43.0 and Signal
20.0.0. The generated `Input` now implements `Greeting`; the composed
digest changes.

## 1.6.0 — on listener-library 0.8.0: the words leave the settings

The meta contract of Listener 1.8.0. `ethos/meta.ethos` and `src/generated.rs`
change.

- `Set` loses `Wording`: the words of a notice are the translator's, in the
  file it is started with, and are changed there.
- `Set` loses `Budget.TextBudget`, which nothing used.
- `Configuration` loses the same two values.

The declaration's own digest changes from 7662144981755581011 to
6102498376176586376, and the exported `DIGEST`, composed with
`listener_library::DIGEST`, changes with the library. The outer Listener
greeting digests change with it: move the Nexus, translator, CLIs and outside
clients together. 1.5 is a version of the line `notion-emission-digest`, which
is not main.

To upgrade: repin this crate together with listener-library 0.8.0; a client no
longer writes `Configure.Wording` or `Configure.Budget`, and reads a
`Configuration` that ends with the recording settings.

## 1.4.0 — on listener-library 0.6.0: the retranscription delivery

The meta contract of Listener 1.5.0. `ethos/meta.ethos` and
`src/generated.rs` change; this crate repins listener-library 0.6.0
(`f9e0d521`), whose `Configuration` gains `RetranscriptionDelivery.Delivery`.

- `Set` gains `RetranscriptionDelivery.Delivery`, right after `Delivery`: it
  changes the retranscription delivery while the Listener runs.

The declaration's own digest changes from 7248284158455440528 to
7662144981755581011, and the exported `DIGEST`, composed with
`listener_library::DIGEST`, changes with the library. The outer Listener
greeting digests change with it: move the Nexus, translator, CLIs and outside
clients together.

To upgrade: repin this crate together with listener-library 0.6.0 and
regenerate; a client writes `Set.RetranscriptionDelivery` and reads a
`Configuration` that carries it.

## 1.3.0 — on listener-library 0.5.0: the level interval

The Listener proposal 2.2.0 in the meta contract. No source change: this crate
repins listener-library 0.5.0 (`<rev>`), whose `RecordingSettings` gains a last
field, `LevelInterval.Milliseconds`, and a new type `Level.Integer`. So
`Set.RecordingSettings` and `Configuration` carry the level interval, and their
wire layout changes.

The declaration's own digest, `7248284158455440528`, stands; the exported
`DIGEST`, composed with `listener_library::DIGEST`, changes. The outer
Listener greeting digests change with it: move the Nexus, translator, CLIs and
outside clients together.

To upgrade: repin this crate together with listener-library 0.5.0 and
regenerate; a client writes a `Set.RecordingSettings` and reads a
`Configuration` with the interval as their last field.

## 1.2.4 — the README names what the crate declares

A documentation revision after audit (whv7, jwbw finding 4): the README no
longer says every value is imported. `Set` and the protocol's `Input` and
`Output` are declared here; the configuration and the field values `Set`
carries come from listener-library. No type, digest or dependency changes;
1.2.3's `DIGEST`, 2569532915521211254, stands.

## 1.2.3 — the j820 and m83j lines meet

Merges 1.2.2 on listener-library 0.4.1 (j820: `Set.Wording`, the docs corrected
after audit) with 1.1.3 (m83j: one contract generator and the exported
`DIGEST`). `ethos/meta.ethos` is j820's, with the `Wording` import and the
`Wording` arm of `Set`; `src/generated.rs` is regenerated from it by Ethos Zero
41.0.0 (ab7a180).

Dependencies are the m83j cohort: Signal 16.0.0 (f8483cd), Datom Codec 0.41.0
(f95ddde), protos e1d7e966, Ethos Zero 41.0.0 (ab7a180) only, on listener-library
0.4.2 (6abf835), the merge of its two lines, pinned by git revision.

The declaration's own digest changes with the new `Set` arm, from
`8904055470452086254` (1.1.3) to `7248284158455440528`. Composed with
`listener_library::DIGEST` (4584414928507636790 in listener-library 0.4.2) the
exported `DIGEST` is **2569532915521211254**. The outer Listener greeting digests
change with it: move the Nexus, translator, CLIs and outside clients together.

To upgrade: repin this crate together with listener-library 0.4.2.

## 1.2.2 — on listener-library 0.4.1

On listener-library 0.4.1 (885c77c). 1.2.0 and 1.2.1 were built on
listener-library 0.4.0, in which `Delivery.Copied` had become a payload arm,
changing `Set.Delivery` and the `Configuration`. 0.4.1 makes it a unit arm
again. No type of this crate changes.

To upgrade: repin the crate together with listener-library 0.4.1; do not use
1.2.0 or 1.2.1.

## 1.2.1 — the docs corrected after audit

From ListenerAstra's audit of 1.1.1 (sgav). The README names the endpoints: a
client writes its datom to the translator's meta socket, and the translator
carries it to the Nexus's meta socket in a `meta_call` frame. It says that
Listener's Nexus builds its `Answer` itself rather than through the generated
`Answering` and `Answerable`, and that `Answer` has neither the Datom nor the
rkyv derives. ARCHITECTURE says which types are imported from
`listener-library` and which are this crate's own. The types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.

## 1.2.0 — Set::Wording

On listener-library 0.4.0, Signal 13 (5864ab8), datom-codec 0.40 (740e59ca)
and Ethos Zero 36 (e6081fcc).

`Set` has a new arm, `Wording`, which sets the whole wording of the Nexus:
`Configure.Wording.{ ... }` carries a `Wording` of listener-library 0.4.0. The
`Configuration` answer carries the wording, because `Wording` is the last field
of `Configuration`. The Nexus refuses a wording with a slot its phrase cannot
fill as `Refused.InvalidValue`. No other type changes.

To upgrade: repin the crate; a consumer that matches `Set` handles the new arm,
and one that builds a `Configuration` gives a `Wording`. The Nexus, the
translator and the clients are deployed together, for the wire forms changed.

## 1.1.3 — one contract generator

The unchanged `ethos/meta.ethos` is regenerated with Ethos Zero 41.0.0
(ab7a180) on listener-library 0.3.2 (6dfdf19), matching the generator used
throughout the Signal 16 and Nexus 0.17 dependency graph. The generated Rust
and `DIGEST` are byte-for-byte unchanged from 1.1.2; this revision removes the
second Ethos Zero version from the build closure. Generation reports no
omitted imports.

## 1.1.2 — generated nested contract digest

Regenerated the unchanged `ethos/meta.ethos` with Ethos Zero 41.0.1 on
listener-library 0.3.1 and the named 5sxa cohort: Signal 16.0.0 (f8483cd),
Datom Codec 0.41.0 (f95ddde) and Protos 0.37.0 (e1d7e96).

The Rust API now exports `DIGEST`, composed from the meta declaration's own
digest (`8904055470452086254`) and `listener_library::DIGEST`, and the generated
`Input` implements `signal::Contracted`. The authored Ethos, its operations and
outputs, the Datom vocabulary and the rkyv wire layout are unchanged.
Generation reports no omitted imports.

This inner contract is carried by Listener's `meta_call` envelope, whose digest
is the one greeted on the meta socket. Do not move this crate alone: regenerate
and deploy the outer contract, Nexus, translator, CLIs and outside clients
together. The inner addition does not independently move the socket's greeting.

## 1.1.1 — the docs describe the current contract

The README and ARCHITECTURE (and AGENTS and skills) were rewritten to the
current contract: they described an older one. The types are unchanged.

To upgrade: repin the crate. Nothing else changes for a user or an operator.

## 1.1.0 — Set::Budget takes TextBudget

On listener-library 0.3.0, Signal 13 (5864ab8), datom-codec 0.40
(740e59ca) and Ethos Zero 36 (e6081fcc). The Ethos source writes vectors
as `⟦T⟧`. The crate no longer depends on the translator.

`Set::Budget` and the budget in the configuration are a `TextBudget`,
`{ NodeLimit DepthLimit }`, where they were the translator's
`DatomReadingBudget`. It is the same two integers in the same order, so
`Configure.Budget.{ 65536 32 }` reads as before. The Nexus keeps and
answers the budget and it bounds nothing: the translator reads text within
the limits of its bootstrap.

To upgrade: a consumer that named `DatomReadingBudget` names `TextBudget`.
Listener 1.2.0 takes this version, and its Nexus and translator are
deployed together, for the wire forms they carry between them changed.
