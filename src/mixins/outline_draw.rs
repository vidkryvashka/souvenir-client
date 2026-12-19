fn outline_draw(world: &mut WorldDrawn<'_>) {
    let (vertex_bytes, quad_count) = mod_souvenir::take_sharp_outline_bytes();
    if quad_count == 0 || world.size[0] == 0 || world.size[1] == 0 {
        return;
    }
    let radius_px = mod_souvenir::sharp_outline_radius_px();

    const SIL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const WGSL: &str = r#"
struct SilUniform {
    view_proj: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> sil_u: SilUniform;
@group(0) @binding(1) var atlas_tex: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct SilOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex fn vs_sil(
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> SilOut {
    var out: SilOut;
    out.clip = sil_u.view_proj * vec4<f32>(pos, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@fragment fn fs_sil(in: SilOut) -> @location(0) vec4<f32> {
    if textureSampleLevel(atlas_tex, atlas_sampler, in.uv, 0.0).a == 0.0 {
        discard;
    }
    return vec4<f32>(in.color.rgb, 1.0);
}

struct EdgeParams {
    radius: u32,
    is_srgb: u32,
    _pad0: u32,
    _pad1: u32,
};
@group(0) @binding(0) var sil_tex: texture_2d<f32>;
@group(0) @binding(1) var<uniform> edge_u: EdgeParams;

struct PostOut {
    @builtin(position) clip: vec4<f32>,
};

@vertex fn vs_quad(@builtin(vertex_index) i: u32) -> PostOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var out: PostOut;
    out.clip = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    return out;
}

fn emit_color(rgb: vec3<f32>) -> vec4<f32> {
    if edge_u.is_srgb != 0u {
        return vec4<f32>(pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(2.2)), 1.0);
    }
    return vec4<f32>(rgb, 1.0);
}

@fragment fn fs_edge(in: PostOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(sil_tex));
    let max_p = dims - vec2<i32>(1, 1);
    let p = clamp(vec2<i32>(in.clip.xy), vec2<i32>(0, 0), max_p);
    let center = textureLoad(sil_tex, p, 0);
    if center.a >= 0.5 {
        discard;
    }
    let r = i32(clamp(edge_u.radius, 1u, 4u));
    let r2 = r * r;
    // Check nearest ring first so the closest silhouette pixel wins cleanly.
    for (var ring = 1; ring <= r; ring = ring + 1) {
        let c0 = textureLoad(sil_tex, clamp(p + vec2<i32>( ring,     0), vec2<i32>(0, 0), max_p), 0);
        if c0.a >= 0.5 { return emit_color(c0.rgb); }
        let c1 = textureLoad(sil_tex, clamp(p + vec2<i32>(-ring,     0), vec2<i32>(0, 0), max_p), 0);
        if c1.a >= 0.5 { return emit_color(c1.rgb); }
        let c2 = textureLoad(sil_tex, clamp(p + vec2<i32>(    0,  ring), vec2<i32>(0, 0), max_p), 0);
        if c2.a >= 0.5 { return emit_color(c2.rgb); }
        let c3 = textureLoad(sil_tex, clamp(p + vec2<i32>(    0, -ring), vec2<i32>(0, 0), max_p), 0);
        if c3.a >= 0.5 { return emit_color(c3.rgb); }
    }
    if r >= 2 {
        for (var dy = -r; dy <= r; dy = dy + 1) {
            if dy == 0 { continue; }
            for (var dx = -r; dx <= r; dx = dx + 1) {
                if dx == 0 || dx * dx + dy * dy > r2 { continue; }
                let n = textureLoad(sil_tex, clamp(p + vec2<i32>(dx, dy), vec2<i32>(0, 0), max_p), 0);
                if n.a >= 0.5 { return emit_color(n.rgb); }
            }
        }
    }
    discard;
}
"#;

    struct Target {
        size: [u32; 2],
        _tex: wgpu::Texture,
        view: wgpu::TextureView,
        edge_group: wgpu::BindGroup,
    }

    struct GpuState {
        device: wgpu::Device,
        color_format: wgpu::TextureFormat,
        sil_pipeline: wgpu::RenderPipeline,
        sil_layout: wgpu::BindGroupLayout,
        sil_uniform: wgpu::Buffer,
        atlas_sampler: wgpu::Sampler,
        fallback_white_view: wgpu::TextureView,
        edge_pipeline: wgpu::RenderPipeline,
        edge_layout: wgpu::BindGroupLayout,
        edge_uniform: wgpu::Buffer,
        vertex_buf: wgpu::Buffer,
        vertex_cap: u64,
        index_buf: wgpu::Buffer,
        index_quad_cap: u32,
        target: Option<Target>,
    }

    impl GpuState {
        fn new(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            color_format: wgpu::TextureFormat,
        ) -> Self {
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Souvenir sharp ESP outline"),
                source: wgpu::ShaderSource::Wgsl(WGSL.into()),
            });

            let sil_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Souvenir outline silhouette layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
            let sil_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Souvenir outline silhouette pipeline layout"),
                bind_group_layouts: &[Some(&sil_layout)],
                ..Default::default()
            });
            let vertex_attrs = [
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: 20,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Unorm8x4,
                },
            ];
            let vertex_layout = wgpu::VertexBufferLayout {
                array_stride: 24,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex_attrs,
            };
            let sil_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Souvenir outline silhouette"),
                layout: Some(&sil_pl),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_sil"),
                    compilation_options: Default::default(),
                    buffers: &[Some(vertex_layout)],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_sil"),
                    compilation_options: Default::default(),
                    targets: &[Some(SIL_FORMAT.into())],
                }),
                multiview_mask: None,
                cache: None,
            });

            let edge_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Souvenir outline edge layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });
            let edge_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Souvenir outline edge pipeline layout"),
                bind_group_layouts: &[Some(&edge_layout)],
                ..Default::default()
            });
            let edge_target = wgpu::ColorTargetState {
                format: color_format,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                }),
                write_mask: wgpu::ColorWrites::COLOR,
            };
            let edge_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Souvenir outline edge"),
                layout: Some(&edge_pl),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_quad"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_edge"),
                    compilation_options: Default::default(),
                    targets: &[Some(edge_target)],
                }),
                multiview_mask: None,
                cache: None,
            });

            let sil_uniform = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Souvenir outline view_proj"),
                size: 64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let edge_uniform = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Souvenir outline edge params"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("Souvenir outline nearest"),
                mag_filter: wgpu::FilterMode::Nearest,
                min_filter: wgpu::FilterMode::Nearest,
                ..Default::default()
            });
            let white_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Souvenir outline fallback white"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: SIL_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &white_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &[255u8, 255, 255, 255],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4),
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            let fallback_white_view = white_tex.create_view(&Default::default());

            let init_vcap = 256 * 4 * 24u64;
            let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Souvenir outline vertices"),
                size: init_vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let (index_buf, index_quad_cap) = Self::make_index_buf(device, queue, 256);

            Self {
                device: device.clone(),
                color_format,
                sil_pipeline,
                sil_layout,
                sil_uniform,
                atlas_sampler,
                fallback_white_view,
                edge_pipeline,
                edge_layout,
                edge_uniform,
                vertex_buf,
                vertex_cap: init_vcap,
                index_buf,
                index_quad_cap,
                target: None,
            }
        }

        fn make_index_buf(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            quads: u32,
        ) -> (wgpu::Buffer, u32) {
            let cap = quads.max(256).next_power_of_two();
            let mut bytes = Vec::with_capacity(cap as usize * 6 * 4);
            for q in 0..cap {
                let b = q * 4;
                for idx in [b, b + 1, b + 2, b, b + 2, b + 3] {
                    bytes.extend_from_slice(&idx.to_ne_bytes());
                }
            }
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Souvenir outline indices"),
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&buf, 0, &bytes);
            (buf, cap)
        }

        fn ensure_target(&mut self, size: [u32; 2]) {
            if self.target.as_ref().is_some_and(|t| t.size == size) {
                return;
            }
            let tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Souvenir outline silhouette target"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: SIL_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            let edge_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Souvenir outline edge group"),
                layout: &self.edge_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: self.edge_uniform.as_entire_binding(),
                    },
                ],
            });
            self.target = Some(Target {
                size,
                _tex: tex,
                view,
                edge_group,
            });
        }
    }

    static GPU: std::sync::Mutex<Option<GpuState>> = std::sync::Mutex::new(None);
    let Ok(mut guard) = GPU.lock() else {
        return;
    };
    let rebuild = match guard.as_ref() {
        Some(s) => s.device != *world.device || s.color_format != world.color_format,
        None => true,
    };
    if rebuild {
        *guard = Some(GpuState::new(world.device, world.queue, world.color_format));
    }
    let Some(gpu) = guard.as_mut() else {
        return;
    };

    // Grow vertex & index buffers if needed.
    let needed_vbytes = vertex_bytes.len() as u64;
    if needed_vbytes > gpu.vertex_cap {
        let new_cap = needed_vbytes.next_power_of_two();
        gpu.vertex_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Souvenir outline vertices"),
            size: new_cap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.vertex_cap = new_cap;
    }
    if quad_count > gpu.index_quad_cap {
        let (buf, cap) = GpuState::make_index_buf(&gpu.device, world.queue, quad_count);
        gpu.index_buf = buf;
        gpu.index_quad_cap = cap;
    }

    // Upload uniforms and silhouette vertices (world.color_view is already TAA-resolved).
    let mut vp_bytes = [0u8; 64];
    for (i, f) in world.view_proj.to_cols_array().iter().enumerate() {
        vp_bytes[i * 4..i * 4 + 4].copy_from_slice(&f.to_ne_bytes());
    }
    world.queue.write_buffer(&gpu.sil_uniform, 0, &vp_bytes);

    let mut edge_bytes = [0u8; 16];
    edge_bytes[0..4].copy_from_slice(&radius_px.to_ne_bytes());
    let is_srgb = u32::from(world.color_format.is_srgb());
    edge_bytes[4..8].copy_from_slice(&is_srgb.to_ne_bytes());
    world.queue.write_buffer(&gpu.edge_uniform, 0, &edge_bytes);
    world.queue.write_buffer(&gpu.vertex_buf, 0, &vertex_bytes);

    gpu.ensure_target(world.size);
    let Some(target) = gpu.target.as_ref() else {
        return;
    };

    let atlas_view = world
        .atlas
        .map(|tex| tex.create_view(&Default::default()));
    let sampled_view = atlas_view.as_ref().unwrap_or(&gpu.fallback_white_view);
    let sil_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Souvenir outline silhouette group"),
        layout: &gpu.sil_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: gpu.sil_uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(sampled_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&gpu.atlas_sampler),
            },
        ],
    });

    // Pass 1: Render exact entity silhouettes in pure configured RGB.
    {
        let attachments = [Some(wgpu::RenderPassColorAttachment {
            view: &target.view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })];
        let mut pass = world.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Souvenir outline silhouette"),
            color_attachments: &attachments,
            ..Default::default()
        });
        pass.set_pipeline(&gpu.sil_pipeline);
        pass.set_bind_group(0, &sil_group, &[]);
        pass.set_vertex_buffer(0, gpu.vertex_buf.slice(..needed_vbytes));
        pass.set_index_buffer(gpu.index_buf.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..quad_count * 6, 0, 0..1);
    }

    // Pass 2: Composite crisp thin outline directly onto the frame (zero blur, zero darkening).
    {
        let attachments = [Some(wgpu::RenderPassColorAttachment {
            view: world.color_view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })];
        let mut pass = world.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Souvenir outline edge"),
            color_attachments: &attachments,
            ..Default::default()
        });
        pass.set_pipeline(&gpu.edge_pipeline);
        pass.set_bind_group(0, &target.edge_group, &[]);
        pass.draw(0..3, 0..1);
    }
}
