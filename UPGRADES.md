# Upgrades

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
