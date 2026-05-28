# bevy_cluster_asset

Source meshes + baked `.cluster_mesh` files for [`bevy_solari`](https://github.com/slyedoc/bevy/tree/solari-pt/crates/bevy_solari)'s clustered-LOD geometry pipeline, plus the bake CLI that produces them.

Equivalent to [JMS55/bevy_meshlet_asset](https://github.com/JMS55/bevy_meshlet_asset) — pre-baked assets you can load straight from a `bevy_solari` example without setting up a meshopt toolchain locally.

## Using the hosted asset

Load it directly via `asset_server`:

```rust
const ASSET_URL: &str =
    "https://raw.githubusercontent.com/slyedoc/bevy_cluster_asset/main/assets/bunny.cluster_mesh";

let bunny = asset_server.load(ASSET_URL);
```

Requires the `bevy_solari::cluster::ClusterPlugin` (registered automatically by `SolariPlugins`).

## Baking your own

```bash
cargo run --release -- <input.glb> <output.cluster_mesh>

# with skinning
cargo run --release -- assets/fox.glb assets/fox.cluster_mesh --skinned
```

Flags:

| Flag         | Default | Description                                                                |
|--------------|---------|----------------------------------------------------------------------------|
| `--scale`    | `1.0`   | Uniform scale applied to source positions before baking.                   |
| `--skinned`  | off     | Bake `JOINTS_0` + `WEIGHTS_0` + per-cluster bloat AABBs from the rig.      |

The CLI uses `bevy::solari::cluster::ClusterMesh::from_mesh` (gated behind the `cluster_processor` cargo feature, which pulls in `meshopt`). Tangents are auto-generated via mikktspace when the source mesh lacks them; normals are flat-shaded if missing.

## Bake stats — bunny

```text
2319 clusters across 269 groups, 8 LOD levels, 188488 vertices, animated=false
```

| File                       | Size  |
|----------------------------|-------|
| `assets/bunny.glb`         | 4 MB  |
| `assets/bunny.cluster_mesh`| 9 MB  |

## LFS

`.glb`, `.gltf`, `.bin`, `.cluster_mesh`, `.ktx2`, `.hdr` are tracked through Git LFS — clone with LFS enabled or `git lfs pull` after cloning.

## Attribution

Stanford bunny — courtesy of the [Stanford 3D Scanning Repository](https://graphics.stanford.edu/data/3Dscanrep/).
