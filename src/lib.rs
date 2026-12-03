//! SpeckHashX: a variable-output hash built from Speck128/256.
//! Experimental and unreviewed.

const IV: u128 = u128::from_le_bytes(*b"SHX/904928916087");
/// Set in the count of earlier bytes on the last chunk.
const LAST: u128 = 1 << 127;
/// Separates the second cipher call of a step from the first.
const C: u128 = 1 << 126;

/// Speck128/256 encryption of `N` blocks under the 32-byte key `a ‖ b`.
/// The key schedule runs in the same loop, so `k` is the key of round `i`.
fn enc<const N: usize>(a: u128, b: u128, v: [u128; N]) -> [u128; N] {
    let (mut k, mut l) = (a as u64, [(a >> 64) as u64, b as u64, (b >> 64) as u64]);
    let mut s = v.map(|v| ((v >> 64) as u64, v as u64));
    // Round `i`: the key word it makes takes the place of the one it used.
    let mut r = |n: &mut u64, i| {
        for (x, y) in &mut s {
            *x = x.rotate_right(8).wrapping_add(*y) ^ k;
            *y = y.rotate_left(3) ^ *x;
        }
        *n = k.wrapping_add(n.rotate_right(8)) ^ i;
        k = k.rotate_left(3) ^ *n;
    };
    for i in (0..33).step_by(3) {
        r(&mut l[0], i);
        r(&mut l[1], i + 1);
        r(&mut l[2], i + 2);
    }
    r(&mut l[0], 33);
    s.map(|(x, y)| (x as u128) << 64 | y as u128)
}

/// Writes output blocks `j` to `j + N - 1` of the final state `h`, `g` over `o`, as far as it goes.
fn out<const N: usize>(h: u128, g: u128, j: usize, o: &mut [u8]) {
    let v = enc(h, g, core::array::from_fn::<_, N, _>(|i| (j + i) as u128));
    for (c, v) in o.chunks_mut(16).zip(v) {
        c.copy_from_slice(&v.to_le_bytes()[..c.len()]);
    }
}

/// Streaming hasher. `finalize` does not consume it, so more data can follow.
#[derive(Clone)]
pub struct Hasher {
    h: u128,
    g: u128,
    /// Total message bytes received.
    t: u128,
    /// The `t % 16` bytes not yet stepped, zero-filled.
    b: [u8; 16],
    n: usize,
}

impl Hasher {
    /// Starts a hash whose output will be `n` bytes long.
    pub fn new(n: usize) -> Self {
        Self {
            h: IV,
            g: n as u128,
            t: 0,
            b: [0; 16],
            n,
        }
    }

    /// Mixes in chunk `m`; `t` is the message bytes before it, with `LAST` set on the last chunk.
    fn step(&mut self, m: u128, t: u128) {
        let x = self.h ^ t;
        let [a, b] = enc(m, self.g, [x, x ^ C]);
        (self.h, self.g) = (a ^ x, b ^ x ^ C);
    }

    /// Feeds more message bytes.
    pub fn update(&mut self, mut d: &[u8]) -> &mut Self {
        let i = self.t as usize % 16;
        if i > 0 {
            // Top up the chunk already begun.
            let k = d.len().min(16 - i);
            self.b[i..i + k].copy_from_slice(&d[..k]);
            (self.t, d) = (self.t + k as u128, &d[k..]);
            if i + k < 16 {
                return self;
            }
            self.step(u128::from_le_bytes(self.b), self.t - 16);
        }
        // Whole chunks skip the buffer, and what is left over starts the next one.
        let mut c = d.chunks_exact(16);
        for c in &mut c {
            self.step(u128::from_le_bytes(c.try_into().unwrap()), self.t);
            self.t += 16;
        }
        let d = c.remainder();
        self.b = [0; 16];
        self.b[..d.len()].copy_from_slice(d);
        self.t += d.len() as u128;
        self
    }

    /// Returns the hash of everything fed so far.
    pub fn finalize(&self) -> Vec<u8> {
        let mut o = vec![0; self.n];
        self.fill(&mut o);
        o
    }

    /// Writes the hash of everything fed so far over `o`, which is `n` bytes long.
    fn fill(&self, o: &mut [u8]) {
        // The last chunk is the 0 to 15 bytes left over; its final byte says how many.
        let (mut s, i) = (self.clone(), self.t % 16);
        s.b[15] = i as u8;
        s.step(u128::from_le_bytes(s.b), (s.t - i) | LAST);
        // One cipher pass gives up to four blocks; a short output asks for no more than it uses.
        match o.len() {
            0 => (),
            1..=16 => out::<1>(s.h, s.g, 0, o),
            17..=32 => out::<2>(s.h, s.g, 0, o),
            _ => (o.chunks_mut(64).enumerate()).for_each(|(j, c)| out::<4>(s.h, s.g, 4 * j, c)),
        }
    }
}

