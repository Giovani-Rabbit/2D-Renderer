use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 2], // 8 bytes
    pub color: [f32; 4],    // 16 bytes
    pub uv: [f32; 2],       // 8 bytes
}

impl Vertex {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBS: [wgpu::VertexAttribute; 3] =
            wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];

        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBS,
        }
    }
}

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl MeshData {
    pub fn triangle() -> Self {
        Self {
            vertices: vec![
                Vertex {
                    position: [0.0, 0.5],
                    color: [1.0, 0.0, 0.0, 1.0],
                    uv: [0.5, 0.0],
                },
                Vertex {
                    position: [-0.5, -0.5],
                    color: [0.0, 1.0, 0.0, 1.0],
                    uv: [0.0, 1.0],
                },
                Vertex {
                    position: [0.5, -0.5],
                    color: [0.0, 0.0, 1.0, 1.0],
                    uv: [1.0, 1.0],
                },
            ],
            indices: vec![0, 1, 2],
        }
    }

    pub fn quad() -> Self {
        let branco = [1.0, 1.0, 0.0, 0.0];
        Self {
            vertices: vec![
                Vertex {
                    position: [-0.5, 0.5],
                    color: branco,
                    uv: [0.0, 0.0],
                },
                Vertex {
                    position: [-0.5, -0.5],
                    color: branco,
                    uv: [0.0, 1.0],
                },
                Vertex {
                    position: [0.5, -0.5],
                    color: branco,
                    uv: [1.0, 1.0],
                },
                Vertex {
                    position: [0.5, 0.5],
                    color: branco,
                    uv: [1.0, 0.0],
                },
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
        }
    }
}

pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

impl Mesh {
    pub fn from_data(device: &wgpu::Device, data: MeshData) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(&data.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(&data.indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            vertex_buffer,
            index_buffer,
            index_count: data.indices.len() as u32,
        }
    }
}
