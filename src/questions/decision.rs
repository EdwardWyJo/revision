use super::{Skill, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;

pub const SKILLS: &[Skill] = &[
    s("d.algo.bin", "d.algo", "First-fit bin packing", bins),
    s("d.algo.bubble", "d.algo", "Bubble sort passes", bubble),
    s("d.algo.quick", "d.algo", "Quick sort pivots", quick),
    s("d.algo.order", "d.algo", "Order of an algorithm", order),
    s("d.graph.euler", "d.graph", "Eulerian, semi-Eulerian or neither", euler),
    s("d.graph.count", "d.graph", "Counting edges and degrees", count),
    s("d.net.kruskal", "d.net", "Minimum spanning tree (Kruskal)", mst),
    s("d.net.prim", "d.net", "Prim's algorithm from a matrix", prim),
    s("d.net.dijkstra", "d.net", "Dijkstra's algorithm", dijkstra),
    s("d.net.floyd", "d.net", "Floyd's algorithm", floyd),
    s("d.route.cpp", "d.route", "Route inspection", route),
    s("d.tsp.upper", "d.tsp", "Nearest neighbour upper bound", nearest),
    s("d.tsp.lower", "d.tsp", "Lower bound by deleting a vertex", lower),
    s("d.cpa.times", "d.cpa", "Event times and critical activities", cpa),
    s("d.cpa.workers", "d.cpa", "Lower bound for workers", workers),
    s("d.lp.graph", "d.lp", "Optimising at a vertex", lp),
    s("d.lp.simplex", "d.lp", "Simplex: first pivot", simplex),
    s("d.lp.slack", "d.lp", "Slack, surplus and artificial variables", slack),
];

fn list(v: &[i64]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
}

fn bins(r: &mut Rng) -> Question {
    let cap = r.pick(&[20, 25, 30]);
    let n = r.int(8, 10);
    let v: Vec<i64> = (0..n).map(|_| r.int(4, cap * 3 / 5)).collect();
    let pack = |v: &[i64]| {
        let mut b: Vec<Vec<i64>> = vec![];
        for &x in v {
            match b.iter_mut().find(|b| b.iter().sum::<i64>() + x <= cap) {
                Some(b) => b.push(x),
                None => b.push(vec![x]),
            }
        }
        b
    };
    let mut d = v.clone();
    d.sort_by(|a, b| b.cmp(a));
    let (a, b) = (pack(&v), pack(&d));
    let total: i64 = v.iter().sum();
    let lb = (total + cap - 1) / cap;
    let show = |b: &[Vec<i64>]| b.iter().enumerate().map(|(i, x)| format!("Bin {}: {}", i + 1, x.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" + "))).collect::<Vec<_>>().join("; ");
    q(6, f!("These lengths are to be packed into bins of size $@cap$:\n**@l**\nFind the lower bound for the number of bins, the number used by first-fit, and the number used by first-fit decreasing.", cap, l = list(&v)))
        .int("Lower bound", lb)
        .int("First-fit", a.len() as i64)
        .int("First-fit decreasing", b.len() as i64)
        .step(f!(r"Total $= @t$, and $@t \div @cap = @x$. Round **up** to $@lb$.", t = total, cap, x = s3(total as f64 / cap as f64), lb))
        .step(f!("First-fit, always trying bin 1 first: @s.", s = show(&a)))
        .step(f!("First-fit decreasing, after sorting: @s.", s = show(&b)))
        .step(if b.len() as i64 == lb { "First-fit decreasing meets the lower bound, so it is optimal." } else { "First-fit decreasing is above the lower bound, so you cannot say whether it is optimal." })
}

fn bubble(r: &mut Rng) -> Question {
    let mut v = r.distinct(8, 10, 60);
    let orig = v.clone();
    let mut passes = vec![];
    for _ in 0..2 {
        let (mut comps, mut swaps) = (0, 0);
        for i in 0..v.len() - 1 - passes.len() {
            comps += 1;
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                swaps += 1;
            }
        }
        passes.push((v.clone(), comps, swaps));
    }
    let l1 = list(&passes[0].0);
    let l2 = list(&passes[1].0);
    q(4, f!("Use a bubble sort, working left to right, to begin sorting this list into **ascending** order:\n**@l**\nWrite the list after the first and second passes, and the number of swaps in the first pass.", l = list(&orig)))
        .text("After pass 1", &[&l1])
        .text("After pass 2", &[&l2])
        .int("Swaps in pass 1", passes[0].2)
        .step("Compare each neighbouring pair in turn and swap if the left one is larger. The largest number moves to the end.")
        .step(f!("Pass 1: @a (@c comparisons, @s swaps).", a = l1, c = passes[0].1, s = passes[0].2))
        .step(f!("Pass 2: @a. The last number is already in place, so there is one fewer comparison.", a = l2))
        .step("The list is only finished after a pass with no swaps. Always state that.")
}

