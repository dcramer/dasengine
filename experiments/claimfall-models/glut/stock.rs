// Appended to a private build of tools/import. No changes to the encoder.
fn cached(p: &das_asset::Pictures) -> Vec<das_asset::Size> {
    use std::hash::Hasher;
    let mut h = std::hash::DefaultHasher::new();
    for image in [p.color, p.slope, p.rough, p.open, p.glow] {
        if let Some(i) = image {
            h.write_usize(i.width);
            h.write_usize(i.height);
            h.write(i.pixels.as_flattened());
        } else {
            h.write_usize(0);
        }
    }
    h.write_u32(p.holes.unwrap_or(-1.).to_bits());
    h.write(include_bytes!("../../../crates/asset/src/skin.rs"));
    let file = format!("target/glut/nipper-2/cache/{}", h.finish());
    if let Ok(bytes) = std::fs::read(&file) {
        let mut sizes = Vec::new();
        let mut offset = 0;
        for i in 0..SIZES {
            let n = (SKIN >> i).pow(2);
            sizes.push(das_asset::Size {
                color: bytes[offset..offset + n].to_vec(),
                slope: bytes[offset + n..offset + 2 * n].to_vec(),
            });
            offset += 2 * n;
        }
        assert_eq!(offset, bytes.len());
        return sizes;
    }
    let sizes = skin(p);
    let mut bytes = Vec::new();
    for s in &sizes {
        bytes.extend(&s.color);
        bytes.extend(&s.slope);
    }
    std::fs::write(format!("{file}.tmp"), bytes).unwrap();
    std::fs::rename(format!("{file}.tmp"), file).unwrap();
    sizes
}
fn main() -> Result<(), String> {
    import(&std::env::args().skip(1).collect::<Vec<_>>())
}
