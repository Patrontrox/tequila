//! What glows in the picture lights a wall beside it, on a card: a sign at a right angle to that wall, both seen by the eye.
use super::mirror_tests::{raw, walls};
use super::*;
use crate::render::pt::{config::Params, reuse::Seen, scene::PtSceneMetaCbv, scene::PtSlotMeta};
use crate::render::testgpu::Gpu;

const SIZE: [u32; 2] = [32, 32];
const PIXELS: usize = 32 * 32;
const WALL: f32 = 4.0;

/// How far what a column shows is: the sign stands at x = 1 and reaches from the eye to the wall.
fn far(column: usize) -> f32 {
    let across = (column as f32 + 0.5) / 16.0 - 1.0;
    if across > 1.0 / WALL { 1.0 / across } else { WALL }
}

fn half(v: f32) -> u16 {
    if v == 0.0 { 0 } else { ((v.to_bits() >> 13) - (112 << 10)) as u16 }
}

struct Case {
    name: &'static str,
    /// How bright the sign is in the picture of the frame before.
    sign: f32,
    bound: bool,
    /// By how much the camera went across since.
    step: f32,
}

#[test]
fn a_sign_in_the_picture_lights_the_wall_beside_it() {
    let Some(gpu) = Gpu::get() else { return };
    let device = &gpu.device;
    if supported(device).is_err() {
        return;
    }
    let make = |format, size: [u32; 2], pixel: &dyn Fn(usize) -> Vec<u8>| {
        let tex = passes::texture(device, size, format).unwrap();
        let upload = Mapped::new(device, 32 * 256).unwrap();
        for at in 0..(size[0] * size[1]) as usize {
            let (x, y) = (at % size[0] as usize, at / size[0] as usize);
            let pixel = pixel(x);
            let to = upload.cpu as usize + y * 256 + x * pixel.len();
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
    const BEFORE: u32 = 13;
    let words = |all: &[(usize, u32)]| {
        let m = Mapped::new(device, 256).unwrap();
        let to = unsafe { std::slice::from_raw_parts_mut(m.cpu as *mut u32, 64) };
        to.fill(0);
        all.iter().for_each(|&(at, word)| to[at] = word);
        m
    };
    // (As in the test of the mirror.)
    // It faces the eye's side, as its corners say: they have their normal at byte 240, in ten bits each way.
    let record = words(&[(0, 1 << 22), (4, VERTICES), (9, 240), (12, 1), (16, 4)]);
    let vertices = words(&[(3, 2 | 8 << 3 | 16 << 7), (60, 512 << 10 | 512 << 20)]);
    let material = words(&[(1, PICTURE)]);
    let paint = make(DXGI_FORMAT_R8G8B8A8_UNORM, [1, 1], &|_| vec![128, 128, 128, 255]);
    let mut meta = [PtSlotMeta::invalid(); 32];
    meta[VERTICES as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[MATERIAL as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[PICTURE as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_TEX2D, true, 0, 0, 0);
    let slots = Mapped::new(device, 512).unwrap();
    unsafe { (slots.cpu as *mut [PtSlotMeta; 32]).write_unaligned(meta) };
    // Light is twice what the picture says, and is written at half.
    let scales = words(&[(0, 2f32.to_bits()), (1, 0.5f32.to_bits())]);
    raw(device, &vertices, 256, cpu(VERTICES));
    raw(device, &material, 256, cpu(MATERIAL));
    write_srv(device, &paint, DXGI_FORMAT_R8G8B8A8_UNORM, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(PICTURE));

    let [tlas, _blas] = walls(&gpu, &[[[1., -200., -200.], [1., -200., 400.], [1., 400., 0.]]]);
    let pool = uav(device, 4096).unwrap();
    let scene = Scene { roots: [unsafe { tlas.GetGPUVirtualAddress() }; 2], positions: [unsafe { pool.GetGPUVirtualAddress() }; 3], flags: 0 };
    let depth = make(DXGI_FORMAT_R32_FLOAT, SIZE, &|x| (1.0 / far(x) - 0.01).to_le_bytes().to_vec());
    let facing = make(DXGI_FORMAT_R8G8B8A8_UNORM, SIZE, &|_| vec![128, 255, 255, 255]);
    let format = Lane::Indirect.format();
    let stock = make(format, SIZE, &|_| [0u8, 52, 0, 52, 0, 52, 0, 60].to_vec());
    let program = Arc::new(make_pass(device, REAL_BOUNCE_SHADER.1).unwrap());

    let cases = [
        Case { name: "a sign", sign: 4.0, bound: true, step: 0.0 },
        Case { name: "twice as bright", sign: 8.0, bound: true, step: 0.0 },
        Case { name: "far too bright", sign: 512.0, bound: true, step: 0.0 },
        Case { name: "as bright as paint", sign: 0.5, bound: true, step: 0.0 },
        Case { name: "no picture", sign: 4.0, bound: false, step: 0.0 },
        Case { name: "it was beside the picture before", sign: 4.0, bound: true, step: 40.0 },
    ];
    let mut lit = Vec::new();
    for case in &cases {
        let before = make(DXGI_FORMAT_R16G16B16A16_FLOAT, SIZE, &|x| {
            let v = if far(x) < WALL { case.sign } else { 0.0 };
            [v, v, v, 1.0].iter().flat_map(|&v| half(v).to_le_bytes()).collect()
        });
        write_srv(device, &before, DXGI_FORMAT_R16G16B16A16_FLOAT, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(BEFORE));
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
            pad: [0, 0, if case.bound { BEFORE } else { 0 }],
            scene_flags: scene::PT_SCENE_FLAG_EXPOSURE_BOUND | scene::PT_SCENE_FLAG_FULL_ESTIMATOR,
            supported_bins: scene::supported_bins_standard(),
            ..Default::default()
        };
        let seen = Seen { rays: lens.rays.map(|[x, y, z]| [x, y, z, 0.]), step: [case.step, 0., 0., 0.] };
        unsafe {
            let at = (slot.upload.cpu as *mut u8).add(256);
            at.cast::<PtSceneMetaCbv>().write_unaligned(cb);
            at.add(368).cast::<Seen>().write_unaligned(seen);
        }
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
            let read = [&depth, &facing, &stock, &paint, &before];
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
        // The wall alone, where nothing else lights it.
        let on_wall: Vec<_> = (0..PIXELS).filter(|i| far(i % 32) == WALL).map(|i| red[i]).collect();
        let mean = on_wall.iter().sum::<f32>() / on_wall.len() as f32;
        println!("glow, {}: mean {mean}, most {}, {} rays of {} met it, {} anything", case.name, on_wall.iter().fold(0f32, |a, &b| a.max(b)), counts[38], counts[6], counts[0]);
        assert!(counts[38] <= counts[0] && counts[0] <= counts[6], "{}", case.name);
        lit.push((mean, counts[38]));
    }
    let [sign, twice, most, paint, none, gone] = lit[..] else { unreachable!() };
    // A fair part of the wall's rays goes that way, and each brings the sign as the picture has it.
    assert!((0.1..3.0).contains(&sign.0) && sign.1 > 50, "{sign:?}");
    assert!((twice.0 / sign.0 - 2.0).abs() < 0.05 && twice.1 == sign.1, "{twice:?}");
    assert!((most.0 / twice.0 - 1.0).abs() < 0.05, "eight times white at most: {most:?}");
    assert_eq!([paint, none, gone], [(0.0, 0); 3], "nothing glows");
    assert_eq!(gpu.complaints(), Vec::<String>::new());
}