fn quick(r: &mut Rng) -> Question {
    let len = r_len(r);
    let v = r.distinct(len, 10, 70);
    let pass = |parts: &[(Vec<i64>, bool)]| -> (Vec<(Vec<i64>, bool)>, Vec<i64>) {
        let (mut out, mut piv) = (vec![], vec![]);
        for (p, fixed) in parts {
            if *fixed || p.is_empty() {
                out.push((p.clone(), *fixed));
                continue;
            }
            // Pearson: middle item, or right of the middle for an even list
            let m = p[p.len() / 2];
            piv.push(m);
            let a: Vec<i64> = p.iter().copied().filter(|x| *x < m).collect();
            let b: Vec<i64> = p.iter().copied().filter(|x| *x > m).collect();
            if !a.is_empty() {
                out.push((a, false));
            }
            out.push((vec![m], true));
            if !b.is_empty() {
                out.push((b, false));
            }
        }
        (out, piv)
    };
    let flat = |p: &[(Vec<i64>, bool)]| p.iter().flat_map(|x| x.0.clone()).collect::<Vec<_>>();
    let (p1, v1) = pass(&[(v.clone(), false)]);
    let (p2, v2) = pass(&p1);
    let l1 = list(&flat(&p1));
    q(4, f!("Use a quick sort to sort this list into **ascending** order:\n**@l**\nGive the first pivot, the list after the first pass, and the pivots used in the second pass.", l = list(&v)))
        .int("First pivot", v1[0])
        .text("List after pass 1", &[&l1])
        .list("Second-pass pivots", v2.iter().map(|x| *x as f64).collect(), Tol::Exact, format!("${}$", list(&v2)))
        .step(f!(r"There are $@n$ items, so the middle one is number $@m$: the pivot is $@p$. For an even number of items, Pearson takes the one to the right of the middle.", n = v.len(), m = v.len() / 2 + 1, p = v1[0]))
        .step(f!("Items below the pivot go before it and items above go after it, **keeping their original order**: @l.", l = l1))
        .step(f!("Choose the middle item of each sublist: @p. After pass 2 the list is @l.", p = list(&v2), l = list(&flat(&p2))))
}
fn r_len(r: &mut Rng) -> usize {
    r.int(7, 9) as usize
}

fn order(r: &mut Rng) -> Question {
    let p = r.int(1, 3) as u32;
    let k = r.int(2, 6);
    let (n, t) = (r.pick(&[50, 100, 200, 400]), r.step(0.2, 5.0, 0.1));
    let v = t * (k as f64).powi(p as i32);
    q(2, f!(r"An algorithm has order $n@p$. It takes $@t$ seconds on a problem of size $@n$. Estimate the time for a problem of size $@m$.", p = if p == 1 { String::new() } else { format!("^{p}") }, t = plain(t), n, m = n * k))
        .num("Time", "s", v)
        .step(f!(r"The size is multiplied by $@k$, so the time is multiplied by $@k^@p = @f$.", k, p, f = k.pow(p)))
        .step(f!(r"$@t \times @f = @v$ s.", t = plain(t), f = k.pow(p), v = s3(v)))
}

/// A connected planar-looking network on six or seven fixed positions.
struct Net {
    nodes: Vec<(String, f32, f32)>,
    edges: Vec<(usize, usize, i64)>,
}

fn net(r: &mut Rng, lo: i64, hi: i64) -> Net {
    let pos = [("A", 0.04, 0.5), ("B", 0.3, 0.06), ("C", 0.3, 0.94), ("D", 0.52, 0.5), ("E", 0.74, 0.06), ("F", 0.74, 0.94), ("G", 0.97, 0.5)];
    let all = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (1, 4), (2, 3), (2, 5), (3, 4), (3, 5), (3, 6), (4, 6), (5, 6), (4, 5)];
    loop {
        // drawn through D if both B-C style chords and D edges cross, so leave some out
        let k = r_skip(r);
        let skip = r.distinct(k, 0, 13);
        let w = r.distinct(all.len(), lo, hi);
        let edges: Vec<(usize, usize, i64)> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| !skip.contains(&(*i as i64)) && *i != 3 && *i != 13)
            .map(|(i, (a, b))| (*a, *b, w[i]))
            .collect();
        let n = Net { nodes: pos.iter().map(|(n, x, y)| (n.to_string(), *x, *y)).collect(), edges };
        let deg = n.degrees();
        if n.reach(0).iter().all(|x| *x) && deg.iter().all(|d| *d >= 2) {
            return n;
        }
    }
}
fn r_skip(r: &mut Rng) -> usize {
    r.int(1, 3) as usize
}

