# GlassDB: first-level view

Generated from the local `~/priv/glassdb-rs` working tree (HEAD `8a3ff3695c0b094d5421329d07a8e94fe467c2f6`).

The first level shows 11 workspace packages and 27 relationships between package pairs, including uses of `glassdb-proto` from `glassdb` and `glassdb-storage`. See the [resolved extraction gap](../design.md#missing-dependencies-on-glassdb-proto). Arrows represent matched actual uses between packages; dependency declarations alone do not create arrows. Arrow widths encode use counts on a logarithmic scale. The legend gives the minimum, median, and maximum counts for this view. Counts include all scanned targets and conditional alternatives. This is partial syntax analysis, with unresolved observations; it is not a purity assessment.

Regenerate the diagram:

```sh
cargo run -- ~/priv/glassdb-rs --format mermaid
```

```mermaid
flowchart LR
  %% Partial syntax analysis; no purity verdict.
  n0["glassdb (package)"]
  n1["glassdb-backend (package)"]
  n2["glassdb-backend-gcs (package)"]
  n3["glassdb-backend-s3 (package)"]
  n4["glassdb-bench-scale (package)"]
  n5["glassdb-bench-score (package)"]
  n6["glassdb-concurr (package)"]
  n7["glassdb-data (package)"]
  n8["glassdb-proto (package)"]
  n9["glassdb-storage (package)"]
  n10["glassdb-trans (package)"]
  n0 --> n1
  linkStyle 0 stroke-width:4.70px
  n0 --> n6
  linkStyle 1 stroke-width:4.31px
  n0 --> n7
  linkStyle 2 stroke-width:4.27px
  n0 --> n8
  linkStyle 3 stroke-width:1.50px
  n0 --> n9
  linkStyle 4 stroke-width:4.10px
  n0 --> n10
  linkStyle 5 stroke-width:4.29px
  n1 --> n6
  linkStyle 6 stroke-width:2.72px
  n2 --> n1
  linkStyle 7 stroke-width:3.73px
  n3 --> n1
  linkStyle 8 stroke-width:3.93px
  n3 --> n6
  linkStyle 9 stroke-width:1.97px
  n4 --> n0
  linkStyle 10 stroke-width:4.47px
  n4 --> n1
  linkStyle 11 stroke-width:3.93px
  n4 --> n2
  linkStyle 12 stroke-width:1.97px
  n4 --> n3
  linkStyle 13 stroke-width:2.72px
  n4 --> n6
  linkStyle 14 stroke-width:2.25px
  n4 --> n7
  linkStyle 15 stroke-width:2.60px
  n4 --> n10
  linkStyle 16 stroke-width:2.45px
  n5 --> n0
  linkStyle 17 stroke-width:3.70px
  n7 --> n6
  linkStyle 18 stroke-width:2.83px
  n9 --> n1
  linkStyle 19 stroke-width:5.04px
  n9 --> n6
  linkStyle 20 stroke-width:3.82px
  n9 --> n7
  linkStyle 21 stroke-width:5.33px
  n9 --> n8
  linkStyle 22 stroke-width:4.17px
  n10 --> n1
  linkStyle 23 stroke-width:5.50px
  n10 --> n6
  linkStyle 24 stroke-width:4.39px
  n10 --> n7
  linkStyle 25 stroke-width:5.83px
  n10 --> n9
  linkStyle 26 stroke-width:6.00px
  subgraph use_legend["Actual uses · logarithmic width · per view"]
    direction LR
    legend_0_from["Minimum: 1 uses"] --> legend_0_to[" "]
    legend_1_from["Median: 35 uses"] --> legend_1_to[" "]
    legend_2_from["Maximum: 725 uses"] --> legend_2_to[" "]
  end
  classDef legend_sample fill:transparent,stroke:transparent
  class legend_0_from,legend_0_to legend_sample
  linkStyle 27 stroke-width:1.50px
  class legend_1_from,legend_1_to legend_sample
  linkStyle 28 stroke-width:3.93px
  class legend_2_from,legend_2_to legend_sample
  linkStyle 29 stroke-width:6.00px
  %% 7502 internal observations; 36909 unresolved observations at this scope.
```

Explore further:

```sh
# Exclude both benchmark packages and their descendants.
# This leaves 9 packages and 19 relationships; the legend is recalculated.
cargo run -- ~/priv/glassdb-rs --exclude 'glassdb-bench-*' --format mermaid

# Show the compilation targets of two packages.
cargo run -- ~/priv/glassdb-rs --expand glassdb-storage glassdb-trans

# Show library modules within those packages, leaving other packages collapsed.
cargo run -- ~/priv/glassdb-rs --expand glassdb_storage glassdb_trans

# Focus on storage and open two modules.
cargo run -- ~/priv/glassdb-rs --level glassdb_storage --expand node_store tree_router
```
