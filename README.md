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

## Attribution

Stanford bunny — courtesy of the [Stanford 3D Scanning Repository](https://graphics.stanford.edu/data/3Dscanrep/).