impl Net {
    fn fig(&self) -> Figure {
        Figure::Network { nodes: self.nodes.clone(), edges: self.edges.iter().map(|(a, b, w)| (*a, *b, w.to_string())).collect(), directed: false }
    }
    fn degrees(&self) -> Vec<usize> {
        (0..self.nodes.len()).map(|i| self.edges.iter().filter(|e| e.0 == i || e.1 == i).count()).collect()
    }
    fn reach(&self, s: usize) -> Vec<bool> {
        let mut seen = vec![false; self.nodes.len()];
        let mut st = vec![s];
        while let Some(u) = st.pop() {
            if std::mem::replace(&mut seen[u], true) {
                continue;
            }
            for e in &self.edges {
                if e.0 == u { st.push(e.1) } else if e.1 == u { st.push(e.0) }
            }
        }
        seen
    }
    fn name(&self, e: &(usize, usize, i64)) -> String {
        format!("{}{} ({})", self.nodes[e.0].0, self.nodes[e.1].0, e.2)
    }
    /// All-pairs shortest distances.
    fn dists(&self) -> Vec<Vec<i64>> {
        let n = self.nodes.len();
        let mut d = vec![vec![1_000_000; n]; n];
        for i in 0..n {
            d[i][i] = 0;
        }
        for (a, b, w) in &self.edges {
            d[*a][*b] = *w;
            d[*b][*a] = *w;
        }
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    d[i][j] = d[i][j].min(d[i][k] + d[k][j]);
                }
            }
        }
        d
    }
}

fn kruskal(n: usize, edges: &[(usize, usize, i64)]) -> (Vec<(usize, usize, i64)>, Vec<(usize, usize, i64)>) {
    let mut e = edges.to_vec();
    e.sort_by_key(|e| e.2);
    let mut c: Vec<usize> = (0..n).collect();
    let (mut used, mut rej) = (vec![], vec![]);
    for x in e {
        if used.len() == n - 1 {
            break;
        }
        let (a, b) = (c[x.0], c[x.1]);
        if a == b {
            rej.push(x);
        } else {
            c.iter_mut().filter(|v| **v == b).for_each(|v| *v = a);
            used.push(x);
        }
    }
    (used, rej)
}

fn mst(r: &mut Rng) -> Question {
    let n = net(r, 3, 28);
    let (used, rej) = kruskal(7, &n.edges);
    let w: i64 = used.iter().map(|e| e.2).sum();
    let last = used.last().unwrap();
    let nm = format!("{}{}", n.nodes[last.0].0, n.nodes[last.1].0);
    let rev: String = nm.chars().rev().collect();
    q(4, "Use Kruskal's algorithm to find a minimum spanning tree. Give its weight, and the last arc you add.")
        .fig(n.fig())
        .int("Weight of the tree", w)
        .text("Last arc added", &[&nm, &rev])
        .step("List the arcs from shortest to longest. Add each one unless it makes a cycle.")
        .step(f!("Added in order: @u.", u = used.iter().map(|e| n.name(e)).collect::<Vec<_>>().join(", ")))
        .step(if rej.is_empty() { "No arcs were rejected.".to_string() } else { f!("Rejected because they make a cycle: @u. List rejections in the exam: they are marked.", u = rej.iter().map(|e| n.name(e)).collect::<Vec<_>>().join(", ")) })
        .step(f!(r"Seven vertices need six arcs. Total weight $@w$.", w))
}

fn matrix_fig(names: &[&str], d: &[Vec<i64>], none: i64) -> Figure {
    let mut rows = vec![std::iter::once(String::new()).chain(names.iter().map(|s| s.to_string())).collect::<Vec<_>>()];
    for (i, n) in names.iter().enumerate() {
        rows.push(std::iter::once(n.to_string()).chain((0..names.len()).map(|j| if i == j || d[i][j] >= none { "–".into() } else { d[i][j].to_string() })).collect());
    }
    Figure::Table { rows, header: true }
}

fn prim_run(d: &[Vec<i64>], start: usize) -> (Vec<usize>, Vec<(usize, usize, i64)>) {
    let n = d.len();
    let mut inn = vec![start];
    let mut arcs = vec![];
    while inn.len() < n {
        let best = inn.iter().flat_map(|a| (0..n).map(move |b| (*a, b))).filter(|(_, b)| !inn.contains(b)).min_by_key(|(a, b)| d[*a][*b]).unwrap();
        arcs.push((best.0, best.1, d[best.0][best.1]));
        inn.push(best.1);
    }
    (inn, arcs)
}

const NAMES: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

/// Complete network obeying the triangle inequality, with no tied weights.
fn complete(r: &mut Rng, n: usize) -> Vec<Vec<i64>> {
    let m = n * (n - 1) / 2;
    let w = r.distinct(m, 20, 39);
    let mut d = vec![vec![0; n]; n];
    let mut k = 0;
    for i in 0..n {
        for j in i + 1..n {
            d[i][j] = w[k];
            d[j][i] = w[k];
            k += 1;
        }
    }
    d
}

