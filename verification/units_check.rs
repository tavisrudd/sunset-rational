// Independent enumeration by the signed relation, alternate-index colouring.
use std::collections::BTreeSet;
fn strip(mut x: i128) -> bool {
    if x == 0 {
        return false;
    }
    x = x.abs();
    for p in [31, 29, 23, 19, 17, 13, 11, 7, 5, 3, 2] {
        while x % p == 0 {
            x /= p;
        }
    }
    x == 1
}
fn divisor(mut u: i128, mut v: i128) -> i128 {
    while u != 0 {
        (u, v) = (v % u, u);
    }
    v.abs()
}
fn main() {
    let raw = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut data = BTreeSet::new();
    for row in raw.lines().skip(10) {
        let (lhs, rhs) = row.split_once(": ").unwrap().1.split_once(" = ").unwrap();
        let (a, b) = lhs.split_once(" + ").unwrap();
        let x = a.parse::<i128>().unwrap();
        let y = b.parse::<i128>().unwrap();
        let z = rhs.split_once(' ').unwrap().0.parse::<i128>().unwrap();
        assert!(x > 0 && x <= y && x + y == z && divisor(x, y) == 1);
        assert!(strip(x) && strip(y) && strip(z) && data.insert([x, y, -z]));
    }
    assert_eq!(data.len(), 44641);
    let data: Vec<_> = data.into_iter().collect();
    for sq in 0..=1 {
        let mut ans = BTreeSet::new();
        // Use odd rather than even vertices. Negation swaps them.
        let t: Vec<i128> = if sq == 0 {
            (0..16).map(|j| (2 * j + 1) * (2 * j + 1)).collect()
        } else {
            (-31i128..=31)
                .step_by(2)
                .filter(|&x| ((31 - x) / 2).count_ones() % 2 == 1)
                .collect()
        };
        assert_eq!(t.len(), 16);
        for i in 0..16 {
            for j in (i + 2..16).step_by(2) {
                for k in (j + 2..16).step_by(2) {
                    let (u, v, w) = (t[i], t[j], t[k]);
                    for abc in &data {
                        for r in 0..3 {
                            for s in 0..3 {
                                if r == s {
                                    continue;
                                }
                                // (v-w) d_u, (w-u) d_v, (u-v) d_w proportional to signed abc.
                                let x = (u - v) * abc[r];
                                let y = (v - w) * abc[s];
                                let b = x - y;
                                let a = w * x - u * y;
                                if a == 0 || b == 0 {
                                    continue;
                                }
                                let mut more = 0;
                                for h in (0..16).rev() {
                                    if h != i && h != j && h != k && strip(a - b * t[h]) {
                                        more += 1;
                                        if more == 2 {
                                            break;
                                        }
                                    }
                                }
                                if more < 2 {
                                    continue;
                                }
                                let g = divisor(a, b);
                                let mut m = a / g * b.signum();
                                let n = b.abs() / g;
                                if sq == 0 {
                                    if m > 0
                                        && m.isqrt() * m.isqrt() == m
                                        && n.isqrt() * n.isqrt() == n
                                    {
                                        continue;
                                    }
                                } else {
                                    m = m.abs();
                                    if (1..=31).step_by(2).any(|x| m == n * x) {
                                        continue;
                                    }
                                }
                                ans.insert((m, n));
                            }
                        }
                    }
                }
            }
        }
        for (m, n) in ans {
            println!("{sq} {m} {n}");
        }
    }
}
