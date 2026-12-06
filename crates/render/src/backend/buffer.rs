use super::geometry::Geometry;

pub struct GeometryBuffer {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,

    vertex_capacity: u64,
    index_capacity: u64,
}

impl GeometryBuffer {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_capacity = 1024;
        let index_capacity = 1024;

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Vertex Buffer"),
            size: vertex_capacity,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Index Buffer"),
            size: index_capacity,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            vertex_buffer,
            index_buffer,
            vertex_capacity,
            index_capacity,
        }
    }

    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, geometry: &Geometry) {
        let vertex_data = bytemuck::cast_slice(&geometry.vertices);

        let index_data = bytemuck::cast_slice(&geometry.indices);

        let vertex_size = vertex_data.len() as u64;
        let index_size = index_data.len() as u64;

        // Garante espaço suficiente para os vértices.
        if vertex_size > self.vertex_capacity {
            self.vertex_capacity = vertex_size.next_power_of_two();

            self.vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Vertex Buffer"),
                size: self.vertex_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        // Garante espaço suficiente para os índices.
        if index_size > self.index_capacity {
            self.index_capacity = index_size.next_power_of_two();

            self.index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Index Buffer"),
                size: self.index_capacity,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }

        if !vertex_data.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, vertex_data);
        }

        if !index_data.is_empty() {
            queue.write_buffer(&self.index_buffer, 0, index_data);
        }
    }

    pub fn vertex_buffer(&self) -> &wgpu::Buffer {
        &self.vertex_buffer
    }

    pub fn index_buffer(&self) -> &wgpu::Buffer {
        &self.index_buffer
    }
}
