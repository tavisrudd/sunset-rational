fn vector(a: u16) -> u16 {
    let k = a.count_ones();
    let x = if k % 2 == 0 { a } else { 31 - a };
    let q = (x.count_ones() / 2) % 2;
    (1 + 2 * (x % 16) + 32 * q as u16) << (6 * (k % 2))
}
fn form(u: u16, v: u16) -> bool {
    let x = (u / 2) % 16;
    let y = (v / 2) % 16;
    let dot = (x & y).count_ones() + x.count_ones() * y.count_ones();
    (dot + u32::from((u & 1) * ((v & 1) + (v >> 5)) + (u >> 5) * (v & 1))) % 2 == 1
}
fn pair(u: u16, v: u16) -> bool {
    form(u % 64, v >> 6) ^ form(v % 64, u >> 6)
}
type Mat = [u16; 12];
fn val(mut n: i32, p: i32) -> i32 {
    assert_ne!(n, 0);
    let mut k = 0;
    while n % p == 0 {
        k += 1;
        n /= p;
    }
    k
}
fn prime_hit(a: i32, b: i32, t: i32) -> bool {
    let mut d = (a - b * t * t).abs();
    let mut p = 2;
    while d > 1 {
        if p * p > d {
            p = d;
        }
        if d % p == 0 {
            if p > 2
                && a % p != 0
                && (1..=31)
                    .step_by(2)
                    .filter(|&j| (a - b * j * j) % p == 0)
                    .count()
                    == 1
            {
                return true;
            }
            while d % p == 0 {
                d /= p;
            }
        }
        p += 1;
    }
    false
}
fn make(flags: [bool; 32], c: bool) -> Mat {
    std::array::from_fn(|i| {
        let x = 1u16 << i;
        let mut y = if c { x ^ (1 << ((i + 6) % 12)) } else { 0 };
        for j in 0..32 {
            if flags[j] && pair(x, vector(j as u16)) {
                y ^= vector(j as u16);
            }
        }
        y
    })
}
fn operators(a: i32, b: i32) -> ([Mat; 21], usize) {
    let mut ops = [[0; 12]; 21];
    let mut k = 0;
    for p in (3i32..32).filter(|&p| (2..p).all(|d| p % d != 0)) {
        if b % p == 0 {
            continue;
        }
        let h = val(a, p);
        let scale = p.pow((h / 2) as u32);
        let u = a / scale / scale;
        let mut roots = [0; 2];
        let mut count = 0;
        for x in 1..p {
            if (u - b * x * x) % p == 0 {
                roots[count] = x;
                count += 1;
            }
        }
        for &r in &roots[..count.max(1)] {
            let flags = std::array::from_fn(|i| {
                let t = 31 - 2 * i as i32;
                let ord = val(a - b * t * t, p);
                let e = if h % 2 != 0 {
                    ord
                } else if r != 0 && (t - scale * r) % (scale * p) == 0 {
                    ord - h / 2
                } else {
                    ord.min(h) / 2
                };
                e % 2 != 0
            });
            let m = make(flags, if h % 2 != 0 { true } else { h % 4 == 2 });
            if m != [0; 12] {
                ops[k] = m;
                k += 1;
            }
        }
    }
    if (a, b) == (153, 1) {
        ops[k] = make(
            std::array::from_fn(|i| {
                let x = 8 - 31 + 2 * i as i32;
                let y = (0..44).fold(1, |y, _| (x * y).rem_euclid(89));
                assert!(y == 1 || y == 88);
                y == 88
            }),
            false,
        );
        k += 1;
    }
    (ops, k)
}
fn act(m: &Mat, x: u16) -> u16 {
    let mut y = 0;
    for i in 0..12 {
        if x & (1 << i) != 0 {
            y ^= m[i];
        }
    }
    y
}
fn put(v: &mut Mat, mut x: u16) -> bool {
    while x != 0 {
        let j = (15 - x.leading_zeros()) as usize;
        if v[j] == 0 {
            v[j] = x;
            return true;
        }
        x ^= v[j];
    }
    false
}
fn check(a: i32, b: i32) -> usize {
    let mut seeds = [0; 32];
    let mut n = 0;
    for j in 0..16 {
        if prime_hit(a, b, 31 - 2 * j) {
            seeds[n] = vector(j as u16);
            seeds[n + 1] = vector(31 - j as u16);
            n += 2;
        }
    }
    if n == 0 {
        assert_eq!((a, b), (217, 1));
        return 0;
    }
    let mut v = [0; 12];
    put(&mut v, seeds[0]);
    put(&mut v, seeds[1]);
    let mut ops = [[0; 12]; 21];
    let mut k = 0;
    let mut extra = false;
    loop {
        let mut changed = false;
        for x in v {
            if x == 0 {
                continue;
            }
            for &y in &seeds[..n] {
                if pair(x, y) {
                    changed |= put(&mut v, y);
                }
            }
            for m in &ops[..k] {
                changed |= put(&mut v, act(m, x));
            }
        }
        if !v.contains(&0) {
            return n / 2;
        }
        if !changed {
            assert!(!extra, "stalled {a}/{b}");
            (ops, k) = operators(a, b);
            extra = true;
        }
    }
}
fn extend(bs: &mut [Mat; 144], mut x: Mat) -> bool {
    while let Some(i) = x.iter().rposition(|&m| m != 0) {
        let j = 12 * i + 15 - x[i].leading_zeros() as usize;
        if bs[j] == [0; 12] {
            bs[j] = x;
            return true;
        }
        for l in 0..12 {
            x[l] ^= bs[j][l];
        }
    }
    false
}
fn bracket(x: &Mat, y: &Mat) -> Mat {
    std::array::from_fn(|i| act(x, y[i]) ^ act(y, x[i]))
}
fn main() {
    let (ops, k) = operators(217, 1);
    let mut bs = [[0; 12]; 144];
    for x in &ops[..k] {
        extend(&mut bs, std::array::from_fn(|i| x[i] ^ act(x, x[i])));
        for y in &ops[..k] {
            extend(&mut bs, bracket(x, y));
        }
    }
    loop {
        let mut changed = false;
        for x in bs {
            if x != [0; 12] {
                for y in &ops[..k] {
                    changed |= extend(&mut bs, bracket(&x, y));
                }
            }
        }
        if !changed {
            break;
        }
    }
    assert_eq!(bs.iter().filter(|&&x| x != [0; 12]).count(), 73);
    let mut hist = [0usize; 17];
    for a in -961i32..=961 {
        if a == 0 {
            continue;
        }
        for b in 1..=if a.abs() > 100 { 1 } else { 100 } {
            if (2..=b).any(|i| a % i == 0 && b % i == 0) {
                continue;
            }
            if (1..=100).any(|r| r * r == a * b) {
                continue;
            }
            hist[check(a, b)] += 1;
        }
    }
    let mut expected = [0usize; 17];
    for row in include_str!("nonsquare.txt")
        .lines()
        .filter(|s| s.starts_with("hist "))
    {
        let mut parts = row.split_whitespace().skip(1);
        let n = parts.next().unwrap().parse::<usize>().unwrap();
        expected[n] += parts.nth(1).unwrap().parse::<usize>().unwrap();
    }
    assert_eq!(hist, expected);
    assert_eq!(hist.iter().sum::<usize>(), 13812);
    println!("13812 verified including 153 with Frobenius and 217 by Lie rank 73");
}