/// Hashes `m` to `n` bytes.
pub fn hash(m: &[u8], n: usize) -> Vec<u8> {
    Hasher::new(n).update(m).finalize()
}

/// Longest input, in bytes, that `base` takes in a base other than 2, 4, 8, 16, 32 and 64.
const MAX: usize = 1024;
const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// The digits of bases 2 to 62: `A` is 10 and `a` is 36.
const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// How many digits the largest value of `n` bytes has in base `r`, which is not a power of two.
fn width(n: usize, r: u32) -> usize {
    // 256^n is never a power of `r`, and up to `MAX` bytes this quotient stays 10^-5 clear of a whole number.
    (8.0 * n as f64 / (r as f64).log2()).ceil() as usize
}

/// Writes the big-endian number `b` in base `r` at the end of `o`, which holds every digit it has.
fn digits(b: &[u8], r: u64, o: &mut [u8]) {
    // Each pass divides by `p`, the largest power of `r` that fits in 32 bits, and gives `k` digits.
    let k = (1..).take_while(|&k| r.pow(k) <= 1 << 32).count();
    let (p, mut i, mut j) = (r.pow(k as u32), 0, o.len());
    // `c / d` and `c % d` by one multiplication with `u64::MAX / d`, which gives the quotient or one less.
    let div = |c: u64, d: u64, m: u64| {
        let q = ((c as u128 * m as u128) >> 64) as u64;
        if c - q * d < d {
            (q, c - q * d)
        } else {
            (q + 1, c - q * d - d)
        }
    };
    let (mp, mr) = (u64::MAX / p, u64::MAX / r);
    let mut n: Vec<u64> = b
        .rchunks(4)
        .rev()
        .map(|c| c.iter().fold(0, |a, &v| a << 8 | v as u64))
        .collect();
    while j > 0 {
        // Skip the words already divided down to zero.
        while n.get(i) == Some(&0) {
            i += 1;
        }
        if i == n.len() {
            break;
        }
        let mut c = 0;
        for v in &mut n[i..] {
            c = c << 32 | *v;
            (*v, c) = div(c, p, mp);
        }
        let e = j;
        j = j.saturating_sub(k);
        for x in o[j..e].iter_mut().rev() {
            let (q, d) = div(c, r, mr);
            (*x, c) = (DIGITS[d as usize], q);
        }
    }
}

/// `b` as text in base `r`.
///
/// Bases 2 to 62 give `b` as one big-endian number in the digits `0-9A-Za-z`, with as many digits as
/// the largest value of that length needs, so base 16 is hex in uppercase. Base 64 is base64url with no `=` at the end.
///
/// # Panics
///
/// If `r` is not 2 to 62 or 64, or if `b` is over 1,024 bytes in a base other than 2, 4, 8, 16, 32 and 64.
pub fn base(b: &[u8], r: u32) -> String {
    let (n, mut o) = (b.len(), vec![]);
    if r == 64 {
        o.reserve(n.div_ceil(3) * 4);
        for c in b.chunks(3) {
            let v = c.iter().fold(0, |a, &x| a << 8 | x as u32) << (24 - 8 * c.len());
            o.extend((0..=c.len()).map(|i| B64[(v >> (18 - 6 * i) & 63) as usize]));
        }
        // Every byte of `o` comes from an ASCII table, here and below, so this never falls back.
        return String::from_utf8(o).unwrap_or_default();
    }
    assert!((2..=62).contains(&r), "base must be 2 to 62, or 64");
    if r.is_power_of_two() {
        // `k` bits to a digit: 8n / k digits, rounded up, worked out so that it cannot wrap round.
        let (k, m) = (r.trailing_zeros(), r.trailing_zeros() as usize);
        o.resize(
            (n / m)
                .saturating_mul(8)
                .saturating_add((n % m * 8).div_ceil(m)),
            0,
        );
        if r == 16 {
            for (c, &v) in o.chunks_exact_mut(2).zip(b) {
                (c[0], c[1]) = (DIGITS[(v >> 4) as usize], DIGITS[(v & 15) as usize]);
            }
        } else {
            // A digit is a whole number of bits: take them from the low end.
            let (mut a, mut c, mut i) = (0, 0, o.len());
            for &v in b.iter().rev() {
                (a, c) = (a | (v as u32) << c, c + 8);
                while c >= k {
                    i -= 1;
                    o[i] = DIGITS[(a & (r - 1)) as usize];
                    (a, c) = (a >> k, c - k);
                }
            }
            if c > 0 {
                o[0] = DIGITS[a as usize];
            }
        }
    } else {
        assert!(n <= MAX, "this base takes at most {MAX} bytes");
        o.resize(width(n, r), b'0');
        digits(b, r as u64, &mut o);
    }
    String::from_utf8(o).unwrap_or_default()
}