fn prim(r: &mut Rng) -> Question {
    let d = complete(r, 6);
    let s0 = r.int(0, 5) as usize;
    let (o, arcs) = prim_run(&d, s0);
    let w: i64 = arcs.iter().map(|a| a.2).sum();
    let os: Vec<&str> = o.iter().map(|i| NAMES[*i]).collect();
    q(4, f!("Use Prim's algorithm on this distance matrix, starting at @s. Give the order in which the vertices are added, and the weight of the minimum spanning tree.", s = NAMES[s0]))
        .fig(matrix_fig(&NAMES, &d, 1000))
        .text("Order of vertices", &[&os.join(" ")])
        .int("Weight", w)
        .step(f!("Cross out row @s and label column @s. Choose the smallest number left in the labelled columns, then cross out its row and label its column. Repeat.", s = NAMES[s0]))
        .step(f!("Arcs in order: @a.", a = arcs.iter().map(|a| format!("{}{} ({})", NAMES[a.0], NAMES[a.1], a.2)).collect::<Vec<_>>().join(", ")))
        .step(f!(r"Vertices: @o. Weight $@w$.", o = os.join(", "), w))
}

fn dijkstra(r: &mut Rng) -> Question {
    let n = net(r, 3, 28);
    let d = n.dists();
    // count shortest routes so that the path is unique
    let inf = 1_000_000;
    let mut paths: Vec<Vec<usize>> = vec![vec![0]];
    let mut done = vec![];
    while let Some(p) = paths.pop() {
        let u = *p.last().unwrap();
        if u == 6 {
            done.push(p);
            continue;
        }
        for (a, b, w) in &n.edges {
            for (x, y) in [(*a, *b), (*b, *a)] {
                if x == u && d[0][u] + w == d[0][y] && d[0][y] < inf {
                    let mut p = p.clone();
                    p.push(y);
                    paths.push(p);
                }
            }
        }
    }
    if done.len() != 1 || done[0].len() < 3 {
        return dijkstra(r);
    }
    let path: String = done[0].iter().map(|i| n.nodes[*i].0.as_str()).collect();
    let rev: String = path.chars().rev().collect();
    let mut o: Vec<usize> = (0..7).collect();
    o.sort_by_key(|i| d[0][*i]);
    q(6, "Use Dijkstra's algorithm to find the shortest route from A to G and its length. Also give the final value at D.")
        .fig(n.fig())
        .int("Length", d[0][6])
        .text("Route", &[&path, &rev])
        .int("Final value at D", d[0][3])
        .step("Give A the permanent label 0. Update the working values of its neighbours, make the smallest one permanent, and repeat from there.")
        .step(f!("Order of labelling, with final values: @o.", o = o.iter().map(|i| format!("{} ({})", n.nodes[*i].0, d[0][*i])).collect::<Vec<_>>().join(", ")))
        .step(f!("Trace back from G: an arc is on the route if its weight equals the difference between the final values. Route @p, length @l.", p = path, l = d[0][6]))
        .step("Show every working value in the boxes, in order. That is where most of the marks are.")
}

fn floyd(r: &mut Rng) -> Question {
    let n = 4;
    let mut d = vec![vec![1000; n]; n];
    for i in 0..n {
        d[i][i] = 0;
        for j in i + 1..n {
            if r.int(0, 5) > 0 {
                let w = r.int(2, 20);
                d[i][j] = w;
                d[j][i] = w;
            }
        }
    }
    let mut e = d.clone();
    let mut changed = vec![];
    for i in 1..n {
        for j in 1..n {
            if i != j && d[i][0] + d[0][j] < e[i][j] && d[i][0] < 1000 && d[0][j] < 1000 {
                e[i][j] = d[i][0] + d[0][j];
                if i < j {
                    changed.push((i, j));
                }
            }
        }
    }
    if changed.is_empty() {
        return floyd(r);
    }
    let (a, b) = changed[0];
    let nm = &NAMES[..4];
    q(3, f!("This is the initial distance matrix for Floyd's algorithm. Carry out the first iteration (using row and column A). What does the entry for @x to @y become, and how many entries change altogether?", x = nm[a], y = nm[b]))
        .fig(matrix_fig(nm, &d, 1000))
        .int(&f!("@x to @y", x = nm[a], y = nm[b]), e[a][b])
        .int("Entries changed", 2 * changed.len() as i64)
        .step("For each entry not in row A or column A, compare it with (its entry in column A) + (its entry in row A). Replace it if the sum is smaller.")
        .step(f!(r"@x to @y through A: $@p + @q = @s$.", x = nm[a], y = nm[b], p = d[a][0], q = d[0][b], s = e[a][b]))
        .step(f!("Changed pairs: @c. The matrix is symmetrical, so each pair changes two entries. In the route matrix, each of these entries becomes A.", c = changed.iter().map(|(i, j)| format!("{}{} = {}", nm[*i], nm[*j], e[*i][*j])).collect::<Vec<_>>().join(", ")))
}

