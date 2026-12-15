<p align="center">
  <img src="../../presentation/marks/copywiz.svg" width="96" height="96" alt="">
</p>

<h1 align="center">CopyWiz file-copy research</h1>

<p align="center">How file size, concurrency and storage affect copy performance.</p>

[CoreWiz](../../README.md#research-and-benchmarks) / CopyWiz research

The CopyWiz project investigated how file size, concurrency and storage change copy performance. BatchRouter publishes the four original engineering notes, a Windows experiment log, a reusable benchmark harness, and the 18 baseline medians collected here. [Technical report (PDF)](copywiz-file-copy-study.pdf) · [Published medians (CSV)](windows-baseline.csv) · [External research](references.md)

## The same tree, different results

The December 2026 Windows trials copied the same pnpm project tree of 18,573 files in 2,363 directories (approximately 0.45 GB, with links excluded). Each value is the median of three rounds with cold-source-cache preparation. The two tools were the historical CopyWiz `auto` profile and robocopy `/MT:8`.

| Storage route | Time measured | CopyWiz | robocopy `/MT:8` |
| --- | --- | ---: | ---: |
| NVMe SSD → NVMe SSD | Until the copy process exited | 3.55 s | **2.89 s** |
| SSD → SATA HDD | Until the copy process exited | **28.44 s** | 42.19 s |
| SSD → SATA HDD | Until exit plus the sampled file flush | **63.2 s** | 78.7 s |

On the HDD route, CopyWiz used 32.6% less elapsed time to process exit and 19.7% less time with the sampled flush included. On the NVMe route, robocopy used 18.6% less elapsed time to process exit. On the separate 3.65 GB movie copied SSD to SSD, the same profiles recorded 1.93 s and 1.94 s. The individual observations are unavailable, which leaves the repeatability of that 0.01 s difference unresolved. [Original measurements and development log][findings] · [Published Windows results][product-study]

## How to read the measurements

- The published host was a Ryzen 5 3600 running Windows 11 with 32 GB RAM and real-time protection enabled. The log lists Kingston A2000 and WD SN570 NVMe storage, plus a Seagate ST2000DM008 HDD. These are storage routes on one machine. [Machine and workload record][findings]
- `process_exit` measures wall time from launching the copy process until it exits. `exit_plus_sampled_flush` adds the harness's post-exit pass over the destination, which attempts to flush individual files at least 1 MiB. Keep the two metrics separate. The latter is a sampled operation and cannot establish whole-device write durability. [Timing and flush implementation][harness]
- Two xcopy rows recorded 961 missing files each. The CSV preserves their times with `output_status=incomplete`. Compare speed only among rows where the output completed for the same workload, storage route and timing metric. The harness checks file sizes and SHA-256 after timing, and records selected metadata checks separately. [Harness][harness] · [All published medians][original-csv]
- The CSV preserves 16 process-exit rows and two exit-plus-flush rows. It transcribes previously published medians. The original source trees, per-run SQLite observations, individual timing samples and hashes for the historical CopyWiz binaries were not published with it. These figures describe historical Windows builds. Linux and macOS have correctness CI, with no matching timing series in this record. [Provenance and reproduction guide][product-study] · [Current CopyWiz releases][copywiz-releases]

## The original engineering notes

These are BatchRouter design investigations. They include source reading, experiments, and hypotheses with different levels of evidence. The [external reading list](references.md) lists papers and primary documentation separately.

| Note | Engineering question |
| --- | --- |
| [Windows copy speed][windows] | Where do native copy APIs, pre-allocation, and per-file handle costs affect Windows throughput? |
| [Windows copy gap deep dive][windows-gap] | Which API, scheduling and handle-management hypotheses explain the measured gap to robocopy? |
| [HDD and NAS algorithms][hdd-nas] | How could seek order, storage queues and network latency guide thread counts and copy order? |
| [Linux and macOS copy speed][unix] | When could native copying, filesystem cloning or asynchronous I/O reduce copying work? |
| [Experiment log][findings] | Which prototype results were measured, which were noisy, and which questions were still open? |

The warm Windows development sweeps found a large pre-allocation effect. An experimental write loop took 20–35 s without pre-sizing and 2.90–3.06 s with it. Moving handle closure to background threads increased times in a separate sweep, and some profiles slowed substantially at 32 workers. These are separate development experiments with their own cache and profile settings. [Original experiment log][findings]

## Reproduce the method

Use the [pinned Python harness][harness] and the [CopyWiz reproduction guide][reproduction] to test freshly generated inputs on Windows. The generator creates a 20,000-file tree and two 2 GiB files and records source hashes. Name the source and destination devices, record tool and OS versions, and keep the same generated tree when comparing routes. Use a fresh benchmark scratch directory because the harness recreates its destination on each trial. Keep the cache preparation, tool order, wall-time interval and output completeness with the timing results.

The source snapshot is [BatchRouter/CopyWiz at `d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6`][source]. The local [CSV](windows-baseline.csv) is byte-identical to [the CSV at that revision][original-csv]. Its SHA-256 is `5e85c94a7a3daa798fcd0fa8f0ae7dde71c53ce057d405479cf3109a25740023`.

Run `python research/copywiz/make_pdf.py` from the CoreWiz checkout with ReportLab available to build the report from the archived CSV. [Report generator](make_pdf.py)

[source]: https://github.com/BatchRouter/CopyWiz/commit/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6
[windows]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/research/windows_copy_speed.md
[windows-gap]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/research/windows_gap_deep_dive.md
[hdd-nas]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/research/hdd_nas_algorithms.md
[unix]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/research/linux_macos_copy_speed.md
[findings]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/FINDINGS.md
[harness]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/bench/bench.py
[original-csv]: https://github.com/BatchRouter/CopyWiz/blob/d0ca210db76ccf10659d1c9aaf33a5dd304bbfd6/site/results/windows-baseline.csv
[product-study]: https://batchrouter.github.io/CopyWiz/research.html#benchmark-results
[reproduction]: https://batchrouter.github.io/CopyWiz/research.html#reproduce
[copywiz-releases]: https://github.com/BatchRouter/CopyWiz/releases
