# Upgrades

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
