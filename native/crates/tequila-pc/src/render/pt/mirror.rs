//! Path tracing in reflections (the setting `traced_mirrors`): what the rays of Max Ray Tracing met is met by rays of ours instead, which read the real
//! surface, the sun and every lamp of the frame (`shaders/pt/pt_mirror.hlsl`). Behind the engine's rays and ahead of Ray Reconstruction ([`crate::render::raw`]).
//!
//! The camera, the sun and the scene are those the light of the same picture was traced with. If it was not yet, or not in this frame, the engine's
//! samples stay. Nobody has seen it in the game.
use super::{Lane, PinnedHitScene, SceneHandle, camera, config, evidence, frontdoor, gpu, scene, sun};
use crate::render::{frames, passes::Seen, recorder::Renderer, textures::Tex};
use std::sync::{Arc, Mutex};
use windows::Win32::Graphics::{Direct3D12::*, Dxgi::Common::*};

/// What the light of a picture was traced with.
#[derive(Clone, Copy)]
pub(super) struct Lit {
    pub(super) lens: camera::Lens,
    pub(super) eye: [f32; 3],
    pub(super) sun: [[f32; 3]; 2],
    pub(super) index: u32,
    pub(super) hit: Option<PinnedHitScene>,
    pub(super) exposure: Option<scene::LiveExposure>,
    pub(super) scene: SceneHandle,
    pub(super) viewport: u32,
    pub(super) depth: u32,
    pub(super) size: [u32; 2],
    pub(super) frame: u64,
}

static LIT: Mutex<[Option<Lit>; 2]> = Mutex::new([None; 2]);

pub(super) fn lit(what: Lit) {
    if let Some(at) = LIT.lock().unwrap_or_else(|e| e.into_inner()).get_mut(what.viewport as usize) {
        *at = Some(what);
    }
}

/// The one of this picture, in this frame and no other: through another camera a mirror would show another place.
fn of(all: &[Option<Lit>; 2], depth: u32, size: [u32; 2], now: u64, epoch: u64) -> Option<Lit> {
    all.iter().flatten().find(|l| l.depth == depth && l.size == size && l.frame == now && l.scene.epoch == epoch).copied()
}

/// All that is known ahead of the list.
pub(crate) struct Ready {
    lit: Lit,
    live: sun::Inputs,
    depth: Arc<Tex>,
    view: DXGI_FORMAT,
    /// Textures of the engine's that the pass reads, the depth of the picture first.
    pub(crate) reads: Vec<Arc<Tex>>,
}

/// What the rays of this picture need, or nothing: then the engine's samples stay. `others` are at hand already.
pub(crate) fn ready(r: &Renderer, depth: Arc<Tex>, size: [u32; 2], others: &[Arc<Tex>]) -> Option<Ready> {
    let found = of(&LIT.lock().unwrap_or_else(|e| e.into_inner()), depth.id, size, frames::now(), super::current_epoch());
    let view = gpu::depth_view(DXGI_FORMAT(depth.format as i32));
    let (Some(lit), Some(view)) = (found, view) else {
        evidence::no_mirror();
        return None;
    };
    let mut reads = vec![depth.clone()];
    reads.extend(others.iter().cloned());
    let live = sun::for_depth(r, depth.id, &mut reads);
    reads.drain(1..=others.len());
    Some(Ready { lit, live, depth, view, reads })
}

/// Water in front of what the picture shows has a surface of its own.
#[derive(Clone, Copy)]
pub(crate) struct Water<'a> {
    pub(crate) depth: Seen<'a>,
    /// Which of the last four prepasses wrote what counts of it.
    pub(crate) turn: u32,
}

/// Whose surfaces they are, where that is not what the picture shows.
#[derive(Clone, Copy)]
pub(crate) enum Layer<'a> {
    Water(Water<'a>),
    /// The panes of glass ([`PANES`]).
    Glass(&'a ID3D12Resource),
}

/// The layer of glass that the engine's rays begin at: two words, the way the pane faces with how rough it is, and its depth.
pub(crate) const PANES: DXGI_FORMAT = DXGI_FORMAT_R32G32_UINT;

/// The surfaces and rays of a picture, all at home.
pub(crate) struct Mirror<'a> {
    pub(crate) surfaces: Seen<'a>,
    pub(crate) samples: Seen<'a>,
    pub(crate) rays: &'a ID3D12Resource,
    /// A word of a ray stands for two pixels each way.
    pub(crate) half: bool,
    /// How far rays went, for Ray Reconstruction, if that is kept for each pixel.
    pub(crate) distance: Option<&'a ID3D12Resource>,
    /// The card's address of the scales of light: shaded from sample, shown from shaded, shaded from what the title stores.
    pub(crate) scales: u64,
    /// What the picture shows stays the engine's.
    pub(crate) keeps_seen: bool,
    /// These are rays off water or glass. (For glass `surfaces` says nothing.)
    pub(crate) layer: Option<Layer<'a>>,
}

