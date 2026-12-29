use crate::imagef64::ImageF64;

use super::{kernel1d::Kernel1D, KernelDefinition};

pub(crate) struct Kernel2D {
    x: Kernel1D,
    y: Kernel1D,
}

impl Kernel2D {
    pub fn new<Def: KernelDefinition>(from_size: (u32, u32), to_size: (u32, u32)) -> Self {
        Self {
            x: Kernel1D::new::<Def>(from_size.0, to_size.0),
            y: Kernel1D::new::<Def>(from_size.1, to_size.1),
        }
    }

    pub fn apply(&self, image: &ImageF64) -> ImageF64 {
        let mut tmp = ImageF64::new_empty(image.channels(), self.x.number_out, image.height());
        self.x.apply_horizontal(image, &mut tmp);

        let mut out = ImageF64::new_empty(image.channels(), self.x.number_out, self.y.number_out);

        self.y.apply_vertical(&tmp, &mut out);

        out
    }
}
