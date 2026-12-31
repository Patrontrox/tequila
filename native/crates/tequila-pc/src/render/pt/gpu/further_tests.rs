//! Light that comes round a corner, on a card: a wall under a white sky, beside it one other wall or two that face each other. Nothing else gives light,
//! so what arrives by each ray more is known: with one wall to the card's last bit, and with two never as much as the sky itself.
use super::mirror_tests::{raw, walls};
use super::*;
use crate::render::pt::{config::Params, scene::PtSceneMetaCbv, scene::PtSlotMeta};
use crate::render::testgpu::Gpu;

const SIZE: [u32; 2] = [32, 32];
const PIXELS: usize = 32 * 32;

#[test]
fn each_ray_more_brings_the_light_behind_one_more_corner() {
    let Some(gpu) = Gpu::get() else { return };
    let device = &gpu.device;
    if supported(device).is_err() {
        return;
    }
    let make = |format, size: [u32; 2], pixel: &[u8]| {
        let tex = passes::texture(device, size, format).unwrap();
        let upload = Mapped::new(device, 32 * 256).unwrap();
        for at in 0..(size[0] * size[1]) as usize {
            let to = upload.cpu as usize + at / size[0] as usize * 256 + at % size[0] as usize * pixel.len();
            unsafe { std::ptr::copy_nonoverlapping(pixel.as_ptr(), to as *mut u8, pixel.len()) };
        }
        gpu.copy_rows(&tex, &upload.resource, format, size, 256, true);
        tex
    };
    let ty = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
    let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: ty, NumDescriptors: 32, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 };
    let heap: ID3D12DescriptorHeap = unsafe { device.CreateDescriptorHeap(&desc) }.unwrap();
    let step = unsafe { device.GetDescriptorHandleIncrementSize(ty) };
    let cpu = |n: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: unsafe { heap.GetCPUDescriptorHandleForHeapStart() }.ptr + (n * step) as usize };
    let card = |n: u32| Handle { ptr: unsafe { heap.GetGPUDescriptorHandleForHeapStart() }.ptr + u64::from(n * step) };
    const VERTICES: u32 = 10;
    const MATERIAL: u32 = 11;
    const PICTURE: u32 = 12;
    let words = |all: &[(usize, u32)]| {
        let m = Mapped::new(device, 256).unwrap();
        let to = unsafe { std::slice::from_raw_parts_mut(m.cpu as *mut u32, 64) };
        to.fill(0);
        all.iter().for_each(|&(at, word)| to[at] = word);
        m
    };
    // (As in the test of what glows. The walls face along x.)
    let record = words(&[(0, 1 << 22), (4, VERTICES), (9, 240), (12, 1), (16, 4)]);
    let vertices = words(&[(3, 2 | 8 << 3 | 16 << 7), (60, 512 << 10 | 512 << 20)]);
    let material = words(&[(1, PICTURE)]);
    let paint = make(DXGI_FORMAT_R8G8B8A8_UNORM, [1, 1], &[128, 128, 128, 255]);
    let mut meta = [PtSlotMeta::invalid(); 32];
    meta[VERTICES as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[MATERIAL as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[PICTURE as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_TEX2D, true, 0, 0, 0);
    let slots = Mapped::new(device, 512).unwrap();
    unsafe { (slots.cpu as *mut [PtSlotMeta; 32]).write_unaligned(meta) };
    let scales = words(&[(0, 1f32.to_bits()), (1, 1f32.to_bits())]);
    raw(device, &vertices, 256, cpu(VERTICES));
    raw(device, &material, 256, cpu(MATERIAL));
    write_srv(device, &paint, DXGI_FORMAT_R8G8B8A8_UNORM, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(PICTURE));

    // Four metres ahead of the eye (z = 4) a wall that faces it fills the picture; the others stand five metres to its sides.
    let side = |x: f32| [[x, -400., -400.], [x, -400., 800.], [x, 800., 0.]];
    let one = walls(&gpu, &[side(5.)]);
    // (Two that are not so great, or no sky is left between them.)
    let low = |x: f32| [[x, -12., -12.], [x, -12., 24.], [x, 20., 0.]];
    let two = walls(&gpu, &[low(5.), low(-5.)]);
    let pool = uav(device, 4096).unwrap();
    let depth = make(DXGI_FORMAT_R32_FLOAT, SIZE, &(0.25f32 - 0.01).to_le_bytes());
    let facing = make(DXGI_FORMAT_R8G8B8A8_UNORM, SIZE, &[128, 255, 255, 255]);
    let format = Lane::Indirect.format();
    let stock = make(format, SIZE, &[0u8, 52, 0, 52, 0, 52, 0, 60]);
    let usual = Arc::new(make_pass(device, REAL_BOUNCE_SHADER.1).unwrap());
    let further = Arc::new(make_pass(device, or_further(LIVE_SHADERS[8], true).1).unwrap());

    let light = |tlas: &ID3D12Resource, program: &Arc<Pass>, rays: u32| {
        let scene = Scene { roots: [unsafe { tlas.GetGPUVirtualAddress() }; 2], positions: [unsafe { pool.GetGPUVirtualAddress() }; 3], flags: 0 };
        let params = Params::default();
        let lens = camera::Lens { rays: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], depth: [1., 1., 0.01], inv_size: [1. / 32.; 2], jitter: [0.; 2], depth_inverted: true };
        let frame = Frame {
            lane: Lane::Indirect,
            lens,
            size: SIZE,
            to_sun: [0., 0., 1.],
            sun_color: [0.; 3],
            bound: 0,
            index: 7,
            seconds: 0.,
            params: &params,
            shifts: Default::default(),
            near_radius: 250.,
            eye: Some([0.; 3]),
            standalone: None,
        };
        let out = passes::texture(device, SIZE, format).unwrap();
        let reads = [(&depth, DXGI_FORMAT_R32_FLOAT), (&facing, DXGI_FORMAT_R8G8B8A8_UNORM), (&stock, format)];
        let mut slot = Slot::new(device, Lane::Indirect, SIZE).unwrap();
        slot.opt = true;
        slot.counts = evidence::Counts::made(device);
        let target = slot.target(device, &reads, &out).unwrap();
        write_views(device, reads, (&target, format), cpu);
        slot.programs = vec![program.clone()];
        let cb = PtSceneMetaCbv {
            hit_record_count: 1,
            slot_meta_count: 32,
            material_buf_slot: MATERIAL,
            near_radius: 250.,
            far_overlap_scale: 0.92195445,
            sky_rgb: [1.; 3],
            scene_flags: scene::PT_SCENE_FLAG_EXPOSURE_BOUND | scene::PT_SCENE_FLAG_FULL_ESTIMATOR | scene::PT_SCENE_FLAG_SKY_FALLBACK | rays << scene::PT_SCENE_FURTHER_SHIFT,
            supported_bins: scene::supported_bins_standard(),
            ..Default::default()
        };
        unsafe { (slot.upload.cpu as *mut u8).add(256).cast::<PtSceneMetaCbv>().write_unaligned(cb) };
        let prepared = Prepared {
            words: frame.words(),
            sun: [slot.upload.va; 8],
            bindless: [record.va, slots.va, slot.upload.va, scales.va],
            bounce: [Handle::default(); 10],
            reuse: None,
            shader: 8,
        };
        gpu.run(|list| {
            unsafe { list.SetDescriptorHeaps(&[Some(heap.clone())]) };
            let read = [&depth, &facing, &stock, &paint];
            read.iter().for_each(|t| turn(list, t, Is::Home, Is::Read));
            turn(list, &target, Is::Home, Is::Written);
            prepared.encode(list, &slot, scene, [0, 1, 2, 3].map(card));
            read.iter().for_each(|t| turn(list, t, Is::Read, Is::Home));
            turn(list, &target, Is::Written, Is::Home);
            slot.finish(list, &target, &out);
        });
        let read = crate::render::testgpu::committed(device, D3D12_HEAP_TYPE_READBACK, 8192, D3D12_RESOURCE_FLAG_NONE);
        gpu.copy_rows(&out, &read, format, SIZE, 256, false);
        let mut p = std::ptr::null_mut();
        let red: Vec<f32> = unsafe {
            read.Map(0, None, Some(&mut p)).unwrap();
            let red = std::slice::from_raw_parts(p.cast::<u16>(), 4096).chunks_exact(4);
            let red = red.map(|v| if v[0] == 0 { 0. } else { f32::from_bits((u32::from(v[0]) << 13) + (112 << 23)) }).collect();
            read.Unmap(0, Some(&D3D12_RANGE::default()));
            red
        };
        let counts = slot.counts.as_ref().unwrap().take().expect("a pass that ended has its counts");
        let mean = red.iter().sum::<f32>() / PIXELS as f32;
        println!("further, {rays} rays more: mean {mean}, {} of {} met a wall, {} the sky", counts[0], counts[6], counts[1]);
        assert!(red.iter().all(|v| (0.0..=1.001).contains(v)), "no light out of nothing");
        (mean, red, [counts[0], counts[1], counts[6]])
    };

    let base = light(&one[0], &usual, 0);
    let none = light(&one[0], &further, 0);
    assert!(base.1 == none.1 && base.2 == none.2, "without a ray more both programs say the same");
    let [hits, misses, total] = base.2.map(|n| n as f32);
    assert!(hits > 100. && misses > 100. && total == 2. * PIXELS as f32);
    assert!((base.0 - misses / total).abs() < 0.002, "the sky alone");
    // From the one wall nothing is in the way of the sky: it is as bright as it is painted, however many rays may follow.
    let first = light(&one[0], &further, 1);
    let painted = (first.0 - base.0) * total / hits;
    assert!((0.40..0.52).contains(&painted), "{painted}");
    let second = light(&one[0], &further, 2);
    assert!((second.0 - first.0).abs() < 0.002, "{} {}", second.0, first.0);
    // Between two, part of the light comes by both.
    let deep = [light(&two[0], &usual, 0).0, light(&two[0], &further, 1).0, light(&two[0], &further, 2).0];
    println!("further, between two walls: {deep:?}");
    // What the same scene gives worked out apart from any of this, with 400,000 rays on the processor and walls of 0.502: each time round is dimmer than the last.
    for (ours, apart) in deep.iter().zip([0.429, 0.562, 0.601]) {
        assert!((ours - apart).abs() < 0.03, "{deep:?}");
    }
    assert!(deep[1] > deep[0] + 0.1 && deep[2] > deep[1] + 0.02, "{deep:?}");
    assert_eq!(gpu.complaints(), Vec::<String>::new());
}