fn route(r: &mut Rng) -> Question {
    let n = net(r, 3, 28);
    let d = n.dists();
    let odd: Vec<usize> = n.degrees().iter().enumerate().filter(|(_, d)| *d % 2 == 1).map(|(i, _)| i).collect();
    if odd.len() != 4 {
        return route(r);
    }
    let nm = |i: usize| n.nodes[i].0.clone();
    let pairs = [((0, 1), (2, 3)), ((0, 2), (1, 3)), ((0, 3), (1, 2))];
    let tot: Vec<i64> = pairs.iter().map(|((a, b), (c, e))| d[odd[*a]][odd[*b]] + d[odd[*c]][odd[*e]]).collect();
    let best = *tot.iter().min().unwrap();
    let w: i64 = n.edges.iter().map(|e| e.2).sum();
    let ol = odd.iter().map(|i| nm(*i)).collect::<Vec<_>>().join(", ");
    // start and finish at different vertices: repeat only the shortest single pairing
    let mut one = i64::MAX;
    for i in 0..4 {
        for j in i + 1..4 {
            one = one.min(d[odd[i]][odd[j]]);
        }
    }
    q(6, f!(r"The total weight of this network is $@w$. Find the length of the shortest route that covers every arc at least once and returns to its start. Then find the shortest such length if it may start and finish at different vertices.", w))
        .fig(n.fig())
        .int("Returning to the start", w + best)
        .int("Different start and finish", w + one)
        .step(f!("The odd vertices are @o.", o = ol))
        .step(f!("Pairings, using shortest paths: @p.", p = pairs.iter().zip(&tot).map(|(((a, b), (c, e)), t)| format!("{}{} + {}{} = {} + {} = {}", nm(odd[*a]), nm(odd[*b]), nm(odd[*c]), nm(odd[*e]), d[odd[*a]][odd[*b]], d[odd[*c]][odd[*e]], t)).collect::<Vec<_>>().join("; ")))
        .step(f!(r"Repeat the smallest: $@w + @b = @t$.", w, b = best, t = w + best))
        .step(f!(r"If the ends may differ, start and finish at two of the odd vertices and repeat only the shortest path joining the other two: $@w + @o = @t$.", w, o = one, t = w + one))
}

fn nearest(r: &mut Rng) -> Question {
    let n = 5;
    let d = complete(r, n);
    let s0 = r.int(0, 4) as usize;
    let mut tour = vec![s0];
    while tour.len() < n {
        let u = *tour.last().unwrap();
        tour.push((0..n).filter(|v| !tour.contains(v)).min_by_key(|v| d[u][*v]).unwrap());
    }
    tour.push(s0);
    let w: i64 = tour.windows(2).map(|p| d[p[0]][p[1]]).sum();
    let ts: Vec<&str> = tour.iter().map(|i| NAMES[*i]).collect();
    let short = ts[..n].join("");
    q(3, f!("Use the nearest neighbour algorithm, starting at @s, to find a tour and an upper bound for the travelling salesman problem.", s = NAMES[s0]))
        .fig(matrix_fig(&NAMES[..n], &d, 1000))
        .text("Tour", &[&ts.join(" "), &short])
        .int("Upper bound", w)
        .step("From the current vertex, always go to the nearest vertex you have not visited. Finish by going back to the start.")
        .step(f!(r"@t, with weights $@w = @s$.", t = ts.join(" → "), w = tour.windows(2).map(|p| d[p[0]][p[1]].to_string()).collect::<Vec<_>>().join(" + "), s = w))
        .step("Any tour gives an upper bound. With several starting points, the best upper bound is the **smallest**.")
}

fn lower(r: &mut Rng) -> Question {
    let n = 5;
    let d = complete(r, n);
    let x = r.int(0, 4) as usize;
    let rest: Vec<usize> = (0..n).filter(|i| *i != x).collect();
    let edges: Vec<(usize, usize, i64)> = (0..4).flat_map(|i| (i + 1..4).map(move |j| (i, j))).map(|(i, j)| (i, j, d[rest[i]][rest[j]])).collect();
    let (t, _) = kruskal(4, &edges);
    let m: i64 = t.iter().map(|e| e.2).sum();
    let mut two: Vec<i64> = rest.iter().map(|i| d[x][*i]).collect();
    two.sort();
    q(4, f!("Delete vertex @x to find a lower bound for the travelling salesman problem. Give the weight of the residual minimum spanning tree and the lower bound.", x = NAMES[x]))
        .fig(matrix_fig(&NAMES[..n], &d, 1000))
        .int("Residual MST", m)
        .int("Lower bound", m + two[0] + two[1])
        .step(f!("Remove @x and find the MST of the rest: @t. Weight @m.", x = NAMES[x], t = t.iter().map(|e| format!("{}{} ({})", NAMES[rest[e.0]], NAMES[rest[e.1]], e.2)).collect::<Vec<_>>().join(", "), m))
        .step(f!(r"Add the two shortest arcs from @x: $@a$ and $@b$.", x = NAMES[x], a = two[0], b = two[1]))
        .step(f!(r"$@m + @a + @b = @t$. The best lower bound is the **largest** one found.", m, a = two[0], b = two[1], t = m + two[0] + two[1]))
}

