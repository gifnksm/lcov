# Tracefile Compatibility

This document provides the compatibility reference for
[#280](https://github.com/gifnksm/lcov/issues/280). It records which tracefile
forms each LCOV release reads and writes to guide two decisions for the Rust
`lcov` crate: which inputs to accept and preserve when merging or filtering
reports, and which forms to emit for a selected output target. The matrix helps
identify where conversion would lose coverage information.

## LCOV Versions

For versions 1.0 through 1.10, the source links point to commits in the upstream
history. The 1.1 and 1.7 through 1.9 commits match the files in the published
archives. Versions 1.2 through 1.6 differ in release metadata. Version 1.10
differs in the RPM Perl dependency.

Dates for tagged versions are the Git committer dates of the tagged commits.
Dates for earlier versions are from the published files or release listings on
SourceForge.
[LCOV archives](https://sourceforge.net/projects/ltp/files/Coverage%20Analysis/LCOV-Archives/),
[LCOV 1.6 files](https://sourceforge.net/projects/ltp/files/Coverage%20Analysis/_OLD_%20LCOV/),
[Coverage Analysis releases](https://sourceforge.net/projects/ltp/files/Coverage%20Analysis/)

| LCOV version                                                                                         | Date       | Tracefile format                                                                                                                       |
| ---------------------------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| [1.0](https://github.com/linux-test-project/lcov/tree/c641f6e694e2bebf9ef0a507091460026463d169)      |            | [readme.txt](https://github.com/linux-test-project/lcov/blob/c641f6e694e2bebf9ef0a507091460026463d169/readme.txt#L373-L399)            |
| [1.1](https://github.com/linux-test-project/lcov/tree/dfec606f3b30e1ac0f4114cfb98b29f91e9edb21)      | 2003-07-15 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/dfec606f3b30e1ac0f4114cfb98b29f91e9edb21/man/geninfo.1#L92-L138)           |
| [1.2](https://github.com/linux-test-project/lcov/tree/1cf9a02c3ea0e98cc1d8b626eaa0a2a1cbd96cf1)      | 2004-01-30 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/1cf9a02c3ea0e98cc1d8b626eaa0a2a1cbd96cf1/man/geninfo.1#L114-L165)          |
| [1.3](https://github.com/linux-test-project/lcov/tree/69a6918d4cd386aff2fbff093a6e0b5ddcc46602)      | 2004-04-28 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/69a6918d4cd386aff2fbff093a6e0b5ddcc46602/man/geninfo.1#L114-L165)          |
| [1.4](https://github.com/linux-test-project/lcov/tree/18b73d39fd9d6bc8829395baa612a6ed98b89efe)      | 2005-03-02 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/18b73d39fd9d6bc8829395baa612a6ed98b89efe/man/geninfo.1#L129-L180)          |
| [1.5](https://github.com/linux-test-project/lcov/tree/89e9d59709c9d9d8722170c86251090adc3b96c9)      |            | [geninfo.1](https://github.com/linux-test-project/lcov/blob/89e9d59709c9d9d8722170c86251090adc3b96c9/man/geninfo.1#L154-L205)          |
| [1.6](https://github.com/linux-test-project/lcov/tree/0750f8a3e5235833711d616a3763c04103cf55a5)      | 2007-08-22 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/0750f8a3e5235833711d616a3763c04103cf55a5/man/geninfo.1#L244-L295)          |
| [1.7](https://github.com/linux-test-project/lcov/tree/5c5c85a1c090360facd50cb089b8af98f0b37c47)      | 2008-11-18 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/5c5c85a1c090360facd50cb089b8af98f0b37c47/man/geninfo.1#L252-L313)          |
| [1.8](https://github.com/linux-test-project/lcov/tree/4a33269fa3a73ea2577f7616d90bd3f1d14ae460)      | 2010-02-01 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/4a33269fa3a73ea2577f7616d90bd3f1d14ae460/man/geninfo.1#L282-L356)          |
| [1.9](https://github.com/linux-test-project/lcov/tree/4dcb4f0ed014ca0f49859ef84fc9ced650f6deb8)      | 2010-08-16 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/4dcb4f0ed014ca0f49859ef84fc9ced650f6deb8/man/geninfo.1#L282-L356)          |
| [1.10](https://github.com/linux-test-project/lcov/tree/b5c1bdddd1380be3ad12952ed2747df3744e227e)     | 2012-10-11 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/b5c1bdddd1380be3ad12952ed2747df3744e227e/man/geninfo.1#L427-L501)          |
| [1.11](https://github.com/linux-test-project/lcov/tree/v1.11)                                        | 2014-06-10 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/fa2a991cf6fad37fec7650b95be705df143e058a/man/geninfo.1#L446-L520)          |
| [1.12](https://github.com/linux-test-project/lcov/tree/v1.12)                                        | 2015-10-05 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/de33f51b49dc6d01a285aa73990f03e7d982beb2/man/geninfo.1#L449-L523)          |
| [1.13](https://github.com/linux-test-project/lcov/tree/v1.13)                                        | 2016-12-19 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/b6fb452addaa6a33dcb37c101879b8b5e1e0c34c/man/geninfo.1#L449-L523)          |
| [1.14](https://github.com/linux-test-project/lcov/tree/v1.14)                                        | 2019-02-28 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/6c7ad581ab9ed66f80050970c0d559c6684613b7/man/geninfo.1#L493-L567)          |
| [1.15](https://github.com/linux-test-project/lcov/tree/v1.15)                                        | 2020-08-12 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/d100e6cdd4c67cbe5322fa26b2ee8aa34ea7ebcf/man/geninfo.1#L520-L594)          |
| [1.16](https://github.com/linux-test-project/lcov/tree/v1.16)                                        | 2022-06-03 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/dfeb7505ef372f806ddb280b52a90f41cd8169cd/man/geninfo.1#L520-L594)          |
| [2.0](https://github.com/linux-test-project/lcov/tree/v2.0)                                          | 2023-05-25 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/31b95298b1cfdd20092f5ed99578f837c8fb864f/man/geninfo.1#L948-L1045)         |
| [2.1-beta](https://github.com/linux-test-project/lcov/tree/v2.1-beta)                                | 2024-03-22 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/417448c32de4d6d4ef945df9392a2e3a93aed262/man/geninfo.1#L1155-L1340)        |
| [2.1-beta2](https://github.com/linux-test-project/lcov/tree/v2.1-beta2)                              | 2024-04-04 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/685efdf23d94a2b5915e49fc78ec9f1c773f1792/man/geninfo.1#L1164-L1349)        |
| [2.1](https://github.com/linux-test-project/lcov/tree/v2.1)                                          | 2024-04-10 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/6141622d7152b504b4e4c328ab331876f03c5442/man/geninfo.1#L1164-L1349)        |
| [2.2-beta](https://github.com/linux-test-project/lcov/tree/v2.2-beta)                                | 2024-10-04 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/b7ebec032b84d89b1bc6e200a764ec1a73bea144/man/geninfo.1#L1327-L1543)        |
| [2.2](https://github.com/linux-test-project/lcov/tree/v2.2)                                          | 2024-10-04 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/b7ebec032b84d89b1bc6e200a764ec1a73bea144/man/geninfo.1#L1327-L1543)        |
| [2.3-beta](https://github.com/linux-test-project/lcov/tree/58e45814792fc31eacb07e0e6e596e66aa5c99ae) | 2024-12-20 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/58e45814792fc31eacb07e0e6e596e66aa5c99ae/man/geninfo.1#L1370-L1675)        |
| [2.3](https://github.com/linux-test-project/lcov/tree/v2.3)                                          | 2025-01-07 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/79595562392671d4a30afbc1100033a8b27dc1c7/man/geninfo.1#L1370-L1675)        |
| [2.3.1](https://github.com/linux-test-project/lcov/tree/v2.3.1)                                      | 2025-03-28 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/5186f7394417292537d17b9a9a30f8c06bedc16c/man/geninfo.1#L1370-L1675)        |
| [2.3.2](https://github.com/linux-test-project/lcov/tree/v2.3.2)                                      | 2025-08-18 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/50d659708997dce7db20c919dda730e5465cd538/man/geninfo.1#L1421-L1726)        |
| [2.4](https://github.com/linux-test-project/lcov/tree/v2.4)                                          | 2025-12-21 | [geninfo.1](https://github.com/linux-test-project/lcov/blob/04663cac36f031cb86f25a62ad0ff0c4ce528c2d/man/geninfo.1#L1479-L1784)        |
| [2.5](https://github.com/linux-test-project/lcov/tree/v2.5)                                          | 2026-07-06 | [geninfo.rst](https://github.com/linux-test-project/lcov/blob/74c8eabbb36d7cf2454d3f0ea37bf1337641cbc5/docs/man/geninfo.rst#L663-L914) |
| [2.6](https://github.com/linux-test-project/lcov/tree/v2.6)                                          | 2026-09-29 | [geninfo.rst](https://github.com/linux-test-project/lcov/blob/a17443e7dbb31b5b7bff6beac32e7b9b02ec3342/docs/man/geninfo.rst#L677-L952) |

## Upstream LCOV Record Compatibility

In this matrix, `v` is a stable upstream LCOV version in the release list above.
An open-ended range such as `v ≥ 2.2` is verified through 2.6. Where a boundary
is unverified, the table gives the versions checked or says **Unverified**.
**Ignored** means the reader accepts the input and discards that record or
value. **Read** refers to interpretation of the fields with the relevant
coverage type enabled. **Writes** covers upstream capture and rewriting with
`lcov --add-tracefile`; the conditions column calls out differences between
those paths. This is the upstream reference for
[#280](https://github.com/gifnksm/lcov/issues/280).

### Section and Line Records

| Form | Reads | Writes | Conditions and behavior | Evidence |
| --- | --- | --- | --- | --- |
| `TN:<name>` | `v ≥ 1.0` | `v ≥ 1.0` | Ordinary testcase names such as `Test_42`. In 2.6, an explicit `TN:` belongs before the section's `SF:`. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 grammar][grammar] |
| `TN:` | `v ≥ 1.0` | `v ≥ 1.0` | The writer uses this form for an empty testcase name. | [1.0 reader][read-1-0], [1.0 default name][tn-1-0], [1.0 capture][write-1-0], [2.6 reader][tn-2-6], [2.6 writer][headers-2-6] |
| `TN` (without a colon) | Ignored in `1.0 ≤ v < 2.0`; format error by default in `v ≥ 2.0` | None | A bare line has no testcase-name effect in 1.x. A section with no testcase name rewrites as `TN:`. | [1.0 reader][read-1-0], [1.1 rewrite][write-1-1], [2.0 format error][unknown-2-0], [2.6 grammar][grammar] |
| Omitted `TN:` record | `v ≥ 1.0` | None | A tracefile can omit the testcase record. The writer emits an explicit `TN:` for an unnamed section. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 grammar][grammar], [2.6 writer][headers-2-6] |
| `TN:<name>,diff` | Full name retained in `1.2 ≤ v ≤ 1.4` and `v ≥ 1.8`; suffix discarded in `v = 1.1` and `1.5 ≤ v ≤ 1.7`; `v = 1.0` unverified for this variant | Rewrites with suffix in `1.2 ≤ v ≤ 1.4` and `v ≥ 1.8` | The ranges describe preservation on rewrite. Historical `--diff` output can append this suffix. | [1.2 reader][read-1-2], [1.5 reader][read-1-5], [1.8 reader][read-1-8], [2.0 reader][headers-read-2-0], [2.6 reader][tn-2-6] |
| `SF:<path>` | `v ≥ 1.0` | `v ≥ 1.0` | Identifies the source file for the section. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 grammar][grammar] |
| `KF:<path>` | `v ≥ 1.0` | Rewrites as `SF:` in `v ≥ 1.1` | Accepted as a synonym for `SF:`. The 1.0 capture code emits `SF:`. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [1.1 writer][write-1-1], [2.6 grammar][grammar] |
| `VER:<id>` | `v ≥ 2.0` | `v ≥ 2.0` | Written when a source version ID is available, for example from a version script or a tracefile being rewritten. | [2.0 reader][headers-read-2-0], [2.0 writer][headers-write-2-0], [2.6 version ID][version-id] |
| `#<comment>` | Ignored in `1.0 ≤ v < 2.0` and `v ≥ 2.1`; rejected by default in 2.0 | `v ≥ 2.1` | `--comment` writes new header comments. Comments from input are discarded. | [1.0 reader][read-1-0], [2.0 format error][unknown-2-0], [2.1 reader][comment-read-2-1], [2.1 writer][comment-write-2-1], [2.6 comment format][comments] |
| `DA:<line>,<count>` | `v ≥ 1.0` | `v ≥ 1.0` | Written for instrumented lines, including zero counts. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 line format][lines] |
| `DA:<line>,<count>,<checksum>` | `v ≥ 1.2` with checksum handling enabled where configurable | `v ≥ 1.2` | The checksum defaults to enabled through 1.5. From 1.6 it is opt-in via `--checksum` or the appropriate release's configuration. Rewriting without checksums can drop this field. | [1.2 reader][read-1-2], [1.2 capture][checksum-1-2], [1.6 change log][checksum-1-6], [2.6 writer][lines-write-2-6] |
| `LF:<found>`, `LH:<hit>` | Ignored in `v ≥ 1.0` | `v ≥ 1.0` | Recomputed from line records. The test with both input summaries set to 99 produced the actual counts. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 reader][summaries-read-2-6], [2.6 writer][lines-write-2-6] |
| `end_of_record` | `v ≥ 1.0` | `v ≥ 1.0` | Closes the source section. 2.6 reports misplaced records and unterminated sections as format errors by default. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [2.6 grammar][grammar] |

### Function Records

| Form | Reads | Writes | Conditions and behavior | Evidence |
| --- | --- | --- | --- | --- |
| `FN:<start>,<name>` | `v ≥ 1.0` for names without commas; `v ≥ 2.0` preserves commas in names | `1.0 ≤ v < 2.2` | A function start line must be available. In 2.0 and 2.1 this form is emitted when no end line is available or derived. | [1.0 reader][read-1-0], [1.0 capture][write-1-0], [1.16 reader][legacy-1-16], [2.0 reader][functions-read-2-0], [2.0 writer][functions-write-2-0], [2.1 writer][functions-write-2-1], [2.6 format][functions] |
| `FN:<start>,<end>,<name>` | `v ≥ 2.0` | `2.0 ≤ v < 2.2` | Written when the end line is available from the input or toolchain, or can be derived. Older readers can take the end line as the name. From 2.2 the end line is written in `FNL:`. | [1.16 reader][legacy-1-16], [2.0 reader][functions-read-2-0], [2.0 writer][functions-write-2-0], [2.1 writer][functions-write-2-1], [2.6 end-line configuration][derive] |
| `FNDA:<count>,<name>` | `v ≥ 1.7` for names without commas; `v ≥ 2.0` preserves commas in names | `1.7 ≤ v < 2.2` | Written for legacy function execution counts on rewrite and normal capture. The 1.7 `--initial` writer reverses the two fields. From 2.2 these counts are written as `FNA:`. | [1.7 reader][functions-read-1-7], [1.7 capture][functions-write-1-7], [1.7 initial capture][functions-initial-1-7], [2.0 reader][functions-read-2-0], [2.6 format][functions] |
| `FNL:<index>,<start>` | `v ≥ 2.2` | `v ≥ 2.2` | Group leader when there is no available or derived end line. Following aliases refer to the same index. | [2.2 reader][functions-read-2-2], [2.2 writer][functions-write-2-2], [2.6 format][functions], [end-line configuration][derive] |
| `FNL:<index>,<start>,<end>` | `v ≥ 2.2` | `v ≥ 2.2` | Group leader when an end line is available or derived. | [2.2 reader][functions-read-2-2], [2.2 writer][functions-write-2-2], [2.6 end-line configuration][derive] |
| `FNA:<index>,<count>,<name>` | `v ≥ 2.2` | `v ≥ 2.2` | One or more aliases follow the corresponding `FNL:`. A name can contain commas. | [2.2 reader][functions-read-2-2], [2.2 writer][functions-write-2-2], [2.6 format][functions] |
| `FNF:<found>`, `FNH:<hit>` | Ignored in `v ≥ 1.0` | `v ≥ 1.7` | Recomputed when function summaries are written. From 2.2, the writer counts groups and considers a group hit if any alias is hit. | [1.0 reader][read-1-0], [1.7 capture][functions-write-1-7], [2.2 writer][functions-write-2-2], [2.6 reader][summaries-read-2-6], [2.6 format][functions] |

### Branch and MC/DC Records

| Form | Reads | Writes | Conditions and behavior | Evidence |
| --- | --- | --- | --- | --- |
| `BRDA:<line>,<block>,<branch-id>,<count>` | `v ≥ 1.8` | `v ≥ 1.8` | Branch coverage is enabled and branch data is available. | [1.8 reader][branches-read-1-8], [1.8 capture][branches-write-1-8], [2.6 writer][branches-write-2-6] |
| `BRDA:<line>,<block>,<branch-id>,-` | `v ≥ 1.8` | `v ≥ 1.8` | The branch was not evaluated. `-` carries different information from an execution count of zero. | [1.8 reader][branches-read-1-8], [1.8 capture][branches-write-1-8], [2.6 branch format][branches] |
| `BRDA:<line>,<block>,<expression>,<taken>` | `v ≥ 2.0`, with a file-type caveat in 2.0 | `v ≥ 2.0`, where the expression is retained | Text expressions can contain commas. In the 2.0 round trip the same expression was preserved for a `.v` file and replaced with a numeric ID for a `.c` file. The C example preserved the expression from 2.1. | [2.0 reader][branches-read-2-0], [2.0 writer][branches-write-2-0], [2.1 reader][branches-read-2-1], [2.6 branch format][branches] |
| `BRDA:<line>,e<block>,<branch>,<taken>` | `v ≥ 2.0` | `v ≥ 2.0` | The branch is marked as an exception branch and is retained by the active filters. Capture requires toolchain support for exception markers. | [2.0 reader][branches-read-2-0], [2.0 writer][branches-write-2-0], [2.6 branch format][branches] |
| `BRDA:<line>,f<block>,<branch>,<taken>` | `v ≥ 2.5` | `v ≥ 2.5` | The branch is marked as fallthrough. Capture requires toolchain support. A branch uses either `e` or `f` when marked with one of these types. | [2.4 reader][branches-read-2-4], [2.5 reader][branches-read-2-5], [2.5 writer][branches-write-2-5], [2.6 branch format][branches] |
| `BRDA:<line>,U<block>,<branch>,<taken>` and `eU` / `fU` variants | `v ≥ 2.5` | `v ≥ 2.5` | `U` follows the optional branch type. Written for a branch marked unreachable when the flag is retained. | [2.5 reader][branches-read-2-5], [2.5 writer][branches-write-2-5], [2.6 branch format][branches] |
| `BRF:<found>`, `BRH:<hit>` | Ignored in `v ≥ 1.0` | `v ≥ 1.8` | Recomputed when there are countable branches. In 2.5 and 2.6, the tested unreachable branch was still emitted as `BRDA:` and excluded from the branch summaries. | [1.0 reader][read-1-0], [1.8 capture][branches-write-1-8], [2.6 reader][summaries-read-2-6], [2.6 writer][branches-write-2-6] |
| `MCDC:<line>,<group-size>,<sense>,<count>,<index>,<expression>` | `v ≥ 2.3` | `v ≥ 2.3` | MC/DC is enabled and data is available. The sense is `t` or `f`. Expressions can contain commas. | [2.3 reader][mcdc-read-2-3], [2.3 writer][mcdc-write-2-3], [2.6 MC/DC format][mcdc] |
| `MCDC:<line>,U<group-size>,<sense>,<count>,<index>,<expression>` | `v ≥ 2.5` | `v ≥ 2.5` | The sense is marked unreachable and the flag is retained. | [2.4 reader][mcdc-read-2-4], [2.5 reader][mcdc-read-2-5], [2.5 writer][mcdc-write-2-5], [2.6 MC/DC format][mcdc] |
| `MCF:<found>`, `MCH:<hit>` | Ignored in `v ≥ 2.3` | `v ≥ 2.3` | Recomputed from MC/DC data when the writer has conditions to report. In the 2.5 and 2.6 test, an unreachable sense still contributed to `MCF`, despite the manual's wording about excluded conditions. | [2.3 reader][mcdc-summary-read-2-3], [2.3 writer][mcdc-write-2-3], [2.5 writer][mcdc-write-2-5], [2.6 writer][mcdc-write-2-6], [2.6 MC/DC format][mcdc] |

### Updating the Compatibility Matrix

Run [the comparison script](../../scripts/compare-lcov-tracefiles.py) from the
repository root with Python 3 and two working upstream LCOV executables. Record
the release tag or package version for each executable.

```sh
python3 scripts/compare-lcov-tracefiles.py /path/to/old/bin/lcov /path/to/new/bin/lcov
```

The script compares records, exit statuses, and rejection diagnostics from
`lcov --add-tracefile`. Check the emitted values as well as the exit status:
older readers can silently discard records. The script exits with status 2 if an
executable fails the baseline rewrite.

1. Compare the new release's tracefile reference, reader, and writer with the
   preceding stable release. Check the capture code for capture-specific
   changes.
2. If an existing fixture cannot exercise the changed form, add an input fixture
   and any options it needs. Run the script against the preceding stable release
   and the new release.
3. Update the table with the observed behavior and source links. Check earlier
   releases if the comparison leaves a version boundary unclear. Extend each
   range only through verified releases.

For 1.0, the table uses the historical `genhtml.pl` reader and `geninfo.pl`
writer as evidence.

### External Tools

| Tool checked | Input | Output or data retained | Evidence |
| --- | --- | --- | --- |
| `llvm-cov` 18.1.8, 22.1.0, and 23.1.7 | Exporter from LLVM profiles. Reading LCOV is outside this check. | The pinned 18.1.8 and 22.1.0 sources write legacy `FN:` without end lines and `FNDA:`. The 23.1.7 C fixture also emitted numeric branch records, line counts, and summaries. | [LLVM 18.1.8 exporter](https://github.com/llvm/llvm-project/blob/llvmorg-18.1.8/llvm/tools/llvm-cov/CoverageExporterLcov.cpp#L55-L64), [LLVM 22.1.0 exporter](https://github.com/llvm/llvm-project/blob/llvmorg-22.1.0/llvm/tools/llvm-cov/CoverageExporterLcov.cpp#L55-L64), 23.1.7 fixture |
| `cargo llvm-cov --lcov` 0.9.2 with Rust 1.101.0 and LLVM 23.1.8 | Exporter from Rust-generated LLVM profiles. Reading LCOV is outside this check. | The Rust fixture emitted `SF:`, legacy `FN:` without end lines, `FNDA:`, `DA:`, and function and line summaries. | [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), Rust fixture |
| `grcov` 0.10.9 | Accepted the LLVM 23.1.7 LCOV fixture. | The default LCOV rewrite retained line and legacy function counts and omitted branch records. With `--branch`, the fixture emitted branches, but original block IDs and zero taken counts were lost on rewrite. | [grcov release](https://github.com/mozilla/grcov/releases/tag/v0.10.9), LLVM C fixture |
| Codecov | LCOV input is documented. Per-record support is **Unverified**. | Coverage fields retained by the service are **Unverified**. | [Supported report formats](https://docs.codecov.com/docs/supported-report-formats) |
| SonarQube Server 2026.1, JS/TS importer | LCOV input is documented for JS/TS. Per-record support is **Unverified**. | Coverage fields retained by the importer are **Unverified**. | [JS/TS coverage documentation](https://docs.sonarsource.com/sonarqube-server/2026.1/analyzing-source-code/test-coverage/javascript-typescript-test-coverage) |

[read-1-0]: https://github.com/linux-test-project/lcov/blob/c641f6e694e2bebf9ef0a507091460026463d169/genhtml.pl#L730-L812
[write-1-0]: https://github.com/linux-test-project/lcov/blob/c641f6e694e2bebf9ef0a507091460026463d169/geninfo.pl#L364-L437
[tn-1-0]: https://github.com/linux-test-project/lcov/blob/c641f6e694e2bebf9ef0a507091460026463d169/geninfo.pl#L60-L65
[write-1-1]: https://github.com/linux-test-project/lcov/blob/dfec606f3b30e1ac0f4114cfb98b29f91e9edb21/bin/lcov#L1120-L1146
[read-1-2]: https://github.com/linux-test-project/lcov/blob/1cf9a02c3ea0e98cc1d8b626eaa0a2a1cbd96cf1/bin/lcov#L802-L864
[checksum-1-2]: https://github.com/linux-test-project/lcov/blob/1cf9a02c3ea0e98cc1d8b626eaa0a2a1cbd96cf1/bin/geninfo#L525-L550
[read-1-5]: https://github.com/linux-test-project/lcov/blob/89e9d59709c9d9d8722170c86251090adc3b96c9/bin/lcov#L855-L872
[checksum-1-6]: https://github.com/linux-test-project/lcov/blob/0750f8a3e5235833711d616a3763c04103cf55a5/CHANGES#L1-L34
[functions-read-1-7]: https://github.com/linux-test-project/lcov/blob/5c5c85a1c090360facd50cb089b8af98f0b37c47/bin/lcov#L1056-L1085
[functions-write-1-7]: https://github.com/linux-test-project/lcov/blob/5c5c85a1c090360facd50cb089b8af98f0b37c47/bin/geninfo#L797-L834
[functions-initial-1-7]: https://github.com/linux-test-project/lcov/blob/5c5c85a1c090360facd50cb089b8af98f0b37c47/bin/geninfo#L2141-L2148
[read-1-8]: https://github.com/linux-test-project/lcov/blob/4a33269fa3a73ea2577f7616d90bd3f1d14ae460/bin/lcov#L1568-L1587
[branches-read-1-8]: https://github.com/linux-test-project/lcov/blob/4a33269fa3a73ea2577f7616d90bd3f1d14ae460/bin/lcov#L1676-L1695
[branches-write-1-8]: https://github.com/linux-test-project/lcov/blob/4a33269fa3a73ea2577f7616d90bd3f1d14ae460/bin/geninfo#L1111-L1136
[legacy-1-16]: https://github.com/linux-test-project/lcov/blob/v1.16/bin/lcov#L1730-L1760
[headers-read-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L4612-L4649
[headers-write-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L5005-L5008
[functions-read-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L4694-L4724
[functions-write-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L5024-L5065
[branches-read-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L4726-L4809
[branches-write-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L5073-L5110
[unknown-2-0]: https://github.com/linux-test-project/lcov/blob/v2.0/lib/lcovutil.pm#L4868-L4877
[comment-read-2-1]: https://github.com/linux-test-project/lcov/blob/v2.1/lib/lcovutil.pm#L6636-L6643
[comment-write-2-1]: https://github.com/linux-test-project/lcov/blob/v2.1/lib/lcovutil.pm#L7009-L7018
[functions-write-2-1]: https://github.com/linux-test-project/lcov/blob/v2.1/lib/lcovutil.pm#L7065-L7102
[branches-read-2-1]: https://github.com/linux-test-project/lcov/blob/v2.1/lib/lcovutil.pm#L6834-L6890
[functions-read-2-2]: https://github.com/linux-test-project/lcov/blob/v2.2/lib/lcovutil.pm#L7891-L7956
[functions-write-2-2]: https://github.com/linux-test-project/lcov/blob/v2.2/lib/lcovutil.pm#L8184-L8221
[mcdc-read-2-3]: https://github.com/linux-test-project/lcov/blob/v2.3/lib/lcovutil.pm#L8725-L8754
[mcdc-summary-read-2-3]: https://github.com/linux-test-project/lcov/blob/v2.3/lib/lcovutil.pm#L8788-L8798
[mcdc-write-2-3]: https://github.com/linux-test-project/lcov/blob/v2.3/lib/lcovutil.pm#L8997-L9029
[branches-read-2-4]: https://github.com/linux-test-project/lcov/blob/v2.4/lib/lcovutil.pm#L8911-L8939
[mcdc-read-2-4]: https://github.com/linux-test-project/lcov/blob/v2.4/lib/lcovutil.pm#L8980-L9010
[branches-read-2-5]: https://github.com/linux-test-project/lcov/blob/v2.5/lib/lcovutil.pm#L9217-L9266
[branches-write-2-5]: https://github.com/linux-test-project/lcov/blob/v2.5/lib/lcovutil.pm#L9576-L9610
[mcdc-read-2-5]: https://github.com/linux-test-project/lcov/blob/v2.5/lib/lcovutil.pm#L9328-L9365
[mcdc-write-2-5]: https://github.com/linux-test-project/lcov/blob/v2.5/lib/lcovutil.pm#L9611-L9647
[grammar]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L682-L704
[comments]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L706-L712
[version-id]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L726-L732
[functions]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L734-L771
[branches]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L773-L820
[mcdc]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L856-L925
[lines]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/geninfo.rst#L927-L946
[derive]: https://github.com/linux-test-project/lcov/blob/v2.6/docs/man/lcovrc.rst#L1008-L1031
[tn-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L12455-L12502
[summaries-read-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L12790-L12794
[headers-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L12909-L12925
[branches-write-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L12974-L13020
[mcdc-write-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L13022-L13062
[lines-write-2-6]: https://github.com/linux-test-project/lcov/blob/v2.6/lib/lcovutil.pm#L13064-L13095
