use bytemuck::Pod;
use std::marker::PhantomData;

pub struct DynamicBuffer<T: Pod> {
    buffer: wgpu::Buffer,
    capacity: u64, // em bytes
    len: u32,      // em elementos, do último write
    usage: wgpu::BufferUsages,
    label: &'static str,
    _marker: PhantomData<T>,
}

impl<T: Pod> DynamicBuffer<T> {
    pub fn new(
        device: &wgpu::Device,
        label: &'static str,
        usage: wgpu::BufferUsages,
        initial_elements: u64,
    ) -> Self {
        let capacity = initial_elements * size_of::<T>() as u64;
        Self {
            buffer: Self::alloc(device, label, usage, capacity),
            capacity,
            len: 0,
            usage,
            label,
            _marker: PhantomData,
        }
    }

    fn alloc(
        device: &wgpu::Device,
        label: &str,
        usage: wgpu::BufferUsages,
        size: u64,
    ) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[T]) {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let needed = bytes.len() as u64;

        if needed > self.capacity {
            self.capacity = needed.next_power_of_two();
            self.buffer = Self::alloc(device, self.label, self.usage, self.capacity);
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.buffer, 0, bytes);
        }
        self.len = data.len() as u32;
    }

    pub fn len(&self) -> u32 {
        self.len
    }

    /// Só a parte realmente usada.
    pub fn slice(&self) -> wgpu::BufferSlice<'_> {
        self.buffer.slice(..self.len as u64 * size_of::<T>() as u64)
    }
}