fn cpa(r: &mut Rng) -> Question {
    // 1-A->2, 1-B->3, 1-C->4, 2-D->4, 3-E->4? layout: fixed network without dummies
    let arcs = [(0, 1, "A"), (0, 2, "B"), (1, 3, "C"), (2, 3, "D"), (2, 4, "E"), (3, 5, "F"), (4, 5, "G"), (1, 5, "H")];
    let w: Vec<i64> = (0..8).map(|i| if i == 7 { r.int(8, 16) } else { r.int(2, 9) }).collect();
    let mut e = [0i64; 6];
    for (i, (a, b, _)) in arcs.iter().enumerate() {
        e[*b] = e[*b].max(e[*a] + w[i]);
    }
    // node order is topological except H and C, so repeat once
    for _ in 0..3 {
        for (i, (a, b, _)) in arcs.iter().enumerate() {
            e[*b] = e[*b].max(e[*a] + w[i]);
        }
    }
    let end = e[5];
    let mut l = [end; 6];
    for _ in 0..4 {
        for (i, (a, b, _)) in arcs.iter().enumerate() {
            l[*a] = l[*a].min(l[*b] - w[i]);
        }
    }
    let fl: Vec<i64> = arcs.iter().enumerate().map(|(i, (a, b, _))| l[*b] - e[*a] - w[i]).collect();
    let crit: String = arcs.iter().zip(&fl).filter(|(_, f)| **f == 0).map(|(a, _)| a.2).collect();
    if crit.len() > 4 {
        return cpa(r);
    }
    let non: Vec<usize> = (0..8).filter(|i| fl[*i] > 0).collect();
    let k = r.pick(&non);
    let nodes = [("1", 0.04, 0.5), ("2", 0.34, 0.08), ("3", 0.34, 0.92), ("4", 0.62, 0.5), ("5", 0.7, 0.95), ("6", 0.96, 0.5)];
    q(7, f!("The network shows activities on arcs, with durations in days. Find the shortest project time, the critical activities, and the total float of activity @k.", k = arcs[k].2))
        .fig(Figure::Network {
            nodes: nodes.iter().map(|(n, x, y)| (n.to_string(), *x, *y)).collect(),
            edges: arcs.iter().enumerate().map(|(i, (a, b, n))| (*a, *b, format!("{n} ({})", w[i]))).collect(),
            directed: true,
        })
        .int("Project time", end)
        .text("Critical activities", &[&crit])
        .int(&f!("Float of @k", k = arcs[k].2), fl[k])
        .step(f!("Forward pass (take the largest): earliest times at events 1 to 6 are @e.", e = list(&e)))
        .step(f!("Backward pass (take the smallest): latest times are @l.", l = list(&l)))
        .step(r"Total float $=$ latest end $-$ earliest start $-$ duration. Critical activities have zero float.")
        .step(f!(r"Float of @k: $@a - @b - @c = @f$. Critical: @cr.", k = arcs[k].2, a = l[arcs[k].1], b = e[arcs[k].0], c = w[k], f = fl[k], cr = crit.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(", ")))
}

fn workers(r: &mut Rng) -> Question {
    let t = r.int(12, 40);
    let n = r.int(7, 11);
    let v: Vec<i64> = (0..n).map(|_| r.int(3, 12)).collect();
    let s: i64 = v.iter().sum();
    let lb = (s + t - 1) / t;
    q(2, f!("A project has critical time $@t$ days. Its activities have durations (in days)\n**@l**\nEach needs one worker. Calculate the lower bound for the number of workers needed to finish in the critical time.", t, l = list(&v)))
        .int("Lower bound", lb)
        .step(f!(r"Total duration: $@s$ days.", s))
        .step(f!(r"$@s \div @t = @x$. Always round **up**: $@lb$. Show the division, as the method mark needs it.", s, t, x = s3(s as f64 / t as f64), lb))
        .step("This is only a lower bound. Precedence may mean more workers are needed: a scheduling diagram shows that.")
}

