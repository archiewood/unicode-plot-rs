//! Julia's `StableRNG` stream, needed to regenerate the inputs of golden files.
mod ziggurat;
use ziggurat::{FI, KI, WI};

pub struct StableRng(u128);

impl StableRng {
    pub fn new(seed: u64) -> Self {
        StableRng((seed as u128) << 1 | 1)
    }
    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(0x45a31efc5a35d971261fd0407a968add);
        (self.0 >> 64) as u64 & 0x000f_ffff_ffff_ffff
    }
    pub fn uniform(&mut self) -> f64 {
        f64::from_bits(0x3ff0_0000_0000_0000 | self.bits()) - 1.0
    }
    pub fn normal(&mut self) -> f64 {
        const R: f64 = 3.654_152_885_361_009;
        loop {
            let r = self.bits();
            let rabs = r >> 1;
            let idx = (rabs & 0xff) as usize;
            let x = if r & 1 == 1 { -(rabs as f64) } else { rabs as f64 } * WI[idx];
            if rabs < KI[idx] {
                return x;
            }
            if idx == 0 {
                loop {
                    let xx = -(-self.uniform()).ln_1p() / R;
                    let yy = -(-self.uniform()).ln_1p();
                    if yy + yy > xx * xx {
                        return if rabs >> 8 & 1 == 1 { -R - xx } else { R + xx };
                    }
                }
            } else if (FI[idx - 1] - FI[idx]) * self.uniform() + FI[idx] < (-0.5 * x * x).exp() {
                return x;
            }
        }
    }
    pub fn uniforms(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.uniform()).collect()
    }
    pub fn normals(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.normal()).collect()
    }
}
