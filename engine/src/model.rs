//! 밖에서 만든 모형을 읽는 입구. 블렌더의 기본 내보내기 형식인 glTF(.glb, .gltf)를 받는다. 그림 텍스처는 읽지 않는다
use crate::Mesh; use glam::{Mat4, Vec3 as V}; use std::{error::Error, path::Path};
/// 모형 파일 안의 한 덩어리. 위치는 이미 장면 좌표로 옮겨져 있다
pub struct Part { pub name: String, pub mesh: Mesh, pub color: [f32; 3], pub metal: f32, pub rough: f32 }
pub fn load(path: impl AsRef<Path>) -> Result<Vec<Part>, Box<dyn Error>> {
    let path = path.as_ref(); let g = gltf::Gltf::open(path)?; let bufs = buffers(&g, path)?;
    let mut out = vec![]; let scene = g.default_scene().or_else(|| g.scenes().next()).ok_or("장면이 없다")?; let mut stack: Vec<(gltf::Node, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, up)) = stack.pop() { let m = up * Mat4::from_cols_array_2d(&node.transform().matrix()); stack.extend(node.children().map(|c| (c, m))); let Some(mesh) = node.mesh() else { continue }; let nm = m.inverse().transpose();
        for (k, pr) in mesh.primitives().enumerate() { if pr.mode() != gltf::mesh::Mode::Triangles { continue; } let mut me = primitive(&pr, &bufs)?; for p in &mut me.pos { *p = m.transform_point3(V::from(*p)).to_array(); } for n in &mut me.nrm { *n = nm.transform_vector3(V::from(*n)).normalize_or(V::Y).to_array(); } if m.determinant() < 0. { for t in me.idx.chunks_exact_mut(3) { t.swap(1, 2); } }
            let mt = pr.material().pbr_metallic_roughness(); let c = mt.base_color_factor(); out.push(Part { name: format!("{}{}", node.name().or(mesh.name()).unwrap_or("part"), if k > 0 { format!(".{k}") } else { String::new() }), mesh: me, color: [c[0], c[1], c[2]], metal: mt.metallic_factor(), rough: mt.roughness_factor() }); } }
    if out.is_empty() { return Err("삼각형 모형이 없다".into()); } Ok(out)
}
/// 파일 안(또는 바로 옆 .bin)의 데이터. 다른 곳의 주소는 읽지 않는다
pub(crate) fn buffers(g: &gltf::Gltf, path: &Path) -> Result<Vec<Vec<u8>>, Box<dyn Error>> { let mut bufs = vec![];
    for b in g.buffers() { bufs.push(match b.source() { gltf::buffer::Source::Bin => g.blob.clone().ok_or("glb 안에 데이터가 없다")?, gltf::buffer::Source::Uri(u) if !u.contains(':') && !u.starts_with('/') && !u.contains("..") => std::fs::read(path.parent().unwrap_or(Path::new(".")).join(u))?, gltf::buffer::Source::Uri(_) => return Err("모형 옆에 있는 .bin 파일이나 .glb만 읽는다".into()) }); } Ok(bufs) }
/// 삼각형 한 묶음을 모형 자신의 좌표로 읽는다. 법선이 없으면 만든다
pub(crate) fn primitive(pr: &gltf::Primitive, bufs: &[Vec<u8>]) -> Result<Mesh, Box<dyn Error>> {
    let rd = pr.reader(|b| bufs.get(b.index()).map(|v| v.as_slice())); let pos: Vec<[f32; 3]> = rd.read_positions().ok_or("정점이 없다")?.collect(); let idx = rd.read_indices().map_or_else(|| (0..pos.len() as u32).collect(), |i| i.into_u32().collect());
    Ok(match rd.read_normals() { Some(n) => Mesh { pos, nrm: n.collect(), idx }, None => Mesh { pos, nrm: vec![], idx }.smooth() }) }
