//! The materials the game's UI is drawn with.

use super::*;

pub(super) const ATTRIBUTE_UV: MeshVertexAttribute = MeshVertexAttribute::new("RuiUv", 0x5255_4901, VertexFormat::Float32x4);
pub(super) const ATTRIBUTE_TEXT: MeshVertexAttribute = MeshVertexAttribute::new("RuiText", 0x5255_4902, VertexFormat::Float32x2);
pub(super) const ATTRIBUTE_DATA: MeshVertexAttribute = MeshVertexAttribute::new("RuiData", 0x5255_4903, VertexFormat::Sint32x4);
pub(super) const ATTRIBUTE_BOUNDS: MeshVertexAttribute = MeshVertexAttribute::new("RuiBounds", 0x5255_4904, VertexFormat::Float32x4);
pub(super) const ATTRIBUTE_MASK_BOUNDS: MeshVertexAttribute = MeshVertexAttribute::new("RuiMaskBounds", 0x5255_4905, VertexFormat::Float32x4);
pub(super) const ATTRIBUTE_PIXEL: MeshVertexAttribute = MeshVertexAttribute::new("RuiPixel", 0x5255_4906, VertexFormat::Float32x2);

/// The game's UI material: an atlas (or a font's), a mask atlas, this frame's styles
/// (`UiShaderStyle_s`, `rui.wgsl`) and a font's glyph bounds (`g_fontBounds`).
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct RuiMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub(super) image: Handle<Image>,
    #[texture(2)]
    #[sampler(3)]
    pub(super) mask: Handle<Image>,
    #[storage(4, read_only)]
    pub(super) styles: Handle<ShaderBuffer>,
    #[storage(5, read_only)]
    pub(super) glyphs: Handle<ShaderBuffer>,
    /// The run's place in draw order. Each run's mesh has its centre at the origin, so in the
    /// transparent pass this alone orders them.
    pub(super) order: f32,
}

impl Material for RuiMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn depth_bias(&self) -> f32 {
        self.order
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = [
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            ATTRIBUTE_UV.at_shader_location(1),
            ATTRIBUTE_TEXT.at_shader_location(2),
            ATTRIBUTE_DATA.at_shader_location(3),
            ATTRIBUTE_BOUNDS.at_shader_location(4),
            ATTRIBUTE_MASK_BOUNDS.at_shader_location(5),
            ATTRIBUTE_PIXEL.at_shader_location(6),
        ];
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always);
        }
        Ok(())
    }
}

/// A VGUI image (`vgui.wgsl`): its texture, the draw colour and the clip rectangle, ordered
/// among the RUI's runs as they are.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct VguiMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub(super) image: Handle<Image>,
    #[uniform(2)]
    pub(super) color: Vec4,
    #[uniform(3)]
    pub(super) clip: Vec4,
    pub(super) order: f32,
}

impl Material for VguiMaterial {
    fn vertex_shader() -> ShaderRef {
        VGUI_SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        VGUI_SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        self.order
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = [Mesh::ATTRIBUTE_POSITION.at_shader_location(0), Mesh::ATTRIBUTE_UV_0.at_shader_location(1), ATTRIBUTE_PIXEL.at_shader_location(2)];
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always);
        }
        Ok(())
    }
}