fn lp(r: &mut Rng) -> Question {
    // vertex at (x0,y0) from ax+by<=c, dx+ey<=f
    let (x0, y0) = (r.int(2, 9), r.int(2, 9));
    let (a, b, d, e) = (r.int(1, 3), r.int(2, 5), r.int(3, 6), r.int(1, 2));
    if a * e >= d * b {
        return lp(r);
    }
    let (c, f_) = (a * x0 + b * y0, d * x0 + e * y0);
    let (p, w) = (r.int(2, 9), r.int(2, 9));
    let xm = f_ as f64 / d as f64;
    let ym = c as f64 / b as f64;
    let pts = [(0.0, 0.0), (xm, 0.0), (x0 as f64, y0 as f64), (0.0, ym)];
    let val = |q: &(f64, f64)| p as f64 * q.0 + w as f64 * q.1;
    let mut vs: Vec<f64> = pts.iter().map(val).collect();
    let best = vs[2];
    vs.remove(2);
    if vs.iter().any(|v| *v >= best - 1e-9) {
        return lp(r);
    }
    q(5, f!("Maximise $P = @p$ subject to\n$$@a \\le @c, \\quad @d \\le @g, \\quad x \\ge 0, \\quad y \\ge 0$$\nGive the optimal $x$, $y$ and $P$.", p = terms(&[(p, "x"), (w, "y")]), a = terms(&[(a, "x"), (b, "y")]), c, d = terms(&[(d, "x"), (e, "y")]), g = f_))
        .int("$x$", x0)
        .int("$y$", y0)
        .int("$P$", best as i64)
        .step("Draw both lines and shade out the unwanted sides. Then use an objective line, or test every vertex of the feasible region.")
        .step(f!(r"The lines meet where $@a = @c$ and $@d = @g$: $(@x, @y)$. Solve this with simultaneous equations, not by reading the graph.", a = terms(&[(a, "x"), (b, "y")]), c, d = terms(&[(d, "x"), (e, "y")]), g = f_, x = x0, y = y0))
        .step(f!(r"Values of $P$: at $(@a, 0)$ it is $@va$; at $(0, @b)$ it is $@vb$; at $(@x, @y)$ it is $@v$, the largest.", a = s3(xm), va = s3(val(&pts[1])), b = s3(ym), vb = s3(val(&pts[3])), x = x0, y = y0, v = best))
}

fn simplex(r: &mut Rng) -> Question {
    let (p, w) = (r.int(2, 9), r.int(2, 9));
    if p == w {
        return simplex(r);
    }
    let rows: Vec<[i64; 3]> = (0..2).map(|_| [r.int(1, 5), r.int(1, 5), r.int(4, 20) * 2]).collect();
    let c = if p > w { 0 } else { 1 };
    let th: Vec<f64> = rows.iter().map(|x| x[2] as f64 / x[c] as f64).collect();
    if (th[0] - th[1]).abs() < 1e-9 {
        return simplex(r);
    }
    let pr = if th[0] < th[1] { 0 } else { 1 };
    let piv = rows[pr][c];
    let tbl = vec![
        ["Basic", "$x$", "$y$", "$r$", "$s$", "Value"].iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        vec!["$r$".into(), rows[0][0].to_string(), rows[0][1].to_string(), "1".into(), "0".into(), rows[0][2].to_string()],
        vec!["$s$".into(), rows[1][0].to_string(), rows[1][1].to_string(), "0".into(), "1".into(), rows[1][2].to_string()],
        vec!["$P$".into(), format!("−{p}"), format!("−{w}"), "0".into(), "0".into(), "0".into()],
    ];
    let k = if c == 0 { p } else { w };
    q(4, "This is an initial simplex tableau for a maximising problem. Choose the pivot column using the most negative entry in the objective row. State the pivot element, the variable that leaves the basis, and the value of $P$ after one iteration.")
        .fig(Figure::Table { rows: tbl, header: true })
        .int("Pivot", piv)
        .choice("Leaving variable", &["$r$", "$s$"], pr)
        .frac("New value of $P$", k * rows[pr][2], piv)
        .step(f!(r"Most negative in the objective row: $-@k$, in the $@v$ column.", k, v = if c == 0 { "x" } else { "y" }))
        .step(f!(r"$\theta$ values: $@a \div @b = @x$ and $@c \div @d = @y$. Choose the **smallest positive** one: the $@l$ row.", a = rows[0][2], b = rows[0][c], x = s3(th[0]), c = rows[1][2], d = rows[1][c], y = s3(th[1]), l = if pr == 0 { "r" } else { "s" }))
        .step(f!(r"The pivot is $@piv$. Divide that row by it, then add $@k$ times the new row to the objective row: $P = @k \times @t = @v$.", piv, k, t = frac(rows[pr][2], piv), v = frac(k * rows[pr][2], piv)))
        .step("The solution is optimal when the objective row has no negative entries.")
}