/// 코드로 만든 모형을 .glb로 저장한다(블렌더에서 열어 보거나 다른 프로젝트로 보낼 때)
pub fn save(path: impl AsRef<Path>, parts: &[Part]) -> std::io::Result<()> {
    let (mut bin, mut views, mut acc, mut meshes, mut nodes, mut mats) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for (i, p) in parts.iter().enumerate() { let (lo, hi) = p.mesh.pos.iter().fold((V::INFINITY, V::NEG_INFINITY), |(a, b), &q| (a.min(q.into()), b.max(q.into()))); let mut put = |b: Vec<u8>, target: u32| { views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{},"target":{target}}}"#, bin.len(), b.len())); bin.extend(b); views.len() - 1 };
        let f = |v: &[[f32; 3]]| v.iter().flatten().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(); let a = put(f(&p.mesh.pos), 34962); let b = put(f(&p.mesh.nrm), 34962); let c = put(p.mesh.idx.iter().flat_map(|x| x.to_le_bytes()).collect(), 34963); let n = p.mesh.pos.len();
        acc.push(format!(r#"{{"bufferView":{a},"componentType":5126,"count":{n},"type":"VEC3","min":[{},{},{}],"max":[{},{},{}]}}"#, lo.x, lo.y, lo.z, hi.x, hi.y, hi.z)); acc.push(format!(r#"{{"bufferView":{b},"componentType":5126,"count":{n},"type":"VEC3"}}"#)); acc.push(format!(r#"{{"bufferView":{c},"componentType":5125,"count":{},"type":"SCALAR"}}"#, p.mesh.idx.len()));
        let name: String = p.name.chars().filter(|c| !matches!(c, '"' | '\\') && !c.is_control()).collect(); meshes.push(format!(r#"{{"primitives":[{{"attributes":{{"POSITION":{},"NORMAL":{}}},"indices":{},"material":{i}}}]}}"#, i * 3, i * 3 + 1, i * 3 + 2)); nodes.push(format!(r#"{{"mesh":{i},"name":"{name}"}}"#)); mats.push(format!(r#"{{"pbrMetallicRoughness":{{"baseColorFactor":[{},{},{},1],"metallicFactor":{},"roughnessFactor":{}}}}}"#, p.color[0], p.color[1], p.color[2], p.metal, p.rough)); }
    let ids: Vec<String> = (0..parts.len()).map(|i| i.to_string()).collect(); let mut js = format!(r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[{}]}}],"nodes":[{}],"meshes":[{}],"materials":[{}],"accessors":[{}],"bufferViews":[{}],"buffers":[{{"byteLength":{}}}]}}"#, ids.join(","), nodes.join(","), meshes.join(","), mats.join(","), acc.join(","), views.join(","), bin.len()).into_bytes(); while js.len() % 4 != 0 { js.push(b' '); }
    let mut o = b"glTF".to_vec(); for v in [2u32, (28 + js.len() + bin.len()) as u32, js.len() as u32] { o.extend(v.to_le_bytes()); } o.extend(b"JSON"); o.extend(js); o.extend((bin.len() as u32).to_le_bytes()); o.extend(b"BIN\0"); o.extend(bin); std::fs::write(path, o)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn glb_roundtrip() { let m = Mesh::bevel_box(V::new(1., 0.5, 0.3), 0.05, 2, 0., 0.); let p = std::env::temp_dir().join(format!("engine_test_{}.glb", std::process::id())); save(&p, &[Part { name: "상자".into(), mesh: m.clone(), color: [0.8, 0.2, 0.1], metal: 0.25, rough: 0.5 }]).unwrap(); let r = load(&p).unwrap(); std::fs::remove_file(&p).unwrap(); assert_eq!(r.len(), 1); assert_eq!(r[0].name, "상자"); assert_eq!(r[0].mesh.idx, m.idx); assert_eq!(r[0].mesh.pos, m.pos); assert_eq!(r[0].color, [0.8, 0.2, 0.1]); assert_eq!((r[0].metal, r[0].rough), (0.25, 0.5)); }
    #[test] fn bad_file_is_an_error() { let p = std::env::temp_dir().join(format!("engine_bad_{}.glb", std::process::id())); std::fs::write(&p, b"not a model").unwrap(); let r = load(&p); std::fs::remove_file(&p).unwrap(); assert!(r.is_err()); }
}