impl Mirror<'_> {
    /// The word [`MIRROR_FLAGS`](../../../shaders/pt/pt_mirror.hlsl).
    pub(super) fn flags(&self) -> u32 {
        u32::from(self.keeps_seen) | u32::from(self.half) << 1 | match self.layer {
            None => 0,
            Some(Layer::Water(w)) => 4 | (w.turn & 3) << 8,
            Some(Layer::Glass(_)) => 8,
        }
    }
}

impl Ready {
    /// The scales of light the picture was lit with. (The passes behind water name none.)
    pub(crate) fn scales(&self, r: &Renderer) -> Option<u64> {
        gpu::exposure_va(r, self.lit.exposure?)
    }

    pub(super) fn shown(&self) -> Seen<'_> {
        (&self.depth.resource, self.view)
    }
}

/// Writes the samples into `out`, the engine's or ours. `false`: nothing was recorded.
pub(crate) fn record(r: &Renderer, list: &ID3D12GraphicsCommandList7, ready: &Ready, mirror: &Mirror, out: &ID3D12Resource) -> bool {
    use crate::render::passes::Is;
    let l = &ready.lit;
    let params = config::current(frames::now(), config::Owner::PathTracing(frontdoor::runtime_mode()));
    let frame = camera::Frame {
        lane: Lane::Mirror,
        lens: l.lens,
        size: l.size,
        to_sun: l.sun[0],
        sun_color: l.sun[1],
        bound: camera::FAR_BOUND,
        index: l.index,
        seconds: super::seconds(),
        params: &params,
        shifts: Default::default(),
        near_radius: l.scene.near_radius,
        eye: Some(l.eye),
        standalone: None,
    };
    let shown = ready.shown();
    let reads = [match mirror.layer { Some(Layer::Water(w)) => w.depth, _ => shown }, mirror.surfaces, mirror.samples];
    let extra = |from, to| {
        // (The depth is turned with the other two the pass reads, unless that is the water's.)
        let all: Vec<_> = ready.reads[usize::from(!matches!(mirror.layer, Some(Layer::Water(_))))..].iter().map(|t| (&t.resource, from, to)).collect();
        gpu::turn_all(list, super::gpu_opt_enabled(), &all);
    };
    extra(Is::Home, Is::Read);
    let done = gpu::record(r, list, frame, reads, out, l.scene, l.viewport, l.hit, l.exposure, ready.live, Some((mirror, shown)));
    extra(Is::Read, Is::Home);
    if done.is_err() {
        evidence::no_mirror();
    }
    done.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_light_of_this_very_picture_counts() {
        let scene = SceneHandle { roots: [1, 2], near_radius: 250., epoch: 3, builds: [0; 2] };
        let lens = camera::Lens { rays: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], depth: [1.; 3], inv_size: [1.; 2], jitter: [0.; 2], depth_inverted: true };
        let l = Lit { lens, eye: [0.; 3], sun: [[0.; 3]; 2], index: 9, hit: None, exposure: None, scene, viewport: 1, depth: 7, size: [64, 32], frame: 100 };
        let all = [None, Some(l)];
        assert_eq!(of(&all, 7, [64, 32], 100, 3).map(|l| l.index), Some(9));
        assert!(of(&all, 8, [64, 32], 100, 3).is_none(), "another picture");
        assert!(of(&all, 7, [32, 32], 100, 3).is_none(), "another size");
        assert!(of(&all, 7, [64, 32], 101, 3).is_none(), "the frame after");
        assert!(of(&all, 7, [64, 32], 100, 4).is_none(), "another world");
    }

    /// The program takes these words by other names than the scene's own.
    #[test]
    fn the_program_and_the_scene_agree_on_the_words() {
        let text = include_str!("../../../shaders/pt/pt_mirror.hlsl");
        for line in ["#define RAYS_SLOT     pt_probe_mode", "#define DISTANCE_SLOT pt_scene_pad0", "#define MIRROR_FLAGS  pt_scene_pad1", "#define SHOWN_SLOT    pt_scene_pad2", "KEEPS_SEEN = 1u;", "HALF_RAYS  = 2u;", "WATER      = 4u;", "WATER_TURN_SHIFT = 8u;", "#define PANES_SLOT    pt_scene_pad2", "GLASS      = 8u;"] {
            assert!(text.contains(line), "{line}");
        }
    }
}
