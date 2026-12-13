# Wired Viper Mini assignment capture

The feature-gated Rust example captures assignments from Viper Mini USB
`1532:008a` interface 00. It is an instrument for comparing the requested
and reported layer, including replies that identify a different layer.
The first physical assignment capture is still pending.

## Reference evidence

REA 6.7.0 examined selected bodies from Viper Mini Synapse 4 middleware
1.0.0, build 2610140919, commit
`72cbf870cd37f949d4b201b0c1356cdd00ad24c9`. REA evidence
`ev_5e21d7fcaf91dd5e723b4975c8a9390e11e56e6d1502ec2efe5697cc35a4df2b`
binds the profile and assignment code below. The middleware inventory
records the pinned product files and corresponding UI build.
[Viper Mini reference inventory](viper-mini-dpi.md#pinned-reference-assets)

The separate on-board engine replay verifies how Synapse labels a returned
assignment under the requested layer. The Linux collector keeps the two layer
values separate for comparison. [On-board engine evidence](viper-mini-button-assignment.md#isolated-renderer-observations)

| Recovered boundary | Artifact SHA-256 | UTF-16 range |
| --- | --- | --- |
| Active-profile getter, header and decoder | Chunk 6120 `ece242a1ecc05db1e7d12587f8ea44ecc053948df0f5274919dca2b8d4645758` | [878646, 878869), [795545, 795573), [796398, 796493) |
| Assignment getter and decoder | Same chunk 6120 | [881625, 882055), [786127, 786426) |
| Selector derivation from the product list | On-board engine chunk 7116 `140b6fb48d6ae7467518ea20ef79a44aeed2d382638e8f6c6f8241135181fdbb` | [4843, 5559) |

In Chromium, the pinned device methods generated 58 paired read exchanges
over two runs. They read the selected profile, queried the eight selectors
in normal, Hypershift and normal order, and read the mode and profile
again. The requests used the profile ID returned by the getter.
Both runs supplied profile 7 as a fixture to verify that the caller uses
the returned ID. The run with aliases supplied mode 0 for even selectors
in both layers. The profile ID, aliases and assignment values were
simulated. The installed Synapse UI and physical assignment reads remain
unverified.

## Linux validation

The measured Viper Mini control interface has the 94-byte report descriptor
with SHA-256 `7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4`.
The original Linux HID capture measured firmware 1.3 and mode 0/0 on
the same USB generation. It measured no assignment replies.
[Physical Viper Mini readback](viper-mini-dpi.md#physical-linux-readback)

An isolated Linux guest used that descriptor and the source-built Rust
example through real `hidraw`, `dummy_hcd.0` and `raw_gadget`. Each
successful run retained all 24 samples, including the requested and
reported layers separately. The altered-profile run retained the raw
feature reports and rejected the observation. The altered-descriptor run
exited before sending any feature report. All guest replies for the active
profile and button assignments were simulated. Only getter commands were
sent.

| Private evidence | SHA-256 |
| --- | --- |
| Earlier physical Viper Mini getter capture | `c048220ef2ee18b25a965cf604106c880b8ccafd423d1bfee11c7d1f994447ff` |
| Pinned browser replay | `9a34f67cf24c33c73caa4a3c6c0189d3c41f24ed0ca2decdfbedcdad97db22b1` |
| Isolated Linux acceptance | `6e7a36df11b10e197d0404bae14c97c7886f2e10ace31068ae996bc9fbc02804` |

## Capture on a connected Viper Mini

Use the previously verified descriptor file and the selected interface 00
node. The example uses the desktop user's runtime device lock and validates
the descriptor, firmware, mode and active profile. It rejects a changed
HID generation, mode, profile or base-layer bookend. A rejected exchange
leaves any collected feature reports in the JSON receipt.

```sh
cargo run --locked -p razinux-platform --features viper-button-research \
  --example viper_button_capture -- /dev/hidrawN /path/to/reference-descriptor.bin \
  > viper-mini-assignment-capture.json
```

Record the loaded Windows middleware and driver before comparing a real
assignment edit or a delivered key event. The capture records assignment
state and reported modes. Physical changes, firmware layer isolation and
delivered input require separate observations.
