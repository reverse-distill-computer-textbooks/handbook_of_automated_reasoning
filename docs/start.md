# Start here

An inference rule tells you which steps are legal. A search strategy tells you which legal steps to try. A decision procedure promises something stronger: a definite answer on every input in its stated fragment. The volumes are easiest to navigate if you keep those three levels separate.

![Three paths from a reasoning question: use a proof, a model, or a scoped decision procedure](../assets/reasoning.svg)

## Pick a route

- **Learn the proof machinery:** Compare [resolution](02.md), [tableaux](03.md) and [the inverse method](04.md), then study how [normal forms](05.md) affect the search space.
- **Handle equality and recursion:** Move from [paramodulation](07.md) to [rewriting](09.md), then distinguish [induction](13.md) from [inductionless induction](14.md).
- **Build practical machinery:** Read [model checking](24.md), [decidable fragments](25.md) and [term indexing](26.md). Verify the fragment or index contract before interpreting a solver result.
- **Work with richer logic:** See the [logical frameworks chapter](17.md), [nonmonotonic reasoning](19.md), and [description logics](23.md).

## Congruence closure lab

Run the [Python example](../examples/congruence.py) or the [Rust example](../examples/congruence.rs). If two symbols denote equal objects, a deterministic function applied to either gives equal results. The converse need not hold: two different catalogue records can have the same category label. A small solver combines explicit equations with the forward direction of that rule. An independent oracle checks the answers by enumerating quotient models. See the [lab instructions](../labs/README.md).

## Edition map

Volume I covers history, classical inference, equality and theory reasoning, and induction. Volume II covers higher-order reasoning, nonclassical logics, decidable classes and models, and implementation. Use the [publisher’s edition record](https://www.sciencedirect.com/book/edited-volume/9780444508133/handbook-of-automated-reasoning) alongside the companion when you need the individual chapter bibliographies or the full research treatment. The [digital contents](https://www.oreilly.com/library/view/handbook-of-automated/9780444508133/TOC.xhtml) supplies numbered section locators.
