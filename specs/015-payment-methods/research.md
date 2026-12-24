# Research: Philippine Payment QR Codes

Read on 2026-12-24 for spec 015. The official technical specification is kept by the Philippine Payments
Management, Inc. and was not found in public. The layout below comes from real codes decoded by others, so it
is **observed, not official**. `/speckit-plan` adds its technical decisions to this file.

## What a code holds

The content is text: numbered fields, each with a length, following the EMVCo merchant-presented format.

| Field | Meaning | Example |
|-------|---------|---------|
| 01 | `11` reusable, `12` for one payment | `11` |
| 27 | Personal account (`com.p2pqrpay`), now called InstaPay QR | |
| 28 | Business account (`ph.ppmi.p2m`), now called QR Ph | |
| 27/28, part 01 | Identification code of the bank or e-wallet | `GXCHPHM2XXX` GCash, `PAPHPHM1XXX` Maya, `BOPIPHMMXXX` BPI, `BNORPHMMXXX` BDO |
| 27/28, parts 03 and 04 | Account as the bank knows it. The use of each part differs by bank. For GCash it is not the mobile number | |
| 53, 58 | Currency `608` (peso), country `PH` | |
| 54 | Amount, optional | `140.00` |
| 59, 60 | Account name, city. Personal GCash codes hide part of the name | `JU******N D.` |
| 62, 80, 88 | Extra data of the bank, mostly on business codes | |
| 63 | Check digits (CRC-16) over everything before them | `A1B2` |

No field says "bank" or "e-wallet", and the bank's name is not in the code.

Sources: [decoded real codes and field notes](https://github.com/viraatdas/meridian/blob/HEAD/docs/research/api-notes/qr-schemes.md),
[@qrph/qrph](https://github.com/qrph/qrph), [emvqr-parser](https://github.com/AbrahamOsmondE/emvqr-parser).

## Putting the amount in

Set field 01 to `12`, write field 54, and compute field 63 again.

- One developer reports doing this with their own money on 2026-07-31: ₱1.43 was filled in and arrived as
  ₱1.43, with GCash and MariBank, on personal codes.
- The same report says that GCash refuses an amount while field 01 is still `11`, and refuses the code when a
  reference was added in field 62.
- It compares every account field of the new code with the original before showing it.

Source: [setnayan-platform pull request 5747](https://github.com/iscasasola/setnayan-platform/pull/5747). This
is one unofficial report. **Nothing was found for Maya, for BPI, or for changed business codes.** Business
codes are the bigger unknown: they carry the bank's own data in field 62, and some banks may accept an amount
only in codes they made. This is why the spec asks for a try-out (US3) and a fallback (AS2-4, AS2-5).

To do before building US2: try real codes of the owner's own accounts, each scanned from at least two other
apps.

## Reading a receipt photo

- Google's [ML Kit text recognition](https://developers.google.com/ml-kit/vision/text-recognition/v2/android)
  has a version built into the app: it works without a connection from the first start, adds about 4 MB for
  each processor type, and needs Android 5 or later. The app needs Android 8 already and may already ask for
  the camera.
- GCash receipts mark the number with ["Ref No."](https://techpilipinas.com/gcash-reference-number/). No
  public description of the receipts of other apps was found, so the words to look for, and whether the server
  can use the 6 to 32 letters and digits rule for all of them, must be checked with real receipts.
- Photos of a phone's screen can have glare and patterns. How often reading works is not known until it is
  tried (SC-008).

To do before building US8: collect receipts of the apps customers use, with names and numbers covered.

## Rules

- [BSP Circular 1055 (2019)](https://www.bsp.gov.ph/Regulations/Issuances/2019/c1055.pdf) makes banks and
  e-money issuers use one national QR standard. It binds them, not shops. The document with "the prescribed
  structure and design" is kept by the payments body.
- [BSP Memorandum M-2026-017 (8 May 2026)](https://www.bsp.gov.ph/Regulations/Issuances/2026/M-2026-017.pdf)
  tells banks to keep "clear and effective differentiation between merchant accounts and personal accounts"
  and to prevent misuse of QR codes by others than the registered merchant. It sets no rule for shops.
- [PayMongo](https://www.paymongo.com/blog/bsp-updates-2026), a payment company, says a business should use a
  QR Ph business code, and that its fees are paid by the merchant.
- No public rule was found on drawing a code again, or on using the QR Ph and InstaPay marks.
