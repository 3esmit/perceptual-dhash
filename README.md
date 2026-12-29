# dhash

Version 0.1.0

Horizontal dHash in Rust for comparing image brightness changes from left to right.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ImageHash 4.3.2 | **51.06%** | 1.96×–4.03× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-dhash.git --branch release/0.1 dhash
```

```rust
use dhash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = dhash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Each row of a 9×8 grayscale thumbnail yields eight bits. A bit is set only when the pixel to the right is brighter. The first comparison occupies the most significant bit.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **75.20% less** | 4.03× | 12.732 | 51.346 |
| 512×512 noise | **51.06% less** | 2.04× | 778.739 | 1,591.087 |
| 512×512 pattern | **53.34% less** | 2.14× | 784.402 | 1,681.255 |
| 640×480 noise | **48.88% less** | 1.96× | 900.555 | 1,761.562 |
| 1024×1024 noise | **50.54% less** | 2.02× | 3,218.949 | 6,507.823 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 12.88 | 113.9 | 78,542 |
| 512×512 noise | 1238.6 | 3367.3 | 1284.1 |
| 512×512 pattern | 1528.7 | 5091.0 | 1274.9 |
| 640×480 noise | 1844.0 | 3888.3 | 1110.4 |
| 1024×1024 noise | 7837.5 | 8085.6 | 310.7 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 23.85 | 66.42 | 1.97 | 22.89 | 1.25 | 7.20 |
| 512×512 noise | 951.1 | 2053.7 | 3.12 | 24.75 | 2.40 | 8.50 |
| 512×512 pattern | 855.1 | 2446.6 | 2.97 | 24.75 | 2.24 | 8.50 |
| 640×480 noise | 937.0 | 2319.8 | 3.20 | 25.09 | 2.47 | 8.54 |
| 1024×1024 noise | 2991.0 | 6690.2 | 6.00 | 30.80 | 5.27 | 12.27 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 8,428 | 4,780 | 7 / 0 | 4,828 | 40 |
| 512×512 noise | 786,432 | 291,356 | 266,860 | 7 / 0 | 266,908 | 40 |
| 512×512 pattern | 786,432 | 291,356 | 266,860 | 7 / 0 | 266,908 | 40 |
| 640×480 noise | 921,600 | 337,820 | 311,628 | 7 / 0 | 311,676 | 40 |
| 1024×1024 noise | 3,145,728 | 1,106,196 | 1,057,900 | 7 / 0 | 1,057,948 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 61.58 | 920.4 | 23.85 | 0 | 100.00% | 3927 | 0 | 0 |
| 512×512 noise | 1132.3 | 963.1 | 951.1 | 0 | 99.99% | 64 | 0 | 1 |
| 512×512 pattern | 1048.0 | 956.1 | 854.4 | 0.683 | 100.01% | 63 | 0 | 0 |
| 640×480 noise | 1564.9 | 976.0 | 935.0 | 1.95 | 99.97% | 55 | 0 | 1 |
| 1024×1024 noise | 3850.0 | 932.0 | 2991.0 | 0 | 99.95% | 15 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.73 | 1.97 | 1.19 | 132 | 3,240 |
| 512×512 noise | 2.74 | 3.12 | 2.34 | 132 | 20,952 |
| 512×512 pattern | 2.46 | 2.97 | 2.19 | 132 | 20,952 |
| 640×480 noise | 2.71 | 3.20 | 2.42 | 132 | 22,872 |
| 1024×1024 noise | 4.71 | 6.00 | 5.22 | 132 | 41,168 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 59.37 | 1000.2 | 178.9 | 24.72 | yes |
| 512×512 noise | 1431.1 | 1685.4 | 1721.6 | 26.64 | yes |
| 512×512 pattern | 1638.3 | 2482.3 | 1819.8 | 26.63 | yes |
| 640×480 noise | 1886.3 | 3015.5 | 2163.0 | 26.98 | yes |
| 1024×1024 noise | 5764.8 | 9477.3 | 7070.3 | 32.70 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust walks overlapping pairs within each thumbnail row and sends the comparisons directly to the bit packer. Starting a fresh window on every row prevents a comparison across the row boundary and avoids allocating ImageHash’s Boolean matrix. The `dhash` 1.4 package samples both directions from a shared 9×9 grid, so its horizontal hash can differ even with the same input pixels.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-dhash/blob/main/LICENSE).
