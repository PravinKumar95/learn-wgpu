use env_logger;
use glam::camera::rh::{proj::directx, view};
use glam::{Mat4, Vec3};
use image::GenericImageView;
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio::task::block_in_place;
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::window::{Window, WindowId};

struct Camera {
    eye: Vec3,
    up: Vec3,
    target: Vec3,
    aspect: f32,
    fov: f32,
    z_near: f32,
    z_far: f32,
}

impl Camera {
    fn new() -> Self {
        Self {
            eye: Vec3::new(0., 0., 5.),
            up: Vec3::Y,
            target: Vec3::ZERO,
            aspect: 1.,
            fov: 45_f32.to_radians(),
            z_near: 0.1,
            z_far: 100.,
        }
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
}

impl Vertex {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    shader_location: 0,
                    offset: 0 as wgpu::BufferAddress,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    shader_location: 1,
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                },
            ],
        }
    }
}

#[rustfmt::skip]
const VERTICES: &[Vertex] = &[
     // Front face, bottom left, pointing along +Z.
    Vertex { position: [-0.5, -0.5,  0.5], uv: [0.0, 1.0] },
    // Front face, bottom right, same direction.
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [1.0, 1.0] },
    // Front face, top right, same direction.
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [1.0, 0.0] },
    // Front face, top left, same direction.
    Vertex { position: [-0.5,  0.5,  0.5], uv: [0.0, 0.0] },

    // Back face, bottom left, pointing along -Z.
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    // Back face, bottom right.
    Vertex { position: [-0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    // Back face, top right.
    Vertex { position: [-0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    // Back face, top left.
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [0.0, 0.0] },

    // Right face, bottom left, pointing along +X.
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [0.0, 1.0] },
    // Right face, bottom right.
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    // Right face, top right.
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    // Right face, top left.
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [0.0, 0.0] },

    // Left face, bottom left, pointing along -X.
    Vertex { position: [-0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    // Left face, bottom right.
    Vertex { position: [-0.5, -0.5,  0.5], uv: [1.0, 1.0] },
    // Left face, top right.
    Vertex { position: [-0.5,  0.5,  0.5], uv: [1.0, 0.0] },
    // Left face, top left.
    Vertex { position: [-0.5,  0.5, -0.5], uv: [0.0, 0.0] },

    // Top face, bottom left, pointing along +Y.
    Vertex { position: [-0.5,  0.5,  0.5], uv: [0.0, 1.0] },
    // Top face, bottom right.
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [1.0, 1.0] },
    // Top face, top right.
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    // Top face, top left.
    Vertex { position: [-0.5,  0.5, -0.5], uv: [0.0, 0.0] },

    // Bottom face, bottom left, pointing along -Y.
    Vertex { position: [-0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    // Bottom face, bottom right.
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    // Bottom face, top right.
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [1.0, 0.0] },
    // Bottom face, top left.
    Vertex { position: [-0.5, -0.5,  0.5], uv: [0.0, 0.0] },
];

#[rustfmt::skip]
const INDICES: &[u16] = &[
    // Front face, two triangles sharing corners 0 and 2.
     0,  1,  2,   0,  2,  3,
    // Back face, the same pattern shifted by four.
     4,  5,  6,   4,  6,  7,
    // Right face.
     8,  9, 10,   8, 10, 11,
    // Left face.
    12, 13, 14,  12, 14, 15,
    // Top face.
    16, 17, 18,  16, 18, 19,
    // Bottom face.
    20, 21, 22,  20, 22, 23,
];

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    view_proj: Mat4,
}

impl Uniforms {
    fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY,
        }
    }
    fn update(&mut self, camera: &Camera, angle: f32) {
        let model = Mat4::from_rotation_x(angle);
        let view = view::look_at_mat4(camera.eye, camera.target, camera.up);
        let proj = directx::perspective(camera.fov, camera.aspect, camera.z_near, camera.z_far);
        self.view_proj = proj * view * model
    }
}

struct State {
    window: Arc<Window>,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    size: winit::dpi::PhysicalSize<u32>,
    render_pipeline: wgpu::RenderPipeline,
    texture_bind_group: wgpu::BindGroup,
    depth_view: wgpu::TextureView,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    uniforms: Uniforms,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    num_indices: u32,
    frame_count: u32,
    camera: Camera,
}

