# Lab: Congruence closure on ground terms

This lab uses a finite collection of ground terms, including the subterms of every function application. Start with the asserted equations. Whenever same-symbol function applications have corresponding arguments in the same classes, merge their result classes. Repeat until no merge remains. This demonstration uses repeated scanning, not an industrial congruence-closure data structure.

Equal outputs alone do not imply equal inputs unless injectivity is separately assumed. Given only `f(a)=f(b)`, the two arguments may remain unequal. Give the solver `a=b` and it derives both `f(a)=f(b)` and `g(a,f(a))=g(b,f(b))`. This is a finite ground equality lab, not quantified equality or a full SMT solver.

```sh
python3 examples/congruence.py
python3 examples/congruence.py --test
rustc --edition=2021 -D warnings examples/congruence.rs -o /tmp/congruence
/tmp/congruence
/tmp/congruence --test
```

In each language the oracle enumerates partitions of the six terms and rejects any partition that is incompatible with an input equation or would give a function two outputs on the same arguments. Such a partition corresponds to a model on its equivalence classes: extend the partially specified function tables arbitrarily on unmentioned inputs. For each tested query, entailment means equality in **every** surviving model. This is independent of the solver’s iterative merging.

**Try it:** Inspect the oracle’s countermodels for `f(a)=f(b) ⇒ a=b`. Then explain why adding `a=b` cannot separate two classes previously merged.
