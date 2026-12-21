# BlackShark V2 Pro (2023) firmware equaliser transport

The [middleware bridge investigation](blackshark-v2-pro-playback-bridge.md) found that product 1365, middleware build 2611120908, routes its software THX EQ selection through additional hardware preset and band operations. The exact manifest SHA-256 is `f455f12cdfa31df7f0a70af9fad812b1466ecf8337f72b1922ced311f3f2f5e1`. Its current main factory declares `AudioMxicDevice`, remote mode and hardware EQ group and index values. The dynamic selector in `3487.b8a182a2a13398d13867.js` SHA-256 `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` loads chunks 6555 and 7930 for module 4193.

## Recovered transport and measured original replay

REA 6.7.0 analysed both exact chunks, evidence `ev_f413bcdf49bbfa28794bf4afa33642cf7639ff26001f3e4c3854972ce1d9d02c`, full receipt SHA-256 `30a49ca474b339bf9c391fb7b35a7636246a0a3c9d1f5f9b1998eb725585ce47`.

| Original artifact | SHA-256 | Source boundary |
| --- | --- | --- |
| `AudioMxicDevice.8dd7cb94d99f3e929af8.js` | `2ddfe9b4f82be74216c825c2733847fd14b18f4a38d288e254972694c5302020` | Module 4193 `[5359,15590]`, base class 79252 `[488,5353]`, EQ command helpers 35910 `[15597,37099]` |
| `6555.80db516829b239528b28.js` | `80d3ee2bb04e644f66c96cdde3e7d77f3de08ecd8435dc47875562ef8add5f2c` | Command constant module 56555 `[488,8367]` |
| `main.963674586be736d05e2a.js` | `102c6163655a33342662bf0d50bd02f38aac98ceda8e23f95b5fcc6ca1f4fe7e` | Status module 85633 `[111463,115246]`, byte and enum helpers 97829 `[115253,118767]` |
| `3487.b8a182a2a13398d13867.js` | `f29b1e7d752db29dd86b29fa3976fbcb138de9c0005c9787cd6f332f2437f706` | EQ preset and group enumeration module 42271 `[801369,803122]` |

The original class, command helpers, status and byte helpers and enum tables were loaded in an isolated offline Node context, with the Electron HID bridge, locking and logging replaced with inert test interfaces. It constructed six complete getter and setter requests against a synthetic product 1365 endpoint and parsed synthetic replies. Two independent executions returned identical receipts, SHA-256 `22fd6344d5503fcec276a1e208d3051976cae522a8d38d3c2711ac20ed68af80`. The declared interface was 3 in each bridge request. No physical device was contacted.

The Mxic class writes a 64-byte report with bytes `[2,128,length+5,0,0,80,65,commandType,0,length]`, followed by the command and payload. The remaining bytes are zero. `sendCommand` first sends the remote-mode command `[225,1]` under command type 14, awaits the first byte 79 from `hid.getInputReport`, then sends the requested EQ operation under command type 8. `sendCommandOut` reads its input acknowledgement before requesting a correlated reply from `hid.read`. Remote-mode changes do not perform this final read. The recovered parser reads one or more submessages with sync bytes `[80,73]`, a little-endian 16-bit payload length and a 10-byte submessage header, then matches the expected response prefix in the payload. The original setter reports success when the expected response header arrives. It does not independently confirm the setting.

| Operation | Command header | Matched response prefix |
| --- | --- | --- |
| Read preset index | `[19,0,0]` | `[19,1,1]` |
| Write preset index | `[147,0,1]` | `[147,1,1]` |
| Read EQ group | `[29,0,0]` | `[29,1,1]` |
| Write EQ group | `[157,0,1]` | `[157,1,1]` |
| Read ten EQ bands | `[21,0,0]` | `[21,1,10]` |
| Write ten EQ bands | `[149,0,10]` | `[149,1,1]` |

The original enum declares groups 1 (Standard) and 2 (Esports) and preset values 0, 7–9 and 250–255. A test curve at the model's measured ±5 dB UI bounds encoded negative values -5, -4 and -3 as 251, 252 and 253 respectively. The original getter returned the raw bytes unmodified; the Rust getter likewise retains raw values. The Rust codec bounds setters to the measured UI range and enforces correlated, complete response payloads, correct command type and unambiguous replies. These stricter checks are deliberate conservative validation policy. A response byte is preserved without inferring the firmware's success semantics.

The current Linux USB inventory exposed the two Naga Pro USB connections and no BlackShark device. No synthetic descriptor was treated as physical evidence. Linux HID endpoint selection, report delivery, signed-band readback interpretation, persistence, route coordination and acoustic output need a physical BlackShark 2023 trial. No resident hardware route is enabled by this codec.
