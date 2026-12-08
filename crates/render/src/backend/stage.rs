use crate::Geometry;

#[derive(Default)]
pub struct Scene {
    pub shapes: Option<Geometry>,
    // pub text: Option<TextBatch>,
    // pub images: Option<Vec<ImageDraw>>,
}

pub trait RenderStage {
    fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene: &Scene);
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>);
}
