use super::*;
use frame::objects::{Object, ResourceInfo};

fn event(out: &mut Vec<u8>, kind: u8, seq: u64, payload: &[u8]) {
    out.push(kind);
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
}

fn call(out: &mut Vec<u8>, seq: u64, entry: Entry, this: u64, args: &[u8]) {
    let mut p = (entry as u16).to_le_bytes().to_vec();
    p.extend_from_slice(&this.to_le_bytes());
    p.extend_from_slice(args);
    event(out, vicrec::event::CALL, seq, &p);
}

fn record_copy(live: &mut Live, seq: u64, list: u64, dst: u64, src: u64) {
    let mut b = Vec::new();
    call(&mut b, seq, Entry::ListReset, list, &[0; 16]);
    let mut args = dst.to_le_bytes().to_vec();
    args.extend_from_slice(&src.to_le_bytes());
    call(&mut b, seq + 1, Entry::CopyResource, list, &args);
    call(&mut b, seq + 2, Entry::ListClose, list, &[]);
    live.batch(&b);
}

fn execute(live: &mut Live, seq: u64, queue: u64, list: u64) {
    let mut args = 1u32.to_le_bytes().to_vec();
    args.extend_from_slice(&8u32.to_le_bytes());
    args.extend_from_slice(&list.to_le_bytes());
    let mut b = Vec::new();
    call(&mut b, seq, Entry::Execute, queue, &args);
    live.batch(&b);
}

#[test]
#[ignore = "requires RADV and GPU sparse title memory"]
fn closed_texture_list_reads_the_latest_title_bytes() {
    let mem = Arc::new(umem::Memory::new(umem::Config { full_features: true, chunk_size: 16 << 20, ..Default::default() }).expect("umem"));
    // Inside the title window (`1 << umem::TITLE_ADDRESS_BITS`): shaders and copies reach it only there.
    let window = umem::reserve(Some(0x10_0000_0000), 256 << 20).expect("reserve");
    let pool = mem.create_pool(umem::Kind::GttCached, 64 << 20, 4 << 20).unwrap();
    let (source, alias) = (window, window + (128 << 20));
    mem.pool_view(pool, 0, 64 << 10, source).unwrap();
    mem.pool_view(pool, 0, 64 << 10, alias).unwrap();
    let dev = crate::dev::Dev::from_umem(mem.clone()).unwrap();
    let tm = crate::tmem::TitleMemory::new(mem.clone());
    let tools = crate::shader::Tools::offline(crate::shader::Containers::Dir("/tmp".into()), "/tmp/vkback-texture-test.sqlite".into(), "/tmp/unused-translate".into(), "/tmp/unused-probe".into());
    let cfg = crate::Config { tools, capture: "/tmp".into(), shaders: vec![], skip_upload: Default::default(), heap_slots: 1024, heap_addrs: Default::default() };
    let be = VulkanBackend::with_dev(cfg, dev, Some(tm)).unwrap();
    let mut live = Live::new(be, Box::new(|s| eprintln!("{s}")));
    // layout 0 + 2D + no flags maps to SW_4KB_S (tiled, non-XOR): the source is a copied image, not an in-place linear alias, so only TexWatch/refresh can make CPU writes visible.
    let desc = ResourceDesc { dimension: 3, alignment: 0, width: 4, height: 4, depth_or_array: 1, mips: 1, format: 28, samples: 1, quality: 0, layout: 0, flags: 0 };
    let (queue, list) = (1, 2);
    for (id, kind) in [(queue, Kind::Queue { desc_type: 0, extended: false }), (list, Kind::List { kind: 0, extended: false })] {
        live.objects.by_id.insert(id, vec![Object { id, kind, entry: None, created: 0, gone: None, in_window: true, addresses: vec![] }]);
    }
    let mut results = Vec::new();
    for case in 0..3u64 {
        let (src, dst) = (10 + 2 * case, 11 + 2 * case);
        let target = ResourceDesc { layout: 1, flags: 1, ..desc };
        for (id, d, addr) in [(src, desc, Some(source as u64)), (dst, target, None)] {
            let resource = ResourceInfo { desc: Some(d), address: addr, size: 64, size_is_estimate: true, heap: None };
            live.objects.by_id.insert(id, vec![Object { id, kind: Kind::Resource(resource), entry: None, created: 0, gone: None, in_window: true, addresses: vec![] }]);
            live.meta.lock().unwrap().insert(id, ResMeta { desc: d, address: addr });
        }
        unsafe { std::ptr::write_bytes(source as *mut u8, 0x36, 64 << 10) };
        let seq = 10 + case * 20;
        record_copy(&mut live, seq, list, dst, src);
        execute(&mut live, seq + 3, queue, list);
        assert_eq!(live.be.read_image(dst).unwrap().0.as_slice(), &[0x36_u8; 64]);
        assert!(live.be.texw.watched(src), "case {case}: source must be on the TexWatch path");
        record_copy(&mut live, seq + 4, list, dst, src);
        if case != 0 {
            let at = if case == 1 { source } else { alias };
            unsafe { std::ptr::write_bytes(at as *mut u8, 0xb9, 64 << 10) };
            let mut written = (at as u64).to_le_bytes().to_vec();
            written.extend_from_slice(&(64u64 << 10).to_le_bytes());
            let mut b = Vec::new();
            event(&mut b, vicrec::event::WRITTEN, seq + 7, &written);
            live.batch(&b);
        }
        execute(&mut live, seq + 8, queue, list);
        results.push(live.be.read_image(dst).unwrap().0);
    }
    let [without_second_write, after_direct_write, after_alias_write]: [_; 3] = results.try_into().unwrap();
    assert_eq!(without_second_write.as_slice(), &[0x36_u8; 64]);
    assert_eq!(after_direct_write.as_slice(), &[0xb9_u8; 64]);
    assert_eq!(after_alias_write.as_slice(), &[0xb9_u8; 64]);
    drop(live);
    mem.unview(alias, 64 << 10).unwrap();
    mem.unview(source, 64 << 10).unwrap();
    mem.destroy_pool(pool).unwrap();
}
