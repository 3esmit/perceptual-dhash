# perceptual-dhash

Horizontal dHash in Rust for comparing image brightness changes from left to right.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-dhash.git perceptual-dhash
```

```rust
use perceptual_dhash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_dhash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Each row of a 9×8 grayscale thumbnail yields eight bits. A bit is set only when the pixel to the right is brighter. The first comparison occupies the most significant bit.

## Implementation notes

Rust walks overlapping pairs within each thumbnail row and sends the comparisons directly to the bit packer. Starting a fresh window on every row prevents a comparison across the row boundary and avoids allocating ImageHash’s Boolean matrix. The `dhash` 1.4 package samples both directions from a shared 9×9 grid, so its horizontal hash can differ even with the same input pixels.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12.50 | 12.73 | 12.88 | 51.35 | 113.9 | 4.033× | 78,542 |
| 512×512 noise | 655.6 | 778.7 | 1238.6 | 1591.1 | 3367.3 | 2.043× | 1284.1 |
| 512×512 pattern | 636.9 | 784.4 | 1528.7 | 1681.3 | 5091.0 | 2.143× | 1274.9 |
| 640×480 noise | 740.7 | 900.6 | 1844.0 | 1761.6 | 3888.3 | 1.956× | 1110.4 |
| 1024×1024 noise | 2667.6 | 3218.9 | 7837.5 | 6507.8 | 8085.6 | 2.022× | 310.7 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 23.85 | 66.42 | 1.97 | 22.89 | 1.25 | 7.20 |
| 512×512 noise | 951.1 | 2053.7 | 3.12 | 24.75 | 2.40 | 8.50 |
| 512×512 pattern | 855.1 | 2446.6 | 2.97 | 24.75 | 2.24 | 8.50 |
| 640×480 noise | 937.0 | 2319.8 | 3.20 | 25.09 | 2.47 | 8.54 |
| 1024×1024 noise | 2991.0 | 6690.2 | 6.00 | 30.80 | 5.27 | 12.27 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-dhash/blob/849791ea18bd5e98b299e8960a8b2497d35cc755/LICENSE).
