fn line(a: u32) -> u32 {
    let mut v = 1 << (a ^ 31);
    for j in 0..5 {
        v ^= 1 << (a ^ (1 << j));
    }
    v
}
fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}
fn square(x: i32) -> bool {
    x >= 0 && x.isqrt().pow(2) == x
}
fn isolated(a: i32, b: i32, t: i32) -> bool {
    let mut d = (a - b * t * t).abs();
    assert!(d > 0);
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if d % p != 0 {
            continue;
        }
        if 2 * p > 31 + t {
            return true;
        }
        while d % p == 0 {
            d /= p;
        }
    }
    d > 1
}
fn odd(mut d: i32, p: i32) -> bool {
    let mut bit = false;
    while d % p == 0 {
        d /= p;
        bit = !bit;
    }
    bit
}
fn add(mut v: u32, base: &mut [u32; 32], q: &mut [u32; 12], n: &mut usize) {
    let w = v;
    while v != 0 {
        let i = v.trailing_zeros() as usize;
        if base[i] == 0 {
            base[i] = v;
            q[*n] = w;
            *n += 1;
            return;
        }
        v ^= base[i];
    }
}
fn test(a: i32, b: i32, frob: bool) -> (u32, usize) {
    let mut mask = 0u32;
    for i in 0..16 {
        if isolated(a, b, 31 - 2 * i) {
            mask |= (1 << i) | (1 << (31 - i));
        }
    }
    let count = mask.count_ones() / 2;
    if count >= 12 {
        return (count, 12);
    }
    let (mut ops, mut k) = masks(a, b);
    if frob {
        assert_eq!((a, b), (153, 1));
        let mut v = 0;
        for i in 0..32 {
            let d = 8 - 31 + 2 * i;
            assert_ne!(d % 89, 0);
            if !(1..89).any(|x| (x * x - d) % 89 == 0) {
                v |= 1 << i;
            }
        }
        ops[k] = (v, false);
        k += 1;
    }
    let mut best = 0;
    while mask != 0 {
        let mut base = [0u32; 32];
        let mut q = [0u32; 12];
        let mut n = 0;
        let i = mask.trailing_zeros();
        mask ^= 1 << i;
        add(line(i), &mut base, &mut q, &mut n);
        let mut j = 0;
        while j < n {
            let x = q[j];
            j += 1;
            let mut hits = x & mask;
            mask ^= hits;
            while hits != 0 {
                add(line(hits.trailing_zeros()), &mut base, &mut q, &mut n);
                hits &= hits - 1;
            }
            for &(op, flip) in &ops[..k] {
                let mut v = x & op;
                let mut y = if flip { x ^ x.reverse_bits() } else { 0 };
                while v != 0 {
                    y ^= line(v.trailing_zeros());
                    v &= v - 1;
                }
                add(y, &mut base, &mut q, &mut n);
            }
        }
        best = best.max(n);
        if best == 12 {
            break;
        }
    }
    (count, best)
}
fn main() {
    let mut total = 0;
    let mut hist = [[0usize; 13]; 17];
    for b in 1..=100 {
        let max = if b == 1 { 961 } else { 100 };
        for a in -max..=max {
            if a == 0 || gcd(a, b) != 1 || (square(a) && square(b)) {
                continue;
            }
            let (n, r) = test(a, b, false);
            total += 1;
            hist[n as usize][r] += 1;
            if r != 12 {
                println!("miss {a} {b} {n} {r}");
            }
        }
    }
    println!("total {total}");
    println!("153 with 89 {:?}", test(153, 1, true));
    lie(217);
    for (n, row) in hist.iter().enumerate() {
        for (r, k) in row.iter().enumerate() {
            if *k != 0 {
                println!("hist {n} {r} {k}");
            }
        }
    }
}
fn ord(mut a: i32, p: i32) -> i32 {
    let mut h = 0;
    while a % p == 0 {
        h += 1;
        a /= p;
    }
    h
}
fn masks(a: i32, b: i32) -> ([(u32, bool); 20], usize) {
    let mut out = [(0, false); 20];
    let mut n = 0;
    for p in [3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if b % p == 0 {
            continue;
        }
        let h = ord(a, p);
        if h % 2 != 0 {
            let mut v = 0;
            for i in 0..32 {
                if 2 * ord(31 - 2 * i, p) > h {
                    v |= 1u32 << i;
                }
            }
            out[n] = (v, true);
            n += 1;
            continue;
        }
        let k = h / 2;
        let u = a / p.pow(h as u32);
        let r = (1..=p / 2).find(|r| (u - b * r * r) % p == 0);
        let mut v = 0;
        for i in 0..32 {
            let t = 31 - 2 * i;
            let l = ord(t, p);
            let mut bit = k.min(l) % 2 != 0;
            if l == k && r == Some((t / p.pow(k as u32)).rem_euclid(p)) {
                bit ^= odd(a - b * t * t, p);
            }
            if bit {
                v |= 1u32 << i;
            }
        }
        out[n] = (v, k % 2 != 0);
        out[n + 1] = (v.reverse_bits(), k % 2 != 0);
        n += 2;
    }
    (out, n)
}
type Mat = [u32; 32];
fn eval(m: &Mat, mut x: u32) -> u32 {
    let mut y = 0;
    while x != 0 {
        let i = x.trailing_zeros();
        x ^= 1 << i;
        y ^= m[i as usize];
    }
    y
}
fn right(a: &Mat, b: &Mat) -> Mat {
    b.map(|x| eval(a, x))
}
fn xor(a: Mat, b: Mat) -> Mat {
    std::array::from_fn(|i| a[i] ^ b[i])
}
fn red(m: Mat) -> Mat {
    std::array::from_fn(|i| eval(&m, line(i as u32)))
}
fn insert(m: Mat, bs: &mut [Mat; 1024], q: &mut Vec<Mat>) {
    let mut r = red(m);
    while let Some(i) = r.iter().position(|&x| x != 0) {
        let j = 32 * i + r[i].trailing_zeros() as usize;
        if bs[j] == [0; 32] {
            bs[j] = r;
            q.push(m);
            return;
        }
        r = xor(r, bs[j]);
    }
}
fn lie(a: i32) {
    let (ops, k) = masks(a, 1);
    let mut bs = [[0; 32]; 1024];
    let mut q = Vec::with_capacity(144);
    let mut gen = Vec::with_capacity(20);
    for &(op, f) in &ops[..k] {
        let m: Mat = std::array::from_fn(|j| {
            let x = 1u32 << j;
            (if f { x ^ x.reverse_bits() } else { 0 })
                ^ (if x & op != 0 { line(j as u32) } else { 0 })
        });
        gen.push(m);
        insert(xor(m, right(&m, &m)), &mut bs, &mut q);
    }
    for m in &gen {
        for n in &gen {
            insert(xor(right(m, n), right(n, m)), &mut bs, &mut q);
        }
    }
    let mut i = 0;
    while i < q.len() {
        for m in &gen {
            insert(xor(right(m, &q[i]), right(&q[i], m)), &mut bs, &mut q);
        }
        i += 1;
    }
    println!("{a} Lie {}", q.len());
    assert!(q.len() >= 73);
}
