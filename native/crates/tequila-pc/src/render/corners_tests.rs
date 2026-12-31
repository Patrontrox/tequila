//! The arguments of draws on the card. (A draw with a vertex program against one with a mesh program: `recorder_tests.rs`.)
use super::super::testgpu::{Gpu, committed};
use super::*;

/// The arguments as they were drawn with, and where they stood: noughts, two buffers, the ring's end.
#[test]
fn arguments_are_made_for_many_draws_at_once() {
    let Some(gpu) = Gpu::get() else { return };
    let corners = Corners::new(&gpu.device).expect("corners");
    let upload = |bytes| committed(&gpu.device, D3D12_HEAP_TYPE_UPLOAD, bytes, D3D12_RESOURCE_FLAG_NONE);
    let map = |b: &ID3D12Resource| {
        let mut p = std::ptr::null_mut();
        // SAFETY: a buffer the processor writes.
        unsafe { b.Map(0, None, Some(&mut p)) }.expect("mapped");
        p.cast::<u32>()
    };
    // The engine's arguments: two buffers, and draws with nothing to draw.
    let (first, second, pairs) = (upload(4096), upload(4096), upload(4096));
    let groups: [[u32; 3]; 4] = [[5, 1, 1], [0, 1, 1], [3, 0, 1], [3, 1, 0]];
    // SAFETY: mapped buffers this long.
    unsafe {
        map(&first).cast::<[[u32; 3]; 4]>().write(groups);
        map(&second).add(25).cast::<[u32; 3]>().write([2, 1, 1]);
    }
    // 100 draws of the second buffer's, to have more than one group of threads; and the counter just in front of the ring's end.
    let va = |b: &ID3D12Resource| unsafe { b.GetGPUVirtualAddress() };
    let mut places: Vec<(u64, u32, u32)> = (0..4).map(|n| (va(&first), 12 * n, n)).collect();
    places.extend((4..104).map(|n| (va(&second), 100, n)));
    let begins = 3 * ROOM - 400;
    gpu.write_buffer(&corners.pool, COUNTER, &begins.to_le_bytes());
    let pairs_at = (va(&pairs), map(&pairs));
    let dispatch = |bytes| {
        assert_eq!(bytes, 8 * 104);
        pairs_at
    };
    // SAFETY: an open list; live buffers.
    gpu.run(|list| unsafe { corners.record_arguments(list, &mut places.clone(), dispatch) });
    let read: Vec<[u32; 8]> = gpu
        .read_buffer(&corners.pool, 0, 32 * 104)
        .chunks(32)
        .map(|s| std::array::from_fn(|i| u32::from_le_bytes(s[4 * i..4 * i + 4].try_into().unwrap())))
        .collect();
    let mut taken = Vec::new();
    for (n, slot) in read.iter().enumerate() {
        let want = match n {
            0 => 5,
            1..4 => 0,
            _ => 2,
        };
        let [count, instances, start, base, of_instance, x, y, z] = *slot;
        assert_eq!([count, instances, base, of_instance, x, y, z], [384 * want, 1, 0, 0, want, 1, 1], "slot {n}: {slot:?}");
        if want != 0 {
            assert!(start + count <= ROOM, "slot {n} lies over the ring's end: {start}");
            // (None of them fits the 400 numbers in front of the end.)
            assert!(start < 1 << 20, "{start}");
            taken.push((start, start + count));
        }
    }
    taken.sort_unstable();
    assert_eq!(taken.len(), 101);
    assert!(taken.windows(2).all(|w| w[0].1 <= w[1].0), "two draws with the same numbers: {taken:?}");

    // The counter, read some frames late: what a frame took of the ring.
    let again = |frames: u32| {
        for _ in 0..frames {
            corners.frame();
            // SAFETY: as above.
            gpu.run(|list| unsafe { corners.record_arguments(list, &mut places.clone(), dispatch) });
        }
    };
    again(8);
    let (numbers, frames) = (corners.counts.numbers.load(Relaxed), corners.counts.frames.load(Relaxed));
    assert!(frames >= 3 && numbers == frames * 384 * (5 + 100 * 2), "{numbers} in {frames}");
    assert!(corners.line().contains("205 groups a frame"), "{}", corners.line());
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

/// Frames that take more than the ring go on as they are, as long as each of their lists has room; lists that take too much of it are cut.
#[test]
fn only_a_list_that_is_too_large_for_the_ring_counts() {
    let Some(gpu) = Gpu::get() else { return };
    let corners = Corners::new(&gpu.device).expect("corners");
    let upload = |bytes| committed(&gpu.device, D3D12_HEAP_TYPE_UPLOAD, bytes, D3D12_RESOURCE_FLAG_NONE);
    let (arguments, pairs) = (upload(4096), upload(65536));
    let mapped = |b: &ID3D12Resource| {
        let mut p = std::ptr::null_mut();
        // SAFETY: a buffer the processor writes.
        unsafe { b.Map(0, None, Some(&mut p)) }.expect("mapped");
        p.cast::<u32>()
    };
    let (groups, to) = (mapped(&arguments), mapped(&pairs));
    // SAFETY: live buffers.
    let (from, pairs) = unsafe { (arguments.GetGPUVirtualAddress(), pairs.GetGPUVirtualAddress()) };
    // A frame of so many lists, each of so many draws of so many groups.
    let frames = |count: u32, lists: u32, draws: u32, of: u32| {
        // SAFETY: the card is through with the frame before (`run` waits); a mapped buffer.
        unsafe { groups.cast::<[u32; 3]>().write([of, 1, 1]) };
        for _ in 0..count {
            corners.frame();
            (0..lists).for_each(|_| {
                let mut places: Vec<(u64, u32, u32)> = (0..draws).map(|n| (from, 0, n)).collect();
                // SAFETY: an open list; live buffers, with room for the draws.
                gpu.run(|list| unsafe { corners.record_arguments(list, &mut places, |_| (pairs, to)) });
            });
        }
    };
    let now = || (corners.off(), corners.limit.load(Relaxed), corners.counts.cut.load(Relaxed));
    let full = |draws: usize| corners.full(&Front { draws: vec![(0, Draw { base: 0, at: 0, program: std::ptr::null(), words: [0; WORDS], views: [0; VIEWS], addrs: [0; ADDRS] }); draws], ..Default::default() });
    let all = DRAWS as u32;

    // Four lists with 0.43 of the ring each, together 1.7 of it.
    frames(12, 4, 100, 187);
    assert!(corners.counts.most.load(Relaxed) > u64::from(ROOM) * 3 / 2, "{}", corners.line());
    // (A draw whose piece would lie over the ring's end takes another one.)
    let most = corners.counts.most_of_list.load(Relaxed) / (187 * 384);
    assert!((100..104).contains(&most), "{}", corners.line());
    assert_eq!(now(), (false, all, 0), "{}", corners.line());

    // One list with 0.6 of it, 400 draws: from then on they end after 165. When there is none for a while, they get longer again.
    frames(1, 1, 400, 66);
    frames(LATE as u32 + 1, 1, 10, 5);
    assert_eq!(now(), (false, 165, 1), "{}", corners.line());
    assert_eq!([164, 165].map(full), [false, true]);
    frames(CALM + 1, 1, 10, 5);
    assert_eq!(now(), (false, 330, 1), "{}", corners.line());

    // Three draws that alone take more than the ring cannot be helped.
    frames(1, 1, 3, 21845);
    frames(LATE as u32 + 1, 1, 10, 5);
    assert!(corners.off(), "{}", corners.line());
    let said = gpu.complaints();
    assert!(said.is_empty(), "{}", said.join(" | "));
}

#[test]
fn a_list_is_cut_by_what_its_draws_took() {
    let all = DRAWS as u32;
    assert_eq!(cut(all, 4000, ROOM / 2, ROOM), Some(all));
    assert_eq!(cut(all, 1000, ROOM, ROOM), Some(250));
    assert_eq!(cut(100, 1000, ROOM, ROOM), Some(100));
    assert_eq!(cut(all, 70, ROOM, ROOM), Some(LEAST));
    assert_eq!([cut(all, LEAST, ROOM, ROOM), cut(all, LEAST, ROOM + 1, ROOM)], [Some(LEAST), None]);
    // (More than the ring, with draws enough to divide.)
    assert_eq!(cut(all, 1000, 2 * ROOM, ROOM), Some(125));
}

#[test]
fn ring_size_defaults_to_64mb_and_respects_override() {
    assert_eq!(ring_words_for(None), ROOM);
    assert_eq!(ring_words_for(Some("64")), ROOM);
    assert_eq!(ring_words_for(Some("32")), ROOM_COMPACT);
    assert_eq!(max_groups_for(ROOM), 21845);
    assert_eq!(max_groups_for(ROOM_COMPACT), 10922);
}

#[test]
fn the_switch_says_which_mesh_programs_are_drawn_as_vertex_programs() {
    assert_eq!(
        [Vertices::of_for("", || true), Vertices::of_for("", || false), Vertices::of_for("0", || true), Vertices::of_for("1", || false)],
        [Vertices::Packed(HashSet::new()), Vertices::Off, Vertices::Off, Vertices::Packed(HashSet::new())]
    );
    let file = std::env::temp_dir().join(format!("tequila_left_out_{}.txt", std::process::id()));
    let name = file.to_string_lossy().into_owned();
    // (Without the list of those to leave out, all are.)
    assert_eq!(Vertices::of_for(&name, || true), Vertices::Off);
    std::fs::write(&file, "00000000000000ff\r\n\r\n  1a  \r\nnot a hash\r\n").unwrap();
    assert_eq!(Vertices::of_for(&name, || true), Vertices::Packed([0xff, 0x1a].into()));
    let _ = std::fs::remove_file(&file);
}

/// What the converter makes of a console mesh program, through the pack, the pipelines, a list in front and a draw of three: a strip from the
/// target's left edge to the place its first word says, with as many triangles as the second says. Where the card has mesh programs, the same picture
/// as from that one. (Unlike the tests in `recorder_tests.rs` this wants nothing of the card but Direct3D 12 itself.)
#[test]
fn a_strip_is_drawn_from_its_numbers() {
    use super::super::bindings::tests::{Data, MESH, PIXEL};
    use super::super::desc::Pipeline;
    use super::super::{pack, pipelines::Pipelines, plan::WordsAt};
    use std::sync::Arc;
    use std::time::Duration;

    const SIDE: u32 = 64;
    const ROWS: u32 = 4 * SIDE;
    const STRIP: u64 = 0x72;
    const NOTHING: u64 = 0x73;
    let Some(gpu) = Gpu::get() else { return };
    let of = Data { words: vec![[0, 5, 0, 0], [1, 5, 0, 1]], ..Data::of(MESH) }.written();
    // (By stage: a pack is sorted.)
    let programs = [
        (STRIP, 1, 4, vec![], include_bytes!("testdata/strip.vertex.dxil").to_vec()),
        (STRIP, 3, 4, vec![], include_bytes!("testdata/strip.corners.dxil").to_vec()),
        (STRIP, 4, 0, of, include_bytes!("testdata/strip.mesh.dxil").to_vec()),
        // (`void main() {}`: a software card wants one.)
        (NOTHING, 2, 0, Data::of(PIXEL).written(), include_bytes!("testdata/strip.pixel.dxil").to_vec()),
    ];
    let pipelines_of = |name, vertices| Pipelines::new(&gpu.device, Arc::new(pack::tests::pack(name, &programs).with_vertices(vertices)), 1).expect("pipelines");
    // (Its pixel program does nothing: the strip is told by the depth it leaves.)
    let mut graphics = super::super::created::plain();
    graphics.depth.DepthEnable = true.into();
    graphics.depth.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ALL;
    graphics.depth.DepthFunc = D3D12_COMPARISON_FUNC_ALWAYS;
    graphics.rasterizer.CullMode = D3D12_CULL_MODE_NONE;
    graphics.topology = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE.0;
    graphics.depth_format = DXGI_FORMAT_D32_FLOAT;
    let strip = Pipeline { compute: None, mesh: Some(STRIP), vertex: None, pixel: Some(NOTHING), graphics: Some(graphics), form: 0 };

    assert!(pipelines_of("strip_off", Vertices::Off).vertex_forms_of(&strip).is_none(), "without the choice there is none");
    assert!(pipelines_of("strip_left_out", Vertices::Packed([STRIP].into())).vertex_forms_of(&strip).is_none(), "one that is left out has none");
    let pipelines = pipelines_of("strip", Vertices::Packed(HashSet::new()));
    let forms = pipelines.vertex_forms_of(&strip).expect("both programs are there");
    let (draws, writes) = (pipelines.get(&forms.draws, false), pipelines.get(&forms.writes, false));
    for made in [&draws, &writes] {
        assert!(made.wait(Duration::from_secs(60)).is_some(), "{:?}", made.failed());
    }

    let corners = Corners::new(&gpu.device).expect("corners");
    let signature = |kind, stride| {
        let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: kind, ..Default::default() };
        let desc = D3D12_COMMAND_SIGNATURE_DESC { ByteStride: stride, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 };
        let mut made: Option<ID3D12CommandSignature> = None;
        // SAFETY: a plain creation.
        unsafe { gpu.device.CreateCommandSignature(&desc, None, &mut made) }.expect("a signature");
        made.expect("a signature")
    };
    let (indexed, dispatch) = (signature(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, 20), signature(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, 12));
    let heap = |kind, count, flags| -> ID3D12DescriptorHeap {
        // SAFETY: a plain creation.
        unsafe { gpu.device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: count, Flags: flags, NodeMask: 0 }) }.expect("a heap")
    };
    let views = heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 64, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
    let depths = heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
    // (No program here reads a view: they are whatever stands there.)
    let first_view = unsafe { views.GetGPUDescriptorHandleForHeapStart() };
    let arguments = committed(&gpu.device, D3D12_HEAP_TYPE_UPLOAD, 4096, D3D12_RESOURCE_FLAG_NONE);
    let mut at = std::ptr::null_mut();
    // SAFETY: a buffer the processor writes: the engine's arguments, and room for pairs behind them.
    unsafe {
        arguments.Map(0, None, Some(&mut at)).expect("mapped");
        at.cast::<[u32; 3]>().write([1, 1, 1]);
    }
    let va = unsafe { arguments.GetGPUVirtualAddress() };
    let meshes = {
        let mut has = D3D12_FEATURE_DATA_D3D12_OPTIONS7::default();
        // SAFETY: a question with room for its answer.
        let _ = unsafe { gpu.device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS7, (&raw mut has).cast(), size_of_val(&has) as u32) };
        // (A software card may say it has them and draw nothing: `TEQUILA_TEST_NO_MESH=1`.)
        has.MeshShaderTier != D3D12_MESH_SHADER_TIER_NOT_SUPPORTED && std::env::var_os("TEQUILA_TEST_NO_MESH").is_none()
    };
    let picture = |words: [u32; 2], as_mesh: bool| -> Vec<bool> {
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D, Width: u64::from(SIDE), Height: SIDE, DepthOrArraySize: 1, MipLevels: 1, Format: DXGI_FORMAT_D32_FLOAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Flags: D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, ..Default::default()
        };
        let mut target: Option<ID3D12Resource> = None;
        let clear = D3D12_CLEAR_VALUE { Format: DXGI_FORMAT_D32_FLOAT, Anonymous: D3D12_CLEAR_VALUE_0 { DepthStencil: D3D12_DEPTH_STENCIL_VALUE { Depth: 0.5, Stencil: 0 } } };
        let rows = committed(&gpu.device, D3D12_HEAP_TYPE_READBACK, u64::from(ROWS * SIDE), D3D12_RESOURCE_FLAG_NONE);
        // SAFETY: live objects of the test's, in the states they are used in; each list is through before the next.
        unsafe {
            gpu.device.CreateCommittedResource(&D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() }, D3D12_HEAP_FLAG_NONE, &desc,
                D3D12_RESOURCE_STATE_DEPTH_WRITE, Some(&clear), &mut target).expect("a target");
            let target = target.expect("a target");
            let view = depths.GetCPUDescriptorHandleForHeapStart();
            gpu.device.CreateDepthStencilView(&target, None, view);
            let mesh = as_mesh.then(|| pipelines.get(&strip, false));
            let made = mesh.as_ref().unwrap_or(&draws);
            let state = made.wait(Duration::from_secs(60)).expect("a pipeline").clone();
            let WordsAt::Constants { param } = made.plan.stages[0].words.as_ref().expect("words").at else { panic!("a view for two words") };
            let mut front = Front::default();
            // The draw's own list is recorded first, as in play; the one in front of it runs first.
            let allocator: ID3D12CommandAllocator = gpu.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("allocator");
            let list: ID3D12GraphicsCommandList = gpu.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).expect("list");
            let list: ID3D12GraphicsCommandList7 = windows::core::Interface::cast(&list).expect("list 7");
            list.SetDescriptorHeaps(&[Some(views.clone())]);
            list.ClearDepthStencilView(view, D3D12_CLEAR_FLAG_DEPTH, 0.5, 0, None::<&[windows::Win32::Foundation::RECT]>);
            list.OMSetRenderTargets(0, None, false, Some(&view));
            list.RSSetViewports(&[D3D12_VIEWPORT { Width: SIDE as f32, Height: SIDE as f32, MaxDepth: 1.0, ..Default::default() }]);
            list.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: SIDE as i32, bottom: SIDE as i32 }]);
            list.SetGraphicsRootSignature(made.signature.as_ref().expect("a signature"));
            list.SetPipelineState(&state);
            list.SetGraphicsRoot32BitConstants(param, 2, words.as_ptr().cast(), 0);
            if as_mesh {
                list.DispatchMesh(1, 1, 1);
            } else {
                list.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                let (at, bytes) = corners.numbers();
                list.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW { BufferLocation: at, SizeInBytes: bytes, Format: DXGI_FORMAT_R32_UINT }));
                let mut all = [0; WORDS];
                all[..2].copy_from_slice(&words);
                assert!(corners.reserve(&mut front));
                corners.draw(&list, &indexed, &mut front, Draw { base: va, at: 0, program: Arc::as_ptr(&writes), words: all, views: [0; VIEWS], addrs: [va; ADDRS] });
            }
            let barrier = |before, after| D3D12_RESOURCE_BARRIER {
                Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                Anonymous: D3D12_RESOURCE_BARRIER_0 { Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: std::mem::transmute_copy(&target), Subresource: 0, StateBefore: before, StateAfter: after }) },
            };
            list.ResourceBarrier(&[barrier(D3D12_RESOURCE_STATE_DEPTH_WRITE, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&target), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: Default::default() };
            let footprint = D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R32_TYPELESS, Width: SIDE, Height: SIDE, Depth: 1, RowPitch: ROWS };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&rows), Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: footprint } },
            };
            list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            list.Close().expect("the list closes");
            if front.len() != 0 {
                gpu.run(|ahead| {
                    ahead.SetDescriptorHeaps(&[Some(views.clone())]);
                    let step = u64::from(gpu.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV));
                    let card = |slot: u32| D3D12_GPU_DESCRIPTOR_HANDLE { ptr: first_view.ptr + u64::from(slot % 32) * step };
                    corners.record(ahead, &mut front, card, &dispatch, |bytes| {
                        assert_eq!(bytes, 8);
                        (va + 256, at.cast::<u32>().add(64))
                    });
                });
            }
            gpu.execute(&list);
            let mut read = std::ptr::null_mut();
            rows.Map(0, None, Some(&mut read)).expect("mapped");
            std::slice::from_raw_parts(read.cast::<f32>(), (SIDE * SIDE) as usize).iter().map(|&d| d != 0.5).collect()
        }
    };
    let mut covered = Vec::new();
    for (right, triangles) in [(0.0f32, 62), (0.75, 31)] {
        let words = [right.to_bits(), triangles];
        let drawn = picture(words, false);
        if meshes {
            let mesh = picture(words, true);
            let show = |p: &[bool]| (0..SIDE as usize).step_by(4).map(|y| (0..SIDE as usize).step_by(2).map(|x| if p[y * SIDE as usize + x] { '#' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("\n");
            assert!(drawn == mesh, "another picture at {right} with {triangles}: with a vertex program\n{}\nwith the mesh program\n{}", show(&drawn), show(&mesh));
        }
        covered.push(drawn.iter().filter(|&&d| d).count());
    }
    // Half the target, but for the two half triangles at its ends; and about a half of what the second would be whole.
    assert!((1900..=2048).contains(&covered[0]) && (900..=1100).contains(&covered[1]), "{covered:?}, with mesh programs: {meshes}");
    assert_eq!(corners.counts.drawn.load(Relaxed), 2);
    println!("a strip from its numbers: {covered:?}, compared with the mesh program's: {meshes}");
}