impl State {
    async fn new(display_handle: OwnedDisplayHandle, window: Arc<Window>) -> State {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            backend_options: wgpu::BackendOptions::default(),
            display: Some(Box::new(display_handle)),
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
        });
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .unwrap();
        let limits = adapter.limits();
        println!("Max texture size: {:?}", limits.max_texture_dimension_2d);
        println!("Max buffer size: {:?}", limits.max_buffer_size);

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Main Device"),
                ..Default::default()
            })
            .await
            .unwrap();

        let size = window.inner_size();

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("./shader.wgsl").into()),
        });

        let surface_capabilities = surface.get_capabilities(&adapter);

        let desired_format = surface_capabilities
            .formats
            .iter()
            .find(|f| f.has_srgb_suffix())
            .copied()
            .unwrap_or(surface_capabilities.formats[0]);

        let image_bytes = include_bytes!("./assets/crate.png");
        let image = image::load_from_memory(image_bytes).expect("Image to be loaded");
        let (img_w, img_h) = image.dimensions();
        let rgba = image.to_rgba8();

        let texture_size = wgpu::Extent3d {
            width: img_w,
            height: img_h,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Texture buffer"),
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            size: texture_size,
            view_formats: &[],
            mip_level_count: 1,
            sample_count: 1,
        });

        let depth_view = State::create_depth_view(
            &device,
            wgpu::Extent3d {
                width: size.width.max(1),
                height: size.height.max(1),
                depth_or_array_layers: 1,
            },
        );

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Sampler buffer"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                aspect: wgpu::TextureAspect::All,
                origin: wgpu::Origin3d::ZERO,
                texture: &texture,
                mip_level: 0,
            },
            &rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * img_w),
                rows_per_image: Some(img_h),
            },
            texture_size,
        );
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Texture bind group layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        count: None,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        count: None,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    },
                ],
            });

        let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Bind group descriptor"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let uniforms = Uniforms::new();
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("uniform buffer"),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            contents: bytemuck::cast_slice(&[uniforms]),
        });

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uniform bind group layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    count: None,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    visibility: wgpu::ShaderStages::VERTEX,
                }],
            });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform bind group"),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            layout: &uniform_bind_group_layout,
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render pipeline layout"),
                bind_group_layouts: &[
                    Some(&texture_bind_group_layout),
                    Some(&uniform_bind_group_layout),
                ],
                ..Default::default()
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vert_main"),
                buffers: &[Some(Vertex::desc())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("frag_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: desired_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::all(),
                })],
            }),
            cache: None,
            depth_stencil: Some(wgpu::DepthStencilState {
                depth_write_enabled: Some(true),
                format: wgpu::TextureFormat::Depth32Float,
                bias: wgpu::DepthBiasState::default(),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState {
                    ..Default::default()
                },
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            multiview_mask: None,
            multisample: wgpu::MultisampleState {
                alpha_to_coverage_enabled: false,
                count: 1,
                mask: !0,
            },
        });

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex buffer"),
            usage: wgpu::BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(VERTICES),
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index buffer"),
            usage: wgpu::BufferUsages::INDEX,
            contents: bytemuck::cast_slice(INDICES),
        });

        let camera = Camera::new();
        let state = Self {
            window,
            instance,
            adapter,
            device,
            queue,
            size,
            surface,
            render_pipeline,
            texture_bind_group,
            depth_view,
            vertex_buffer,
            index_buffer,
            uniforms,
            uniform_buffer,
            uniform_bind_group,
            num_indices: INDICES.len() as u32,
            frame_count: 0,
            camera,
        };

        state.configure_surface();
        state
    }
    fn configure_surface(&self) {
        let surface_capabilities = self.surface.get_capabilities(&self.adapter);
        let desired_format = surface_capabilities
            .formats
            .iter()
            .find(|f| f.has_srgb_suffix())
            .copied()
            .unwrap_or(surface_capabilities.formats[0]);
        let size = self.size;
        let surface_config = wgpu::SurfaceConfiguration {
            format: desired_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            alpha_mode: surface_capabilities.alpha_modes[0],
            width: size.width,
            height: size.height,
            view_formats: vec![],
            present_mode: wgpu::PresentMode::Fifo,
            color_space: wgpu::SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
        };
        self.surface.configure(&self.device, &surface_config);
    }
    fn create_depth_view(device: &wgpu::Device, size: wgpu::Extent3d) -> wgpu::TextureView {
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth texture"),
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: None,
            format: wgpu::TextureFormat::Depth32Float,
            mip_level_count: 1,
            sample_count: 1,
            size,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        depth_view
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.size.width = width;
        self.size.height = height;
        self.configure_surface();
        self.camera.resize(width, height);
        self.depth_view = Self::create_depth_view(
            &self.device,
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
    fn render(&mut self) {
        self.frame_count += 1;
        self.uniforms
            .update(&self.camera, self.frame_count as f32 * 0.01);
        self.queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[self.uniforms]),
        );
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Timeout => {
                return;
            }
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                drop(texture);
                self.configure_surface();
                return;
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.configure_surface();
                return;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                unreachable!("no error scope registered, so validation errors will panic")
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self.instance.create_surface(self.window.clone()).unwrap();
                self.configure_surface();
                return;
            }
        };
        let texture_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &texture_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        render_pass.set_bind_group(0, Some(&self.texture_bind_group), &[]);
        render_pass.set_bind_group(1, Some(&self.uniform_bind_group), &[]);
        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw_indexed(0..self.num_indices, 0, 0..1);
        drop(render_pass);
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(surface_texture);
    }
}

#[derive(Default)]
struct App {
    state: Option<State>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("Learn wgpu"))
                .unwrap(),
        );
        let handle = Handle::current();
        block_in_place(|| {
            handle.block_on(async {
                let state = State::new(event_loop.owned_display_handle(), window.clone()).await;
                self.state = Some(state);
            });
        });
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let state = self.state.as_mut().unwrap();
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                state.render();
                state.window.request_redraw();
            }
            WindowEvent::Resized(size) => {
                state.resize(size.width, size.height);
            }
            _ => (),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();
    event_loop.run_app(&mut app)?;
    Ok(())
}
