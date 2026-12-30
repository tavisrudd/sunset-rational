// Read the original von Känel–Matschke Table 1, n=11, text format.
use std::{collections::BTreeSet, env, fs};
const P: [i128; 11] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31];
fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b)
    }
    a.abs()
}
fn smooth(d: i128) -> bool {
    if d == 0 {
        return false;
    }
    let mut x = d.abs();
    x >>= x.trailing_zeros();
    macro_rules! strip {
        ($p:literal) => {
            while x % $p == 0 {
                x /= $p;
            }
        };
    }
    strip!(3);
    strip!(5);
    strip!(7);
    strip!(11);
    strip!(13);
    strip!(17);
    strip!(19);
    strip!(23);
    strip!(29);
    strip!(31);
    x == 1
}
fn table() -> Vec<(i128, i128)> {
    let txt = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let mut seen = BTreeSet::new();
    for row in txt.lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<_> = row.split_whitespace().collect();
        assert_eq!((v.len(), v[2], v[4]), (7, "+", "="));
        let [a, b, c] = [1, 3, 5].map(|i: usize| v[i].parse::<i128>().unwrap());
        assert!(a > 0 && a <= b && a + b == c && c <= 162618817224501 && gcd(a, b) == 1);
        assert!(smooth(a) && smooth(b) && smooth(c));
        let rad: i128 = P
            .into_iter()
            .filter(|&p| a % p == 0 || b % p == 0 || c % p == 0)
            .product();
        assert_eq!(rad, v[0].trim_end_matches(':').parse().unwrap());
        assert!(seen.insert((a, b)));
    }
    assert_eq!(seen.len(), 44641);
    seen.into_iter().collect()
}
fn main() {
    let data = table();
    for square in [false, true] {
        let mut labels = [0i128; 16];
        let mut l = 0;
        for i in 0..32i32 {
            let t = (31 - 2 * i) as i128;
            if square && i.count_ones() % 2 == 0 {
                labels[l] = t;
                l += 1;
            }
            if !square && t > 0 {
                labels[l] = t * t;
                l += 1;
            }
        }
        labels.sort();
        let mut kept = BTreeSet::new();
        let mut tried = 0u64;
        for i in 0..16 {
            for j in i + 1..16 {
                for k in j + 1..16 {
                    if i / 8 != k / 8 {
                        continue;
                    }
                    let (u, v, w) = (labels[i], labels[j], labels[k]);
                    for &(a, b) in &data {
                        let c = a + b;
                        for (x, y) in [(a, c), (b, c), (c, a), (c, b), (-a, b), (-b, a)] {
                            tried += 1;
                            let du = x * (w - u);
                            let dv = y * (w - v);
                            let mut n = du - dv;
                            let mut m = u * n + (v - u) * du;
                            if m == 0 || n == 0 {
                                continue;
                            }
                            let mut count = 3;
                            for h in 0..16 {
                                if h == i || h == j || h == k {
                                    continue;
                                }
                                if smooth(m - labels[h] * n) {
                                    count += 1;
                                    if count == 5 {
                                        break;
                                    }
                                }
                            }
                            if count < 5 {
                                continue;
                            }
                            let g = gcd(m, n) * n.signum();
                            m /= g;
                            n /= g;
                            if square {
                                m = m.abs();
                                if n == 1 && m <= 31 && m % 2 == 1 {
                                    continue;
                                }
                            } else if m > 0 && m.isqrt().pow(2) == m && n.isqrt().pow(2) == n {
                                continue;
                            }
                            kept.insert((m, n));
                        }
                    }
                }
            }
        }
        eprintln!(
            "square={square} tried={tried} kept={} max={}",
            kept.len(),
            kept.iter().map(|(m, n)| m.abs().max(*n)).max().unwrap()
        );
        for (m, n) in kept {
            println!("{} {m} {n}", square as u8);
        }
    }
}
