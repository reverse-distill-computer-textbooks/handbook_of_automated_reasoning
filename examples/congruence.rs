//! Finite ground EUF on a term DAG. Compile with Rust edition 2021.
use std::collections::HashMap;

// a, b, f(a), f(b), g(a,f(a)), g(b,f(b)); None marks a constant.
type Term = Option<(&'static str, &'static [usize])>;
const TERMS: [Term; 6] = [
    None, None, Some(("f", &[0])), Some(("f", &[1])),
    Some(("g", &[0, 2])), Some(("g", &[1, 3])),
];
const FIXTURES: [(usize, usize); 6] = [(0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 5)];

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn merge(parent: &mut [usize], i: usize, j: usize) -> bool {
    let (i, j) = (root(parent, i), root(parent, j));
    if i == j { return false; }
    parent[j] = i;
    true
}

fn closure(terms: &[Term], equalities: &[(usize, usize)]) -> Vec<usize> {
    let mut parent: Vec<_> = (0..terms.len()).collect();
    for &(i, j) in equalities { merge(&mut parent, i, j); }
    // Previously scanned signatures may change after a merge.
    loop {
        let mut signatures = HashMap::new();
        let mut changed = false;
        for (i, &term) in terms.iter().enumerate() {
            let Some((symbol, args)) = term else { continue; };
            let args = args.iter().map(|&a| root(&mut parent, a)).collect::<Vec<_>>();
            let key = (symbol, args);
            if let Some(&j) = signatures.get(&key) {
                changed |= merge(&mut parent, i, j);
            } else {
                signatures.insert(key, i);
            }
        }
        if !changed { return (0..terms.len()).map(|i| root(&mut parent, i)).collect(); }
    }
}

fn model(terms: &[Term], vals: &[usize]) -> bool {
    let mut rows = HashMap::new();
    for (i, &term) in terms.iter().enumerate() {
        let Some((symbol, args)) = term else { continue; };
        let key = (symbol, args.iter().map(|&a| vals[a]).collect::<Vec<_>>());
        if *rows.entry(key).or_insert(vals[i]) != vals[i] { return false; }
    }
    true
}

fn models(terms: &[Term], vals: &mut Vec<usize>, output: &mut Vec<Vec<usize>>) {
    if vals.len() == terms.len() {
        if model(terms, vals) { output.push(vals.clone()); }
        return;
    }
    let choices = vals.iter().max().map_or(1, |m| m + 2);
    for c in 0..choices {
        vals.push(c);
        models(terms, vals, output);
        vals.pop();
    }
}

#[cfg_attr(test, test)]
fn check_fixtures() {
    let mut all_models = Vec::new();
    models(&TERMS, &mut Vec::new(), &mut all_models);
    let mut comparisons = 0;
    for mask in 0..1 << FIXTURES.len() {
        let eqs: Vec<_> = FIXTURES.iter().enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, &p)| p).collect();
        let surviving: Vec<_> = all_models.iter()
            .filter(|v| eqs.iter().all(|&(i, j)| v[i] == v[j])).collect();
        assert!(!surviving.is_empty());
        let reps = closure(&TERMS, &eqs);
        for j in 0..TERMS.len() {
            for i in 0..j {
                assert_eq!(reps[i] == reps[j], surviving.iter().all(|v| v[i] == v[j]));
                comparisons += 1;
            }
        }
    }
    println!("{comparisons} entailment comparisons against quotient models");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        check_fixtures();
    } else {
        for eqs in [&[][..], &[(2, 3)][..], &[(0, 1)][..]] {
            let reps = closure(&TERMS, eqs);
            println!("f(a)=f(b): {} g(a,f(a))=g(b,f(b)): {}",
                u8::from(reps[2] == reps[3]), u8::from(reps[4] == reps[5]));
        }
    }
}
