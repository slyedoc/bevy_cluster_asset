//! Bake a glTF mesh into bevy_solari's `.cluster_mesh` format.
//!
//! ```text
//! cargo run --release -- <input.glb> <output.cluster_mesh>
//! cargo run --release -- <input.gltf> <output.cluster_mesh> --skinned
//! ```

use std::{fs::File, io::BufWriter, path::PathBuf};

use bevy::{
    asset::RenderAssetUsages,
    math::{Vec2, Vec3, Vec4},
    mesh::{Indices, Mesh, PrimitiveTopology, VertexAttributeValues},
    solari::cluster::{write_cluster_mesh_sync, ClusterMesh, MAX_JOINTS_PER_MESH},
};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Bake a glTF mesh into bevy_solari's .cluster_mesh format"
)]
struct Args {
    /// Source glTF / GLB file.
    input: PathBuf,
    /// Output `.cluster_mesh` path.
    output: PathBuf,
    /// Uniform scale applied to source positions before baking.
    #[arg(long, default_value_t = 1.0)]
    scale: f32,
    /// Bake skinning data (JOINTS_0 + WEIGHTS_0 + per-cluster bloat
    /// AABBs). Errors out if the source primitive lacks either
    /// attribute, or if the parent skin's joint count exceeds
    /// `MAX_JOINTS_PER_MESH`.
    #[arg(long)]
    skinned: bool,
}

fn main() {
    let args = Args::parse();

    let (document, buffers, _images) =
        gltf::import(&args.input).expect("failed to read source glTF");

    let primitive = document
        .meshes()
        .next()
        .and_then(|m| m.primitives().next())
        .expect("source glTF has no mesh / primitive");

    let reader = primitive.reader(|b| buffers.get(b.index()).map(|x| &*x.0));

    let positions: Vec<[f32; 3]> = reader
        .read_positions()
        .expect("primitive missing POSITION")
        .map(|p| [p[0] * args.scale, p[1] * args.scale, p[2] * args.scale])
        .collect();
    let uvs: Vec<[f32; 2]> = reader
        .read_tex_coords(0)
        .map(|t| t.into_f32().collect())
        .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);
    let read_indices: Option<Vec<u32>> = reader.read_indices().map(|r| r.into_u32().collect());

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all());
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        positions.iter().map(|p| Vec3::from_array(*p)).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        uvs.iter().map(|uv| Vec2::from_array(*uv)).collect::<Vec<_>>(),
    );

    if let Some(read_normals) = reader.read_normals() {
        let v: Vec<Vec3> = read_normals.map(Vec3::from_array).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, v);
    }

    // Skinning attrs go in BEFORE indexification so merge_duplicate_vertices
    // can dedup on joints/weights too.
    let read_joints: Option<Vec<[u16; 4]>> = if args.skinned {
        Some(
            reader
                .read_joints(0)
                .expect("`--skinned` set but primitive missing JOINTS_0")
                .into_u16()
                .collect(),
        )
    } else {
        None
    };
    let read_weights: Option<Vec<[f32; 4]>> = if args.skinned {
        Some(
            reader
                .read_weights(0)
                .expect("`--skinned` set but primitive missing WEIGHTS_0")
                .into_f32()
                .collect(),
        )
    } else {
        None
    };
    if let Some(joints) = read_joints {
        assert_eq!(joints.len(), positions.len(), "JOINTS_0 vs POSITION length");
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        );
    }
    if let Some(weights) = read_weights {
        assert_eq!(weights.len(), positions.len(), "WEIGHTS_0 vs POSITION length");
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    }

    if let Some(indices) = read_indices {
        mesh.insert_indices(Indices::U32(indices));
    } else {
        // glTF allows un-indexed primitives (Fox.glb). dedup + index in one shot.
        mesh.merge_duplicate_vertices()
            .expect("merge_duplicate_vertices failed (un-indexed source)");
    }

    if mesh.attribute(Mesh::ATTRIBUTE_NORMAL.id).is_none() {
        // Source missing NORMAL (Fox.glb, etc.) — derive FLAT vertex
        // normals. Smooth-averaging blurred hard creases on low-poly
        // sources; flat keeps the silhouette right.
        // `compute_flat_normals` requires un-indexed geometry, so
        // unweld → flat → re-merge.
        if mesh.indices().is_some() {
            mesh.duplicate_vertices();
        }
        mesh.compute_flat_normals();
        mesh.merge_duplicate_vertices()
            .expect("merge_duplicate_vertices after flat-normal compute");
    }

    if let Some(tangents) = reader.read_tangents() {
        let v: Vec<Vec4> = tangents.map(Vec4::from_array).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, v);
    }
    // No explicit `generate_tangents` — ClusterMesh::from_mesh
    // auto-generates on a local clone if missing.

    let inverse_bind_count = if args.skinned {
        let skin = document.skins().next().expect(
            "`--skinned` set but glTF has no skins; expected JOINTS_0 to reference a skin",
        );
        let joint_count = skin.joints().count() as u32;
        assert!(
            joint_count <= MAX_JOINTS_PER_MESH,
            "rig has {joint_count} joints; exceeds MAX_JOINTS_PER_MESH = {MAX_JOINTS_PER_MESH}",
        );
        Some(joint_count)
    } else {
        None
    };

    let mut cluster_mesh = ClusterMesh::from_mesh(&mesh).expect("ClusterMesh::from_mesh failed");
    if let Some(count) = inverse_bind_count {
        cluster_mesh.set_inverse_bind_count(count);
    }

    let file = File::create(&args.output).expect("create output file");
    let writer = BufWriter::new(file);
    write_cluster_mesh_sync(&cluster_mesh, writer).expect("write .cluster_mesh failed");

    println!(
        "wrote {} (.cluster_mesh v1, {} clusters across {} groups, {} LOD levels, {} vertices, animated={})",
        args.output.display(),
        cluster_mesh.clusters().len(),
        cluster_mesh.groups().len(),
        cluster_mesh.lod_levels(),
        cluster_mesh.vertex_positions().len(),
        cluster_mesh.is_animated(),
    );
}
