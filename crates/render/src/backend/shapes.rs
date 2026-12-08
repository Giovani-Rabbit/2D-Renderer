use crate::{
    Scene, Vertex,
    backend::{
        buffer::DynamicBuffer,
        pipeline::{PipelineDesc, build_pipeline},
        stage::RenderStage,
    },
};

pub struct ShapeStage {
    pipeline: wgpu::RenderPipeline,
    vertices: DynamicBuffer<Vertex>,
    indices: DynamicBuffer<u32>,
}

impl ShapeStage {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shape Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("./shaders/shape.wgsl").into()),
        });

        let pipeline = build_pipeline(
            device,
            PipelineDesc {
                label: "Shape Pipeline",
                shader: &shader,
                layout: None,
                buffers: &[Vertex::layout()],
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                topology: wgpu::PrimitiveTopology::TriangleList,
            },
        );

        Self {
            pipeline,
            vertices: DynamicBuffer::new(device, "shape vb", wgpu::BufferUsages::VERTEX, 256),
            indices: DynamicBuffer::new(device, "shape ib", wgpu::BufferUsages::INDEX, 256),
        }
    }
}

impl RenderStage for ShapeStage {
    fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene: &Scene) {
        match &scene.shapes {
            Some(g) => {
                self.vertices.write(device, queue, &g.vertices);
                self.indices.write(device, queue, &g.indices);
            }
            None => {
                self.vertices.write(device, queue, &[]);
                self.indices.write(device, queue, &[]);
            }
        }
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.indices.len() == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice());
        pass.set_index_buffer(self.indices.slice(), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.indices.len(), 0, 0..1);
    }
}
