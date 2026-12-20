# Legacy wired mouse sensitivity stage visibility

This extends the [legacy wired mouse investigation](legacy-wired-mouse-performance.md). The same ten pinned original Razer product versions, renderer hashes and middleware artifacts were used. The current reference acquisition and driver SHA-256 values are in that investigation. No additional device or firmware behaviour is inferred.

REA 6.7.0 JavaScript application analysis of the hash-matched source projections produced `ev_f2d902bd46c841baae4b892f7c91d62c4a8f738c6e3428c79e076b525a10e3b6`. The original renderer's stage toggle emits the current X, Y, independent and inverted visibility fields. The parent stage visibility handler preserves the remaining stages and, when the active row is hidden, chooses the next visible row in index order, wrapping to the first visible row. The original renderer disables hiding a visible row when only two remain.

| Product | Original renderer SHA-256 | Parent handler range | Stage toggle range | Stage renderer range |
| --- | --- | --- | --- | --- |
| 70 | `59a4b60e377bc25eb95727e6b86883f4e90718dadb464b23a6e7319b41f70384` | `[4881912,4882197)` | `[4870236,4870473)` | `[4872187,4873410)` |
| 92 | `6cce76e22146a92c87cfddc86ce9a9dae691d0d00555b119c7055a1123325618` | `[5202772,5203057)` | `[5191121,5191358)` | `[5193072,5194295)` |
| 108 | `2cbdf99cd8a643227322bb50121e5a1feabfcdfafd727bb9d46157865e39a88f` | `[4893117,4893402)` | `[4881441,4881678)` | `[4883392,4884615)` |
| 110 | `852cbbda238530b5960f56fcd1f5db9421de1864b5b15470826ee817992be98c` | `[4998962,4999247)` | `[4987296,4987533)` | `[4989247,4990470)` |
| 113 | `e5fce56e7314132c938502424eb625c111dfea9e722b5444954f8454aa94dddd` | `[5003443,5003728)` | `[4991777,4992014)` | `[4993728,4994951)` |
| 120 | `60445c14aee900599b441de402ffb61946ffa5090085470ff160bb2206a922c8` | `[4929776,4930061)` | `[4918100,4918337)` | `[4920051,4921274)` |
| 132 | `6125a150375050423cd8247df19a120cbd411f6d8adc692f98c657fc9b3e6ba2` | `[4984805,4985090)` | `[4973154,4973391)` | `[4975105,4976328)` |
| 133 | `8c08072af6ab68efde74c506e76868beadb27dcecf801b865847dc0eeeec47df` | `[4880466,4880751)` | `[4868790,4869027)` | `[4870741,4871964)` |
| 150 | `6bcf1f2563b504678f6a7b2b3189ce557c38047a2fb92f4e18adff2c43f0fe22` | `[5026648,5026933)` | `[5014997,5015234)` | `[5016948,5018171)` |
| 152 | `28d3d917563557ba81788233f8fa9faf70a980f211cce9ed81674d21791e3536` | `[5006721,5007006)` | `[4995055,4995292)` | `[4997006,4998229)` |

The original ten stage renderers and parent callbacks were executed twice in isolated Chromium, covering active wrapping, hiding an inactive stage, blocked removal at two visible stages, and restoration. Both runs emitted identical results without a device operation. Runtime receipt `8f7079f6b1fe0dada3169f731dd1290b1ef3ee103d20cdfa24d10901c778cc72`.

The original DPI writers were then invoked with each emitted stage bank and active position, checking the stored state and count after every action and verifying the final original export checksum in two runs per product. Middleware receipt `d66c815e7be61b91f68fb17ac262f4538ed043337bf3c33e095a7f8d0f751d68`. Writer ranges and core artifact SHA-256 are in the previous investigation. The 10 resulting export files are retained as Rust test fixtures.

The Rust editor uses the existing stage card add and remove controls. The plus menu restores any retained hidden row. The stored stage bank keeps its original order, values and modes, and the active stage follows the recovered rule. Edits are saved to the local workspace. The same controls remain gated on measured model capabilities. Physical HID behaviour, driver execution and firmware settings still require independent validation.

## Independent Linux desktop checks

Ten isolated desktop trials imported a stock profile, selected stage five, hid it to wrap to one, hid one to advance to two, hid stage three, checked the minimum, then restored stages five and one from the plus menu. Staged settings were verified against unchanged persisted state before saving. The saved workspace was compared after restarting the resident. No USB interface was available.

| Product | Local desktop receipt SHA-256 |
| --- | --- |
| 70 | `c322533101ab4cf02e7a6c1f5c8b56f7d4dbbe50c17bdf2c42955a42b04eb47d` |
| 92 | `b1b3f259716fb99f134f1b9a068bb24524aa05a36bf323b7a7eaf5462800a7c0` |
| 108 | `a38620ff479e007726a767126d3ef6c312b576a50dbb53f7951278dec7435dcd` |
| 110 | `1544fc9213b3d0dbe4e11a8aaefd1b2841c10a3cfcffbe91d99051a14d41843b` |
| 113 | `74100029ef1cf2c5f125813bcbbebf4132c547ec8c7d56bb94d55465eb70deca` |
| 120 | `f78847e52d93b90344a768a9b8df83c5b20b92bc53bf8b60305734df8af66db0` |
| 132 | `3a2d63c7b2a930afa8aa4bf8a9314088dedd1862058f97b9f34e35f5bad27636` |
| 133 | `fb18e8218b17b6b5cb9e72ebbfc2d173ff157550e9dd6aa4e94cabb488178ec8` |
| 150 | `c5662f820b2bcc7c1bd027fd92483741cbb552b3a61e76f01729296afa8fb39c` |
| 152 | `61c119d3d30d4a7030856f0de15f55d8ad58750215608ddee61513615c3b8331` |
