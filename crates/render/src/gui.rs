use crate::context::GpuContext;

pub struct EguiFrame {
    pub paint_jobs: Vec<egui::ClippedPrimitive>,
    pub textures_delta: egui::TexturesDelta,
    pub pixels_per_point: f32,
}

pub struct EguiPass {
    renderer: egui_wgpu::Renderer,
    surface_format: wgpu::TextureFormat,
}

impl EguiPass {
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat) -> Self {
        let renderer = egui_wgpu::Renderer::new(
            device,
            surface_format,
            egui_wgpu::RendererOptions::default(),
        );

        Self {
            renderer,
            surface_format,
        }
    }

    pub fn render_pass(
        &mut self,
        ctx: &GpuContext,
        surface_texture: &wgpu::SurfaceTexture,
        encoder: &mut wgpu::CommandEncoder,
        ui: &mut EguiFrame,
    ) {
        self.upload_textures(&ctx.device, &ctx.queue, &ui);

        let extra = self.record(
            &ctx.device,
            &ctx.queue,
            encoder,
            &surface_texture.texture,
            [ctx.config.width, ctx.config.height],
            ui,
        );

        ctx.queue.submit(extra);

        self.free_textures(ui);
    }

    fn upload_textures(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &EguiFrame) {
        for (id, deltas) in &frame.textures_delta.set {
            for delta in deltas {
                self.renderer.update_texture(device, queue, *id, delta);
            }
        }
    }

    /// Grava o passe do egui no encoder. Devolve command buffers extras
    /// que precisam ser submetidos antes do `encoder.finish()`.
    fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::Texture,
        size: [u32; 2],
        frame: &EguiFrame,
    ) -> Vec<wgpu::CommandBuffer> {
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: frame.pixels_per_point,
        };

        let extra =
            self.renderer
                .update_buffers(device, queue, encoder, &frame.paint_jobs, &screen);

        let view = target.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.surface_format),
            ..Default::default()
        });

        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.renderer
                .render(&mut rpass.forget_lifetime(), &frame.paint_jobs, &screen);
        }

        extra
    }

    pub fn free_textures(&mut self, frame: &mut EguiFrame) {
        for id in &frame.textures_delta.free {
            self.renderer.free_texture(id);
        }
        // marca o delta como tratado, senão o Drop do egui dá panic
        frame.textures_delta.clear();
    }
}
