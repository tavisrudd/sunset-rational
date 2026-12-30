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
fn val(mut n: i64, p: i64) -> i64 {
    assert_ne!(n, 0);
    let mut k = 0;
    while n % p == 0 {
        k += 1;
        n /= p;
    }
    k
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
fn operators(a: i64, b: i64) -> ([Mat; 21], usize) {
    let mut ops = [[0; 12]; 21];
    let mut k = 0;
    for p in (3i64..32).filter(|&p| (2..p).all(|d| p % d != 0)) {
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
                let t = 31 - 2 * i as i64;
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
fn prime_hit(mut d: i64, t: i64) -> bool {
    assert_ne!(d, 0);
    d = d.abs();
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if d % p != 0 {
            continue;
        }
        if p != 2 && t % p != 0 && (-31..=31).step_by(2).all(|x| x == t || (x - t) % p != 0) {
            return true;
        }
        while d % p == 0 {
            d /= p;
        }
    }
    d != 1
}
fn square_ops(m: i64, n: i64) -> ([Mat; 21], usize) {
    let mut ops = [[0; 12]; 21];
    for (j, p) in [3, 5, 7, 11, 13, 17, 19, 23, 29, 31]
        .into_iter()
        .enumerate()
    {
        let flags =
            std::array::from_fn(|i| (val(m - n * (31 - 2 * i as i64), p) - val(n, p)) % 2 != 0);
        ops[j] = make(flags, (val(m, p) - val(n, p)) % 2 != 0);
    }
    (ops, 10)
}
fn grow(seeds: &[u16], ops: &[Mat]) -> bool {
    for &seed in seeds {
        if !seeds.iter().any(|&y| pair(seed, y)) && !ops.iter().any(|op| pair(seed, act(op, seed)))
        {
            continue;
        }
        let mut v = [0u16; 12];
        put(&mut v, seed);
        loop {
            let mut changed = false;
            for x in v {
                if x == 0 {
                    continue;
                }
                for &y in seeds {
                    if pair(x, y) {
                        changed |= put(&mut v, y);
                    }
                }
                for m in ops {
                    changed |= put(&mut v, act(m, x));
                }
                if !v.contains(&0) {
                    return true;
                }
            }
            if !changed {
                break;
            }
        }
        if ops.is_empty() {
            return false;
        }
    }
    false
}
fn main() {
    let raw = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut count = [0; 2];
    for row in raw.lines() {
        let mut fields = row.split_whitespace().map(|x| x.parse::<i64>().unwrap());
        let (sq, a, b) = (
            fields.next().unwrap(),
            fields.next().unwrap(),
            fields.next().unwrap(),
        );
        count[sq as usize] += 1;
        let mut v = [0u16; 32];
        let mut n = 0;
        for i in 0..32 {
            let t = 31 - 2 * i;
            if prime_hit(a - b * (if sq == 1 { t } else { t * t }), t) {
                v[n] = vector(i as u16);
                n += 1;
            }
        }
        if grow(&v[..n], &[]) {
            continue;
        }
        let (ops, k) = if sq == 1 {
            square_ops(a, b)
        } else {
            operators(a, b)
        };
        if !grow(&v[..n], &ops[..k]) {
            println!("{row}");
        }
    }
    assert_eq!(count, [589487, 673289]);
}