#[cfg(feature = "wasm")]
mod wasm {
    use super::{Hasher, base};
    use std::slice;

    #[unsafe(no_mangle)]
    extern "C" fn shx_alloc(n: usize) -> *mut u8 {
        Box::into_raw(vec![0u8; n].into_boxed_slice()) as _
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_free(p: *mut u8, n: usize) {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n)) })
    }

    /// Hashes the `l` bytes at `p` to `n` bytes, written back over them.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_hash(p: *mut u8, l: usize, n: usize) {
        let mut h = Hasher::new(n);
        h.update(unsafe { slice::from_raw_parts(p, l) });
        h.fill(unsafe { slice::from_raw_parts_mut(p, n) });
    }

    #[unsafe(no_mangle)]
    extern "C" fn shx_new(n: usize) -> *mut Hasher {
        Box::into_raw(Box::new(Hasher::new(n)))
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_update(h: *mut Hasher, p: *const u8, n: usize) {
        unsafe { (*h).update(slice::from_raw_parts(p, n)) };
    }

    /// Writes the output bytes at `o`.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_finalize(h: *const Hasher, o: *mut u8) {
        let h = unsafe { &*h };
        h.fill(unsafe { slice::from_raw_parts_mut(o, h.n) });
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_drop(h: *mut Hasher) {
        drop(unsafe { Box::from_raw(h) })
    }

    /// Writes the text of `base` at `o`, which has room for `c` bytes, and returns its length.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn shx_base(p: *const u8, n: usize, r: u32, o: *mut u8, c: usize) -> usize {
        let s = base(unsafe { slice::from_raw_parts(p, n) }, r);
        assert!(s.len() <= c);
        unsafe { o.copy_from_nonoverlapping(s.as_ptr(), s.len()) };
        s.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test vector from the Speck paper, in the byte order of the Speck implementation guide.
    #[test]
    fn speck128_256() {
        let k: [u8; 32] = core::array::from_fn(|i| i as u8);
        let [a, b] = [&k[..16], &k[16..]].map(|v| u128::from_le_bytes(v.try_into().unwrap()));
        let c = enc(a, b, [u128::from_le_bytes(*b"pooner. In those")])[0];
        assert_eq!(
            base(&c.to_le_bytes(), 16),
            "438F189C8DB4EE4E3EF5C00504010941"
        );
    }

    /// Answers from an independent Python implementation of the same design.
    #[test]
    fn known_answers() {
        let p: Vec<u8> = (0..1000).map(|i| (i * 7 % 251) as u8).collect();
        for (m, n, o) in [
            (
                &b""[..],
                32,
                "2353E9FB3E8415144A2BA616B57448957D0A72C4003FD759E6BF96E6A3B57317",
            ),
            (
                b"abc",
                32,
                "F9D38F0C372695B67D5C06C25421BEAEDE279D9A6DA9422CFECFA18E638E96F3",
            ),
            (b"abc", 16, "DBFECC39D9DE1F993D00A90030E89294"),
            (
                b"The quick brown fox jumps over the lazy dog",
                32,
                "EDB6137D9032D6A8E607754A0A29E18702B578D512D119A9F249F5BB4F6AC353",
            ),
            (b"abc", 1, "B3"),
            (b"abc", 17, "80FBA452A1A5ACA9BCBB206541E02E4461"),
            (
                b"abc",
                33,
                "E6D1900BCA0F69A5C8BFE6180B929A6FCC3093942C66EF3AF8BBC48B063008E46B",
            ),
            (
                b"abc",
                48,
                "CEA7D0263ABDC68521723B86EBA5B0E9D27403C092273D372E21521AD610335C045A0029B52A439767003DC567354D34",
            ),
            (
                b"abc",
                65,
                "17D16E52FA4D3C58C3CEBFABA626F3C8BF20C8D21E59D9D43E8F815BADD43EC7\
                 D164C977452FDE6BD8A3D108F9AA24B1D68AE643A1C3F6C20B4DAE5710B0879059",
            ),
            (
                b"abc",
                100,
                "7A41BDAC404270A33A1F3C45F868F67DC3DBA424AA723EEC919F414F89D6D04491B61A19876240DB1CB5689F899379E1\
                 6540AAD99D5239DF6C78E79A9F62385F99990FA0F238CF3E32F8D4E4F9018C9466626CAE2A38066F33BB27ECE2261444\
                 11026525",
            ),
            (
                &[0; 16],
                32,
                "BD4938ADBA89371630C40ED5ADE8EA29F4C1C366C0F26EA17A6DAC4074E4CBAD",
            ),
            (
                &[0; 17],
                32,
                "8424162EE390487CDB4E6E468A923363EA63BB89EA37B254B73BF227EAE7FB4F",
            ),
            (
                &p[..32],
                32,
                "1260B1178D37C0D9477CD98D710C9E8BA0CE350786AF0F8211A15A1991559EE2",
            ),
            (
                &p[..33],
                64,
                "E3A90C0DCE6D78767691510C890A40CF2E2CE8933729BAF072F1ED3E7BFCD523\
                 45B9A8D1B2B0C7089405E5921FF9B8102150844D8A84CAC92857EFF650982D44",
            ),
            (
                &p,
                32,
                "8A0D7524C6EE6EF86B6CFD7DE2727EDE7B74DC8C32430626C892B20380AD5427",
            ),
        ] {
            assert_eq!(base(&hash(m, n), 16), o, "{} bytes -> {n}", m.len());
        }
    }

    /// Answers from Python's big integers and `base64`.
    #[test]
    fn bases() {
        let h = hash(b"abc", 32);
        for (r, o) in [
            (
                2,
                "1111100111010011100011110000110000110111001001101001010110110110011111010101110000000110110000100\
                 1010100001000011011111010101110110111100010011110011101100110100110110110101001010000100010110011\
                 11111011001111101000011000111001100011100011101001011011110011",
            ),
            (
                8,
                "17472343606067115126663725600660452041575273361171663233324502131773175030714343513363",
            ),
            (
                10,
                "112999691306956569769269184981788655759217413943854614658490461780486682220275",
            ),
            (
                16,
                "F9D38F0C372695B67D5C06C25421BEAEDE279D9A6DA9422CFECFA18E638E96F3",
            ),
            (32, "1UEJHS63E9KLMPULO1M2AGGRTBMU4UEPKRD988MFTJT1HPHOT5NJ"),
            (36, "685QRCBN2JAL82OPPUWQ48513J85GC1PQCZM0NIQXOYEJMIJUB"),
            (37, "1N6DHPaAZXaYRF5CZ40A6490WXXANKDRB976MHT6UKYVS64UZZ"),
            (58, "GlCZv1U9WjFaWgqO4ht5kjtDePnC7QvhQah3ks5ruSah"),
            (62, "xEySOeSw03P6yQX1jTkBhtsGxk21oAxPxH4xCtxpHGN"),
            (64, "-dOPDDcmlbZ9XAbCVCG-rt4nnZptqUIs_s-hjmOOlvM"),
        ] {
            assert_eq!(base(&h, r), o, "base {r}");
        }
        assert_eq!(
            base(&hash(b"abc", 100), 36),
            "6SRHQ96UM6OBB88D2X46ANH0XZYPWBKEMSEMWDWD2LNT3OLKNHI2XR2O93LH2XH7M8RWCAJLL5WESMRIMHEZ8HFQXSHERDI2\
             8ILXLP34E234LM6T1JBAVYN9OAO46F67EZIUJ6G35X0IK033RJTTCQ6Z2G5"
        );
        assert_eq!(
            base(&hash(b"abc", 100), 62),
            "26IQD9WPCU4esor7lHUVj1xsEcBIMefYr4oRlQPS5EB0wPWGcIgBMnDi277c1F5o4rp7jyX2qVb0g3gKvbzlpXEYx5BH44htA\
             5JBsGdZZV7xpt6nN5T9WP0U17s6Ni9jlr56SSj"
        );
        assert_eq!(base(&hash(b"abc", 16), 62), "6h7lH5g2lldpEWa6X8YesG");
        assert_eq!(base(&hash(b"abc", 1), 62), "2t");
        // Leading zeros stay.
        for (m, n, r, o) in [
            (
                &b""[..],
                32,
                10,
                "015979212887220042755496585023260168943665753206110443921945613077242631779095",
            ),
            (
                b"",
                32,
                36,
                "0VP4XR6NKTGF2KHKK0SZU4LA2AK25NP163QT437HVY1SJ6LS0N",
            ),
            (b"abc", 5, 3, "00201121220001201110210221"),
            (b"abc", 5, 7, "020555203250446"),
        ] {
            assert_eq!(base(&hash(m, n), r), o, "{n} bytes in base {r}");
        }
        assert_eq!(base(&[0, 0, 5], 10), "00000005");
        assert_eq!(base(&[0, 0, 5], 2), "000000000000000000000101");
        assert_eq!(base(&[255], 8), "377");
        // The test vectors of RFC 4648, with no `=` at the end.
        for (m, o) in [
            ("", ""),
            ("f", "Zg"),
            ("fo", "Zm8"),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg"),
            ("fooba", "Zm9vYmE"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base(m.as_bytes(), 64), o);
        }
        assert_eq!(base(&[0xfb, 0xff], 64), "-_8");
        for r in 2..=62 {
            assert_eq!(base(&[], r), "");
        }
    }

    /// Every base from 2 to 62 against plain integer arithmetic, on values of up to 16 bytes.
    #[test]
    fn bases_match_integers() {
        let (h, d) = (
            hash(b"abc", 400),
            ('0'..='9').chain('A'..='Z').chain('a'..='z'),
        );
        let d: Vec<char> = d.collect();
        for (i, r) in (0..384).flat_map(|i| (2..=62).map(move |r| (i, r))) {
            let n = i % 17;
            let mut b = h[i..i + n].to_vec();
            b[..n.min(i % 5)].fill(0);
            let (mut v, mut m, mut o) = (0, 0, vec![]);
            for &x in &b {
                (v, m) = (v << 8 | x as u128, m << 8 | 255);
            }
            while m > 0 {
                o.push(d[(v % r as u128) as usize]);
                (v, m) = (v / r as u128, m / r as u128);
            }
            let o: String = o.iter().rev().collect();
            assert_eq!(base(&b, r), o, "{b:?} in base {r}");
        }
    }

    /// The width of every base and length against exact arithmetic: the smallest `d` with r^d >= 256^n.
    #[test]
    fn widths_are_exact() {
        for r in (3..=62).filter(|r: &u32| !r.is_power_of_two()) {
            // `p` is r^d in 32-bit words, lowest first.
            let (mut p, mut d) = (vec![1u64], 0);
            for n in 0..=MAX {
                while 32 * p.len() + 32 - p[p.len() - 1].leading_zeros() as usize <= 8 * n {
                    let mut c = 0;
                    for v in &mut p {
                        c += *v * r as u64;
                        (*v, c) = (c & 0xffff_ffff, c >> 32);
                    }
                    p.extend((c > 0).then_some(c));
                    d += 1;
                }
                assert_eq!(width(n, r), d, "{n} bytes in base {r}");
            }
        }
    }

    #[test]
    fn bad_bases_and_long_inputs_are_refused() {
        use std::panic::catch_unwind;
        for r in [0, 1, 63, 65] {
            assert!(catch_unwind(|| base(b"abc", r)).is_err(), "base {r}");
        }
        assert!(catch_unwind(|| base(&[1; 1025], 10)).is_err());
        assert_eq!(base(&[1; 1024], 10).len(), 2467);
        assert_eq!(base(&[1; 1024], 3).len(), 5169);
        assert_eq!(base(&[1; 1025], 8).len(), 2734);
        assert_eq!(base(&[1; 1025], 16).len(), 2050);
        assert_eq!(base(&[1; 4096], 64).len(), 5462);
    }

    #[test]
    fn streaming_matches_one_shot() {
        let m: Vec<u8> = (0..80).collect();
        for l in 0..=m.len() {
            for a in 0..=l {
                for b in [a, (a + 16).min(l), l] {
                    let mut s = Hasher::new(32);
                    s.update(&m[..a]).update(&m[a..b]).update(&m[b..l]);
                    assert_eq!(s.finalize(), hash(&m[..l], 32), "{l} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn finalize_can_be_followed_by_more_data() {
        let mut s = Hasher::new(32);
        assert_eq!(s.update(b"ab").finalize(), hash(b"ab", 32));
        assert_eq!(s.update(b"c").finalize(), hash(b"abc", 32));
    }

    #[test]
    fn inputs_and_lengths_are_separated() {
        assert_ne!(hash(b"abc", 32), hash(b"abc\0", 32));
        assert_ne!(hash(&[0; 16], 32), hash(&[0; 32], 32));
        assert_ne!(hash(b"", 32), hash(&[0], 32));
        assert_ne!(hash(b"abc", 16), hash(b"abc", 32)[..16]);
        assert_eq!(hash(b"abc", 0), []);
    }
}
