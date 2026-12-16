"""Finite ground EUF: constants, unary f, and binary g on a term DAG."""
import sys

# a, b, f(a), f(b), g(a,f(a)), g(b,f(b)); None marks a constant.
TERMS = (None, None, ("f", (0,)), ("f", (1,)), ("g", (0, 2)), ("g", (1, 3)))
FIXTURES = ((0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 5))


def closure(terms, equalities):
    parent = list(range(len(terms)))

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    def merge(i, j):
        i, j = root(i), root(j)
        if i == j:
            return False
        parent[j] = i
        return True

    for i, j in equalities:
        merge(i, j)

    # A merge can change an already scanned signature. Repeat to stability.
    while True:
        signatures, changed = {}, False
        for i, term in enumerate(terms):
            if term is None:
                continue
            symbol, args = term
            key = (symbol, tuple(root(a) for a in args))
            if key in signatures:
                changed |= merge(i, signatures[key])
            else:
                signatures[key] = i
        if not changed:
            return [root(i) for i in range(len(terms))]


def partitions(remaining, labels=()):
    if not remaining:
        yield labels
    else:
        for c in range(max(labels, default=-1) + 2):
            yield from partitions(remaining - 1, (*labels, c))


def models(terms):
    # Independent oracle: enumerate quotient carriers and check each induced
    # partial interpretation for consistency as a function. Unused arguments
    # can map to any carrier element, extending it to a total interpretation.
    for vals in partitions(len(terms)):
        rows = {}
        for i, term in enumerate(terms):
            if term is None:
                continue
            symbol, args = term
            key = (symbol, tuple(vals[a] for a in args))
            if rows.setdefault(key, vals[i]) != vals[i]:
                break
        else:
            yield vals


def test():
    all_models = list(models(TERMS))
    comparisons = 0
    for mask in range(1 << len(FIXTURES)):
        eqs = [p for i, p in enumerate(FIXTURES) if mask & (1 << i)]
        surviving = [v for v in all_models if all(v[i] == v[j] for i, j in eqs)]
        assert surviving
        reps = closure(TERMS, eqs)
        for j in range(len(TERMS)):
            for i in range(j):
                assert (reps[i] == reps[j]) == all(v[i] == v[j] for v in surviving)
                comparisons += 1
    print(f"{comparisons} entailment comparisons against quotient models")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        for eqs in ((), ((2, 3),), ((0, 1),)):
            reps = closure(TERMS, eqs)
            print("f(a)=f(b):", int(reps[2] == reps[3]),
                  "g(a,f(a))=g(b,f(b)):", int(reps[4] == reps[5]))
