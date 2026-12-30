fn line(a: u32) -> u32 {
    let mut v = 1 << (a ^ 31);
    for j in 0..5 {
        v ^= 1 << (a ^ (1 << j));
    }
    v
}
fn isolated(a: i64, b: i64, t: i64) -> bool {
    let mut d = (a - b * t).abs();
    assert!(d > 0);
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if d % p != 0 {
            continue;
        }
        if 2 * p > 31 + t.abs() {
            return true;
        }
        while d % p == 0 {
            d /= p;
        }
    }
    d > 1
}
fn odd(mut d: i64, p: i64) -> bool {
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
fn ord(mut a: i64, p: i64) -> i64 {
    let mut h = 0;
    while a % p == 0 {
        h += 1;
        a /= p;
    }
    h
}
fn masks(a: i64, b: i64) -> ([(u32, bool); 20], usize) {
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
fn test(a: i64, b: i64, square: bool) -> (usize, usize) {
    let mut mask = 0u32;
    for i in 0..32 {
        let t = 31 - 2 * i;
        if square {
            if isolated(a, b, t) {
                mask |= 1 << i;
            }
        } else if i < 16 && isolated(a, b * t, t) {
            mask |= (1 << i) | (1 << (31 - i));
        }
    }
    let size = mask.count_ones() as usize;
    if !square && size >= 24 {
        return (size, 12);
    }
    let mut ops = [(0u32, false); 20];
    let mut k = 0;
    if square {
        for p in [3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
            let mut bits = 0;
            for i in 0..32 {
                if odd(a - b * (31 - 2 * i), p) {
                    bits |= 1 << i;
                }
            }
            ops[k] = (bits, odd(a, p) ^ odd(b, p));
            k += 1;
        }
    } else {
        (ops, k) = masks(a, b);
    }
    let mut best = 0;
    let mut seeds = mask;
    while seeds != 0 {
        let i = seeds.trailing_zeros();
        seeds &= seeds - 1;
        if line(i) & mask == 0
            && !ops[..k]
                .iter()
                .any(|&(op, f)| ((op & line(i)).count_ones() % 2 == 1) ^ f)
        {
            continue;
        }
        let mut q = [0u32; 12];
        let mut n = 0;
        let mut base = [0u32; 32];
        add(line(i), &mut base, &mut q, &mut n);
        let mut j = 0;
        while j < n && n < 12 {
            let x = q[j];
            j += 1;
            let mut hits = x & mask;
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
    (size, best)
}
fn main() {
    let mut stats = [[0usize; 13]; 2];
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for l in data.lines() {
        let mut v = l.split_whitespace().map(|s| s.parse::<i64>().unwrap());
        let (sq, a, b) = (v.next().unwrap(), v.next().unwrap(), v.next().unwrap());
        let (size, r) = test(a, b, sq == 1);
        stats[sq as usize][r] += 1;
        if r < 12 {
            println!("{sq} {a} {b} {size} {r}");
        }
    }
    eprintln!("{stats:?}");
}
