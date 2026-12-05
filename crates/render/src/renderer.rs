use std::sync::Arc;

use crate::{EguiPass, MeshData, context::GpuContext, gui::EguiFrame, mesh::Mesh};

pub struct Renderer {
    ctx: GpuContext,
    target: Arc<dyn wgpu::DisplayAndWindowHandle>, // guarda janela + display juntos, para poder recriar a surface depois
    egui: EguiPass,
}

enum FrameStatus {
    Drawn,
    Skipped,
    SurfaceLost,
}

impl Renderer {
    pub async fn new<W>(window: Arc<W>, size: (u32, u32)) -> Self
    where
        W: wgpu::DisplayAndWindowHandle + 'static,
    {
        let target: Arc<dyn wgpu::DisplayAndWindowHandle> = window;
        let ctx = GpuContext::new(Self::surface_target(&target), size).await;
        let egui = EguiPass::new(&ctx.device, ctx.config.format);

        Self { ctx, target, egui }
    }

    fn surface_target(t: &Arc<dyn wgpu::DisplayAndWindowHandle>) -> wgpu::SurfaceTarget<'static> {
        wgpu::SurfaceTarget::DisplayAndWindow(Box::new(t.clone()))
    }

    pub fn create_mesh(&self, data: MeshData) -> Mesh {
        Mesh::from_data(&self.ctx.device, data)
    }

    pub fn run(&mut self, mut ui: EguiFrame, mesh: &Mesh) {
        match self.render(&mut ui, mesh) {
            FrameStatus::Drawn | FrameStatus::Skipped => {}
            FrameStatus::SurfaceLost => {
                self.ctx
                    .recreate_surface(Self::surface_target(&self.target));
            }
        }
    }

    fn render(&mut self, ui: &mut EguiFrame, mesh: &Mesh) -> FrameStatus {
        let surface_texture = match self.ctx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,

            wgpu::CurrentSurfaceTexture::Outdated => {
                self.ctx
                    .surface
                    .configure(&self.ctx.device, &self.ctx.config);
                return FrameStatus::Skipped;
            }
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Timeout => {
                return FrameStatus::Skipped;
            }

            wgpu::CurrentSurfaceTexture::Lost => return FrameStatus::SurfaceLost,

            wgpu::CurrentSurfaceTexture::Validation => {
                log::error!("surface validation error");
                return FrameStatus::Skipped;
            }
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
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.ctx.pipeline);

            render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
            render_pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        }

        let extra = self
            .egui
            .render_pass(&self.ctx, &surface_texture, &mut encoder, ui);

        self.ctx
            .queue
            .submit(extra.into_iter().chain(std::iter::once(encoder.finish())));
        self.ctx.queue.present(surface_texture);

        self.egui.free_textures(ui);

        FrameStatus::Drawn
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