fn slack(r: &mut Rng) -> Question {
    let (a, b, c) = (r.int(1, 6), r.int(1, 6), r.int(8, 40));
    let kind = r.int(0, 2) as usize;
    let l = terms(&[(a, "x"), (b, "y")]);
    let sign = [r"\le", r"\ge", "="][kind];
    let o = [f!("$@l + s_1 = @c$", l, c), f!("$@l - s_1 + a_1 = @c$", l, c), f!("$@l + a_1 = @c$", l, c), f!("$@l - s_1 = @c$", l, c)];
    q(2, f!(r"The constraint $@l @sign @c$ is to be used in the two-stage simplex or big-M method. Which equation is correct, where $s_1 \ge 0$ and $a_1 \ge 0$?", l, sign, c))
        .choice("Equation", &[&o[0], &o[1], &o[2], &o[3]], kind)
        .step([
            r"A $\le$ constraint needs only a **slack** variable: the amount left over.",
            r"A $\ge$ constraint needs a **surplus** variable (subtracted) and an **artificial** variable (added). Without $a_1$, setting $x = y = 0$ gives $s_1 < 0$, so there is no starting basic feasible solution.",
            "An equality needs only an **artificial** variable, to give a starting basic feasible solution.",
        ][kind])
        .step("Artificial variables must be driven to zero: by minimising their sum in stage one, or by the large penalty $M$.")
}

fn euler(r: &mut Rng) -> Question {
    let n = net(r, 1, 30);
    let deg = n.degrees();
    let odd: Vec<&str> = deg.iter().zip(&n.nodes).filter(|(d, _)| *d % 2 == 1).map(|(_, n)| n.0.as_str()).collect();
    // make all three outcomes reasonably common
    if odd.len() >= 4 && r.int(0, 3) > 0 {
        return euler(r);
    }
    let i = match odd.len() { 0 => 0, 2 => 1, _ => 2 };
    let sum: usize = deg.iter().sum();
    let mut f = n.fig();
    if let Figure::Network { edges, .. } = &mut f {
        edges.iter_mut().for_each(|e| e.2.clear());
    }
    q(2, "Is this graph Eulerian, semi-Eulerian or neither? Also find the sum of the degrees of its vertices.")
        .fig(f)
        .choice("Type", &["Eulerian", "Semi-Eulerian", "Neither"], i)
        .int("Sum of degrees", sum as i64)
        .step(f!("Degrees: @d.", d = deg.iter().zip(&n.nodes).map(|(d, n)| format!("{} {}", n.0, d)).collect::<Vec<_>>().join(", ")))
        .step(match i {
            0 => "Every degree is even, so it is Eulerian: you can cover every arc once and return to the start.".to_string(),
            1 => f!("Exactly two vertices (@o) are odd, so it is semi-Eulerian: a route covering every arc once starts at one and ends at the other.", o = odd.join(" and ")),
            _ => f!("There are @n odd vertices, so it is neither.", n = odd.len()),
        })
        .step(f!(r"The sum of degrees is twice the number of arcs: $2 \times @e = @s$.", e = sum / 2, s = sum))
}

fn count(r: &mut Rng) -> Question {
    let n = r.int(5, 14);
    match r.int(0, 2) {
        0 => q(2, f!("How many arcs does the complete graph $K_{@n}$ have, and how many arcs are in a spanning tree of it?", n))
            .int("Arcs", n * (n - 1) / 2)
            .int("Spanning tree arcs", n - 1)
            .step(f!(r"Each of the $@n$ vertices joins to $@m$ others, and each arc is counted twice: $\frac{@n \times @m}{2} = @v$.", n, m = n - 1, v = n * (n - 1) / 2))
            .step(f!(r"A tree on $n$ vertices always has $n - 1$ arcs: $@m$.", m = n - 1)),
        1 => {
            let k = r.int(4, 7);
            let mut d: Vec<i64> = (0..k - 1).map(|_| r.int(2, 5)).collect();
            let x = r.int(1, 5);
            if (d.iter().sum::<i64>() + x) % 2 == 1 {
                d[0] += 1;
            }
            let e = (d.iter().sum::<i64>() + x) / 2;
            q(2, f!("A graph has $@e$ arcs and $@k$ vertices. The degrees of all but one of the vertices are $@d$. Find the degree of the last vertex.", e, k, d = list(&d)))
                .int("Degree", x)
                .step(f!(r"The degrees add up to twice the number of arcs: $2 \times @e = @t$.", e, t = 2 * e))
                .step(f!(r"$@t - @s = @x$. This also shows why the number of odd vertices is always even.", t = 2 * e, s = d.iter().sum::<i64>(), x))
        }
        _ => q(2, f!("The travelling salesman problem is to be solved on $K_{@n}$ by checking every Hamiltonian cycle from a fixed start. How many different tours are there if the direction does not matter?", n = n.min(9)))
            .int("Tours", (1..n.min(9)).product::<i64>() / 2)
            .step(f!(r"From the start there are $@m$ choices, then one fewer each time: $@{m}!$ orders.", m = n.min(9) - 1))
            .step(f!(r"Each tour is counted in both directions, so halve it: $\frac{@{m}!}{2} = @v$.", m = n.min(9) - 1, v = (1..n.min(9)).product::<i64>() / 2)),
    }
}
