//! Path tracing in reflections, on a card: a flat mirror, and behind the eye a wall that is in no picture.
use super::*;
use crate::render::pt::{config::Params, lights::PcLightRecord, scene::PtSceneMetaCbv, scene::PtSlotMeta};
use crate::render::testgpu::Gpu;
use windows::core::Interface;

const SIZE: [u32; 2] = [32, 32];
const PIXELS: usize = 32 * 32;
const SAMPLE: DXGI_FORMAT = DXGI_FORMAT_R11G11B10_FLOAT;

fn build(gpu: &Gpu, inputs: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS) -> ID3D12Resource {
    let device: ID3D12Device5 = gpu.device.cast().unwrap();
    let mut sizes = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO::default();
    unsafe { device.GetRaytracingAccelerationStructurePrebuildInfo(&inputs, &mut sizes) };
    let desc = reservoir::buffer_desc(sizes.ResultDataMaxSizeInBytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
    let out = reservoir::allocate_buffer(&device, &desc, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE).unwrap();
    let scratch = uav(&device, sizes.ScratchDataSizeInBytes.max(256)).unwrap();
    gpu.run(|list| unsafe {
        let desc = D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
            DestAccelerationStructureData: out.GetGPUVirtualAddress(),
            Inputs: inputs,
            ScratchAccelerationStructureData: scratch.GetGPUVirtualAddress(),
            ..Default::default()
        };
        list.BuildRaytracingAccelerationStructure(&desc, None);
    });
    out
}

/// Great triangles, seven at most.
pub(super) fn walls(gpu: &Gpu, corners: &[[[f32; 3]; 3]]) -> [ID3D12Resource; 2] {
    let data = Mapped::new(&gpu.device, 256).unwrap();
    assert!(size_of_val(corners) <= 256);
    unsafe { std::ptr::copy_nonoverlapping(corners.as_ptr(), data.cpu as *mut [[f32; 3]; 3], corners.len()) };
    let geometry = D3D12_RAYTRACING_GEOMETRY_DESC {
        Type: D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
        Flags: D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
        Anonymous: D3D12_RAYTRACING_GEOMETRY_DESC_0 {
            Triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
                VertexFormat: DXGI_FORMAT_R32G32B32_FLOAT,
                VertexCount: 3 * corners.len() as u32,
                VertexBuffer: D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE { StartAddress: data.va, StrideInBytes: 12 },
                ..Default::default()
            },
        },
    };
    let inputs = |kind, what| D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS { Type: kind, NumDescs: 1, Anonymous: what, ..Default::default() };
    let blas = build(gpu, inputs(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL, D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { pGeometryDescs: &geometry }));
    // (The card is through with the vertices.)
    unsafe {
        (data.cpu as *mut D3D12_RAYTRACING_INSTANCE_DESC).write(D3D12_RAYTRACING_INSTANCE_DESC {
            Transform: [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.],
            _bitfield1: 0xff00_0000,
            _bitfield2: (D3D12_RAYTRACING_INSTANCE_FLAG_TRIANGLE_CULL_DISABLE.0 as u32) << 24,
            AccelerationStructure: blas.GetGPUVirtualAddress(),
        });
    }
    let tlas = build(gpu, inputs(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL, D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 { InstanceDescs: data.va }));
    [tlas, blas]
}

pub(super) fn raw(device: &ID3D12Device, buffer: &Mapped, bytes: u32, at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: DXGI_FORMAT_R32_TYPELESS,
        ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Buffer: D3D12_BUFFER_SRV { NumElements: bytes / 4, Flags: D3D12_BUFFER_SRV_FLAG_RAW, ..Default::default() } },
    };
    unsafe { device.CreateShaderResourceView(&buffer.resource, Some(&desc), at) };
}

/// Red of an R11G11B10 texel.
fn red(texel: u32) -> f32 {
    let (e, m) = (texel >> 6 & 31, texel & 63);
    if e == 0 { m as f32 / 64. * 2f32.powi(-14) } else { (1. + m as f32 / 64.) * 2f32.powi(e as i32 - 15) }
}

/// Such a texel, grey, of a power of two.
fn grey(power: i32) -> [u8; 4] {
    let e = (power + 15) as u32;
    (e << 6 | e << 17 | e << 27).to_le_bytes()
}

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    /// The engine's sample, as a power of two.
    sample: i32,
    word: u32,
    half: bool,
    sun: f32,
    lamp: f32,
    split: bool,
    /// The surface is that of water, and this says which turn its prepass had; the other is asked for.
    water: Option<u32>,
    /// The surface is a pane of glass at that depth; the picture shows something at 0.5 behind or before it.
    glass: Option<f32>,
    /// Red as it is to be, or the very sample.
    light: Option<(f32, f32)>,
}

