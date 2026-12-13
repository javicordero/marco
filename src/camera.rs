#[derive(Default, Clone, Copy)]
pub struct Camera {
    pub zoom: Option<f32>,
    pub offset: [f32; 2],
}

#[derive(Clone, Copy)]
pub struct Viewport {
    pub area: [f32; 2],
    pub dpi: f32,
    pub image: [f32; 2],
}

impl Viewport {
    pub fn ratio(self, c: Camera) -> f32 {
        c.zoom.unwrap_or_else(|| {
            (self.area[0] / self.image[0])
                .min(self.area[1] / self.image[1])
                .mul_add(self.dpi, 0.)
                .min(1.)
        })
    }
    pub fn origin(self, c: Camera) -> [f32; 2] {
        let scale = self.ratio(c) / self.dpi;
        std::array::from_fn(|i| (self.area[i] - self.image[i] * scale) * 0.5 + c.offset[i])
    }
    pub fn magnify(self, c: &mut Camera, point: [f32; 2], factor: f32) {
        let old = self.ratio(*c);
        let new = (old * factor).clamp(0.005, 32.);
        for (i, p) in point.iter().enumerate() {
            let delta = p - self.area[i] * 0.5;
            c.offset[i] = delta - (delta - c.offset[i]) * new / old;
        }
        c.zoom = Some(new);
        self.limit(c);
    }
    pub fn limit(self, c: &mut Camera) {
        for i in 0..2 {
            let bound = (self.area[i] + self.image[i] * self.ratio(*c) / self.dpi) * 0.5 - 1.;
            c.offset[i] = c.offset[i].clamp(-bound, bound);
        }
    }
}
