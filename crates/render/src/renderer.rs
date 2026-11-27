use crate::context::GpuContext;

pub struct Renderer {
    ctx: GpuContext,
}

pub enum FrameStatus {
    Ok,
    SurfaceLost,
}

impl Renderer {
    pub async fn new(window: impl Into<wgpu::SurfaceTarget<'static>>, size: (u32, u32)) -> Self {
        let ctx = GpuContext::new(window, size).await;
        Self { ctx }
    }

    pub fn render(&mut self) -> FrameStatus {
        let surface_texture = match self.ctx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Validation => return FrameStatus::SurfaceLost,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.ctx
                    .surface
                    .configure(&self.ctx.device, &self.ctx.config);
                return FrameStatus::Ok;
            }
            wgpu::CurrentSurfaceTexture::Lost => return FrameStatus::SurfaceLost,
        };

        let texture_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLUE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        self.ctx.queue.submit(std::iter::once(encoder.finish()));
        self.ctx.queue.present(surface_texture);

        FrameStatus::Ok
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 {
            self.ctx.config.width = w;
            self.ctx.config.height = h;
            self.ctx
                .surface
                .configure(&self.ctx.device, &self.ctx.config);
        }
    }

    pub fn recreate_surface(&mut self, target: impl Into<wgpu::SurfaceTarget<'static>>) {
        self.ctx.recreate_surface(target);
    }
}