#[test]
fn a_mirror_shows_a_wall_by_the_light_around_it() {
    let Some(gpu) = Gpu::get() else { return };
    let device = &gpu.device;
    if supported(device).is_err() {
        return;
    }
    let make = |format, size: [u32; 2], pixel: &[u8]| {
        let tex = passes::texture(device, size, format).unwrap();
        let upload = Mapped::new(device, 32 * 256).unwrap();
        for at in 0..(size[0] * size[1]) as usize {
            let w = size[0] as usize;
            let to = upload.cpu as usize + at / w * 256 + at % w * pixel.len();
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

    // What the title says of the wall: corners in order, one way it faces, a place for its picture, and that picture.
    const VERTICES: u32 = 10;
    const MATERIAL: u32 = 11;
    const PICTURE: u32 = 12;
    const RAYS: u32 = 13;
    const DISTANCE: u32 = 14;
    const SHOWN: u32 = 15;
    let words = |all: &[(usize, u32)]| {
        let m = Mapped::new(device, 256).unwrap();
        let to = unsafe { std::slice::from_raw_parts_mut(m.cpu as *mut u32, 64) };
        to.fill(0);
        all.iter().for_each(|&(at, word)| to[at] = word);
        m
    };
    let record = words(&[(0, 1 << 22), (4, VERTICES), (11, 1), (16, 4)]);
    // (Two floats a corner, from byte 16 on.)
    let vertices = words(&[(3, 2 | 8 << 3 | 16 << 7)]);
    let material = words(&[(1, PICTURE)]);
    let picture = make(DXGI_FORMAT_R8G8B8A8_UNORM, [1, 1], &[128, 128, 128, 255]);
    let mut meta = [PtSlotMeta::invalid(); 32];
    meta[VERTICES as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[MATERIAL as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_RAW_BUFFER, true, 0, 0, 256);
    meta[PICTURE as usize] = PtSlotMeta::new(scene::PT_SLOT_KIND_TEX2D, true, 0, 0, 0);
    let slots = Mapped::new(device, 512).unwrap();
    unsafe { (slots.cpu as *mut [PtSlotMeta; 32]).write_unaligned(meta) };
    // Shaded is twice the sample, and shown half of that.
    let scales = words(&[(0, 2f32.to_bits()), (1, 0.5f32.to_bits())]);
    raw(device, &vertices, 256, cpu(VERTICES));
    raw(device, &material, 256, cpu(MATERIAL));
    write_srv(device, &picture, DXGI_FORMAT_R8G8B8A8_UNORM, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(PICTURE));

    let [tlas, _blas] = walls(&gpu, &[[[-60., -40., -1.], [60., -40., -1.], [0., 80., -1.]]]); // (A metre behind the eye.)
    let pool = uav(device, 4096).unwrap();
    let scene = Scene { roots: [unsafe { tlas.GetGPUVirtualAddress() }; 2], positions: [unsafe { pool.GetGPUVirtualAddress() }; 3], flags: 0 };
    let depth = make(DXGI_FORMAT_R32_FLOAT, SIZE, &0.5f32.to_le_bytes());
    // It faces the eye (as far as the packing goes), and is as smooth as can be.
    let facing = make(DXGI_FORMAT_R8G8B8A8_UNORM, SIZE, &[255, 255, 255, 0]);
    let program = Arc::new(make_pass(device, MIRROR_SHADER.1).unwrap());

    const LIT: u32 = 5;
    let pi = std::f32::consts::PI;
    let base = Case { name: "", sample: -2, word: LIT, half: false, sun: 0., lamp: 0., split: false, water: None, glass: None, light: None };
    let cases = [
        // Half the light of the sun comes back from grey, and some more as it is not quite dull. Halved, as samples are.
        Case { name: "sun", sun: pi, light: Some((0.2, 0.36)), ..base },
        Case { name: "sun, a ray for four pixels", sun: pi, half: true, light: Some((0.2, 0.36)), ..base },
        Case { name: "lamp", lamp: 1., light: Some((0.001, 8.)), ..base },
        Case { name: "no light", light: Some((0., 1e-6)), ..base },
        Case { name: "a sign glows", sun: pi, sample: 3, ..base },
        Case { name: "no ray", sun: pi, word: u32::MAX, ..base },
        Case { name: "a ray of the picture's", sun: pi, word: 0x2000_0000, ..base },
        Case { name: "water", sun: pi, water: Some(2), light: Some((0.2, 0.36)), ..base },
        Case { name: "water of a frame before", sun: pi, water: Some(1), ..base },
        Case { name: "glass", sun: pi, glass: Some(0.5), light: Some((0.2, 0.36)), ..base },
        Case { name: "glass behind a wall", sun: pi, glass: Some(0.4), ..base },
        Case { name: "no glass", sun: pi, glass: Some(0.), ..base },
        Case { name: "left of the line", sun: pi, split: true, light: Some((0.2, 0.36)), ..base },
    ];
    for case in cases {
        let samples = make(SAMPLE, SIZE, &grey(case.sample));
        // (Water has how rough it is in six bits, here 1/63, and the turn above.)
        let wet = make(DXGI_FORMAT_R8G8B8A8_UNORM, SIZE, &[255, 255, 255, (case.water.unwrap_or(0) << 6) as u8 | 1]);
        let facing = if case.water.is_some() { &wet } else { &facing };
        // (As smooth, and it faces the eye too. With the picture's own surface a pane would do nothing: that is what faces away.)
        let panes = case.glass.map(|depth| make(crate::render::pt::mirror::PANES, SIZE, &[[0xffu8, 0xff, 0xff, 0], depth.to_le_bytes()].concat()));
        let away = make(DXGI_FORMAT_R8G8B8A8_UNORM, SIZE, &[255, 247, 127, 0]);
        let facing = if panes.is_some() { &away } else { facing };
        let rays = make(DXGI_FORMAT_R32_UINT, if case.half { [16, 16] } else { SIZE }, &case.word.to_le_bytes());
        let far = make(DXGI_FORMAT_R16G16_FLOAT, SIZE, &[0; 4]);
        write_srv(device, &rays, DXGI_FORMAT_R32_UINT, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(RAYS));
        write_uav(device, &far, DXGI_FORMAT_R16G16_FLOAT, cpu(DISTANCE));
        write_srv(device, &depth, DXGI_FORMAT_R32_FLOAT, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(SHOWN));
        if let Some(panes) = &panes {
            write_srv(device, panes, crate::render::pt::mirror::PANES, D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, cpu(SHOWN));
        }
        // Between the mirror and the wall, half a metre off the wall.
        let lamp = PcLightRecord { pos_radius: [0., 0., -0.5, 20.], rgb_intensity: [1., 1., 1., case.lamp], ..Default::default() };
        let lamps = Mapped::new(device, 256).unwrap();
        unsafe { (lamps.cpu as *mut PcLightRecord).write_unaligned(lamp) };
        let mut params = Params::default();
        if case.split {
            params.mode = crate::render::pt::config::Mode::Split;
        }
        let frame = Frame {
            lane: Lane::Mirror,
            lens: camera::Lens { rays: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], depth: [1., 1., 0.01], inv_size: [1. / 32.; 2], jitter: [0.; 2], depth_inverted: true },
            size: SIZE,
            to_sun: [0., 0., 1.],
            sun_color: [case.sun; 3],
            bound: 0,
            index: 7,
            seconds: 0.,
            params: &params,
            shifts: Default::default(),
            near_radius: 250.,
            eye: Some([0.; 3]),
            standalone: None,
        };
        let out = passes::texture(device, SIZE, SAMPLE).unwrap();
        let reads = [(&depth, DXGI_FORMAT_R32_FLOAT), (facing, DXGI_FORMAT_R8G8B8A8_UNORM), (&samples, SAMPLE)];
        let mut slot = Slot::new(device, Lane::Mirror, SIZE).unwrap();
        slot.opt = true;
        slot.counts = evidence::Counts::made(device);
        let target = slot.target(device, &reads, &out).unwrap();
        assert!(target == out, "written in place");
        write_views(device, reads, (&target, SAMPLE), cpu);
        slot.programs = vec![program.clone()];
        let flags = scene::PT_SCENE_FLAG_EXPOSURE_BOUND | if case.lamp > 0. { scene::PT_SCENE_FLAG_LIGHTS_BOUND } else { 0 };
        let cb = PtSceneMetaCbv {
            hit_record_count: 1,
            slot_meta_count: 32,
            material_buf_slot: MATERIAL,
            pc_light_count: u32::from(case.lamp > 0.),
            near_radius: 250.,
            far_overlap_scale: 0.92195445,
            probe_mode: RAYS,
            pad: [DISTANCE, 1 | u32::from(case.half) << 1 | case.water.map_or(0, |_| 4 | 2 << 8) | u32::from(case.glass.is_some()) << 3, if case.water.is_some() || case.glass.is_some() { SHOWN } else { 0 }],
            scene_flags: flags,
            supported_bins: scene::supported_bins_standard(),
            ..Default::default()
        };
        unsafe { (slot.upload.cpu as *mut u8).add(256).cast::<PtSceneMetaCbv>().write_unaligned(cb) };
        let prepared = Prepared {
            words: frame.words(),
            sun: [slot.upload.va; 8],
            bindless: [record.va, slots.va, lamps.va, scales.va],
            bounce: [Handle::default(); 10],
            reuse: None,
            shader: 10,
        };
        gpu.run(|list| {
            unsafe { list.SetDescriptorHeaps(&[Some(heap.clone())]) };
            let read: Vec<_> = [&depth, facing, &samples, &rays, &picture].into_iter().chain(&panes).collect();
            read.iter().for_each(|t| turn(list, t, Is::Home, Is::Read));
            [&target, &far].iter().for_each(|t| turn(list, t, Is::Home, Is::Written));
            prepared.encode(list, &slot, scene, [0, 1, 2, 3].map(card));
            read.iter().for_each(|t| turn(list, t, Is::Read, Is::Home));
            [&target, &far].iter().for_each(|t| turn(list, t, Is::Written, Is::Home));
            slot.finish(list, &target, &out);
        });
        let texels = |t: &ID3D12Resource, format| -> Vec<u32> {
            let read = crate::render::testgpu::committed(device, D3D12_HEAP_TYPE_READBACK, 8192, D3D12_RESOURCE_FLAG_NONE);
            gpu.copy_rows(t, &read, format, SIZE, 256, false);
            let mut p = std::ptr::null_mut();
            unsafe {
                read.Map(0, None, Some(&mut p)).unwrap();
                let all = std::slice::from_raw_parts(p.cast::<u32>(), 2048).chunks_exact(64).flat_map(|row| row[..32].to_vec()).collect();
                read.Unmap(0, Some(&D3D12_RANGE::default()));
                all
            }
        };
        let (light, went) = (texels(&out, SAMPLE), texels(&far, DXGI_FORMAT_R16G16_FLOAT));
        let counts = slot.counts.as_ref().unwrap().take().expect("a pass that ended has its counts");
        let stock = u32::from_le_bytes(grey(case.sample));
        // (The outermost pixels look past what the packing of the facing lets be even.)
        let inside = |i: usize| (4..28).contains(&(i % 32)) && (4..28).contains(&(i / 32));
        let ours: Vec<_> = (0..PIXELS).filter(|&i| inside(i) && (!case.split || i % 32 >= 18)).collect();
        let mean = ours.iter().map(|&i| red(light[i])).sum::<f32>() / ours.len() as f32;
        println!("reflections, {}: mean {mean}, counts {:?}", case.name, &counts[..10]);
        match &case.light {
            Some((least, most)) => {
                assert!((*least..*most).contains(&mean), "{}: {mean} is not in {least}..{most}", case.name);
                // From the mirror, 1.96 m away, to the wall a metre behind the eye.
                let half = |bits: u32| f32::from_bits(((bits & 0x7fff) << 13) + (112 << 23));
                assert!(ours.iter().all(|&i| (2.9..6.).contains(&half(went[i] & 0xffff))), "{}: how far", case.name);
            }
            None => {
                assert!(light.iter().all(|&t| t == stock), "{}: the sample stays, to the bit", case.name);
                assert!(went.iter().all(|&t| t == 0), "{}: and how far it went", case.name);
            }
        }
        if case.split {
            assert!((0..PIXELS).filter(|i| i % 32 < 14).all(|i| light[i] == stock), "{}: the engine's", case.name);
        }
        let traced = case.word == LIT && case.water != Some(1) && case.glass.is_none_or(|d| d >= 0.5);
        assert_eq!(counts[6] != 0, traced, "{}: rays", case.name);
        assert_eq!(counts[0] + counts[1] + counts[2], counts[6], "{}: each ray met something, the sky or what cannot be read", case.name);
        assert!(counts[8] + counts[3] + counts[9] <= counts[0], "{}", case.name);
        assert_eq!(counts[9] != 0, case.name == "a sign glows", "{}", case.name);
    }
    assert_eq!(gpu.complaints(), Vec::<String>::new());
}
