# Android APK size audit

Revision `efb9880`, ARM64, Rust 1.100.1, Dioxus 0.7.10, NDK 27.0.12077973. MB below are decimal.

| Component | Original signed APK | Optimized signed APK |
| --- | ---: | ---: |
| Entire APK | 135,610,839 B | 14,905,448 B |
| Indexed compressed native library | 64,728,429 B | 8,477,036 B |
| Indexed uncompressed native library | 248,748,856 B | 26,104,528 B |
| Unreferenced span between ZIP entries | 64,453,998 B | 0 B |
| Compressed DEX entries | 4,785,439 B | 4,785,439 B |
| Resources, signatures and ZIP metadata | 1,642,973 B | 1,642,973 B |

The original ZIP central directory indexes only one native library and one ABI. Parsing its local offsets shows an unreferenced span starting at byte 4,785,787. That offset is exactly where the previous ARM64 artifact indexed its old 64,453,364-byte compressed `libmain.so`. The current span includes 64,444,158 zero bytes. The old compressed payload is absent. This identifies unused space left in the reused Gradle output, rather than a second loadable native library. The clean release-profile output places its new native library at that same offset and contains no such span. The diagnostic does not establish a general Android Gradle Plugin regression.

LLVM reports 150,569,935 B of DWARF sections in the original native library. Static and dynamic symbol tables are additional. The debug Gradle template explicitly keeps debug symbols in native libraries and disables minification. The versioned municipal and historical runtime JSON files total 1,436,637 B before compression and are embedded in Rust. This is their source size, not a byte attribution for their share of the compressed ELF.

## Experiment

The Dioxus release path was separate from the reused debug packaging directory. Existing toolchain and dependencies were used offline.

~~~powershell
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) '.local/build-gameplay-arm64'
$env:CARGO_PROFILE_RELEASE_STRIP = 'debuginfo'
dx build -p guesser-app --platform android --no-default-features --features mobile --locked --offline --target aarch64-linux-android --release
~~~

Dioxus compiled optimized Rust but produced Gradle's signed `app-debug.apk`. `apksigner` verified signature v2 and the same signing certificate as the original. `aapt` confirmed the existing package ID, min API 24, target API 35 and only `arm64-v8a`. The ELF retains the same set of 20 Java JNI exports. The optimized APK SHA-256 is `8d976b2c20778539719ec2df2966f8ebddd0e6873ce5d0dc98867cdf33747ac4`. No physical-device smoke test was run.

## Optimization order

1. Produce handoff APKs through the optimized Rust profile and a fresh Gradle packaging output. Keep Cargo's compilation cache. Measure the final signed APK and flag regressions against the observed 14.91 MB baseline. Keep the unoptimized debug profile available for debugging.
2. Check symbol stripping on a copy of the exact native library that gets packaged and retain an unstripped artifact locally when crash diagnostics require it. The release-profile ELF still contained DWARF and symbol tables. On isolated copies, full stripping reduced that ELF from 26,104,528 B to 16,054,064 B. At the same local DEFLATE setting it went from 7,840,815 B to 5,840,506 B. This is an isolated binary measurement, not a signed APK result. Verify linker exports, signature and launch before adopting it. [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
3. If smaller packages are still needed, measure an Android build variant with R8 and resource shrinking. The current Android-side DEX costs 4.79 MB compressed. The generated Gradle release variant already enables minification, while the Dioxus command above packages the Gradle debug variant. [Android R8 optimization](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization)
4. Compare size-first Rust optimization and ThinLTO individually, and only then investigate optional Dioxus features. Cargo's mobile dependency graph includes image codecs such as AV1 through `dioxus-desktop`; dependency presence alone does not establish byte cost. Keep the current map data and geometry intact for these experiments. [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
