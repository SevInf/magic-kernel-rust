use super::KernelDefinition;
use crate::ImageF64;

pub(crate) struct Kernel1D {
    pub number_out: u32,
    // map from "out" point to ("in" point, weight);
    weights_map: Vec<Vec<(u32, f64)>>,
}

impl Kernel1D {
    pub fn new<D: KernelDefinition>(number_in: u32, number_out: u32) -> Self {
        let scale_factor = number_out as f64 / number_in as f64;
        let weights_map: Vec<_> = (0..number_out)
            .map(|out| {
                let (first, last) = D::bounds(out, scale_factor);

                let last = last.min(number_in - 1);

                let mut weights = vec![0.0; number_in as usize];
                for in_ in first..=last {
                    weights[in_ as usize] += D::weight(in_, out, scale_factor)
                }
                store_weights(weights, first as usize, last as usize)
            })
            .collect();

        Self {
            number_out,
            weights_map,
        }
    }

    pub fn apply_horizontal(&self, src: &ImageF64, dst: &mut ImageF64) {
        match src.channels() {
            1 => self.apply_horizontal_n::<1>(src, dst),
            2 => self.apply_horizontal_n::<2>(src, dst),
            3 => self.apply_horizontal_n::<3>(src, dst),
            4 => self.apply_horizontal_n::<4>(src, dst),
            _ => self.apply_horizontal_dyn(src, dst),
        }
    }

    fn apply_horizontal_n<const C: usize>(&self, src: &ImageF64, dst: &mut ImageF64) {
        self.for_each_out_pixel(src, dst, |weights, src_row, dst_px| {
            let mut acc = [0.0; C];
            for &(in_x, w) in weights {
                let start = in_x as usize * C;
                let src_px: &[f64; C] = src_row[start..start + C].try_into().unwrap();
                for c in 0..C {
                    acc[c] += w * src_px[c];
                }
            }
            dst_px.copy_from_slice(&acc);
        });
    }

    fn apply_horizontal_dyn(&self, src: &ImageF64, dst: &mut ImageF64) {
        let channels = src.channels() as usize;
        self.for_each_out_pixel(src, dst, |weights, src_row, dst_px| {
            for (channel, dst_value) in dst_px.iter_mut().enumerate() {
                *dst_value = weights
                    .iter()
                    .map(|&(in_x, w)| src_row[in_x as usize * channels + channel] * w)
                    .sum();
            }
        });
    }

    fn for_each_out_pixel(
        &self,
        src: &ImageF64,
        dst: &mut ImageF64,
        mut pixel: impl FnMut(&[(u32, f64)], &[f64], &mut [f64]),
    ) {
        let channels = src.channels() as usize;
        for y in 0..src.height() {
            let src_row = src.row(y);
            let dst_row = dst.row_mut(y);
            for (out_x, dst_px) in dst_row.chunks_exact_mut(channels).enumerate() {
                pixel(&self.weights_map[out_x], src_row, dst_px);
            }
        }
    }

    pub fn apply_vertical(&self, src: &ImageF64, dst: &mut ImageF64) {
        for out_y in 0..self.number_out {
            let dst_row = dst.row_mut(out_y);
            for &(in_y, w) in &self.weights_map[out_y as usize] {
                let src_row = src.row(in_y);
                for (src_value, dst_value) in src_row.iter().zip(dst_row.iter_mut()) {
                    *dst_value += w * src_value
                }
            }
        }
    }
}

fn store_weights(weights: Vec<f64>, min: usize, max: usize) -> Vec<(u32, f64)> {
    let w_slice = &weights[min..=max];
    let sum: f64 = w_slice.iter().sum();
    let norm = 1.0 / sum;

    w_slice
        .iter()
        .enumerate()
        .filter(|(_, weight)| **weight != 0.0)
        .map(|(i, weight)| ((i + min) as u32, *weight * norm))
        .collect()
}
