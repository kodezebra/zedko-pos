# 03 — Walk-in sale

**Goal:** show a complete counter sale, exact change, cash rounding and the
fact that the books match the drawer.

**Start from:** guide 02 — five products with stock. Sign in as cashier `Sam`.

## Steps

1. `F1` opens Sell with the search field focused. Type "paracetamol".
2. Tap the product tile once: one loose tablet at **30** enters the cart. Tap
   the small **×N** badge on the tile: one sealed box at **2,800** is added as a
   separate line. Tap the tile once more for a second tablet.
3. Point out the cart: three lines, two products, quantity three units in total
   (one box + two tablets). The totals pane reads **Subtotal 2,860** and "Rounds
   to **2,900** in cash" — UGX rounds to the nearest 100, with the difference
   stored on the sale.
4. `Ctrl+Enter` (or **Pay**). The tender panel shows **To pay 2,900** in large
   type. Type cash received `3,000`, or tap the **Exact** chip and then 3,000.
   The change row updates as you type: **100**.
5. **Complete sale**. Cart empties, the till returns to Sell, and the status
   bar shows the cart is clear.
6. `F2` → **Transactions** → open the sale. Read back: lines, amount paid,
   method and change. **Preview PDF** shows the A4 slip in the viewer; **Print
   A4** sends it to the printer, or opens the same viewer when no printer is
   configured.
7. `F3` → Catalog → Paracetamol: the count is now **98** (200 − 100 for the box
   − 2 loose tablets). Open **More actions → Stock history** to show the single
   sale movement with its signed delta.

## Say at this point

"The price list says 2,860; the drawer holds 2,900 after rounding. Both figures
are on the sale, so the till's takings match the cash. Every sale is signed by
the person who took the money."

## Check

- Sale appears in Transactions with paid 3,000 and change 100.
- Day (`F2`) takings show **2,900**.
- Paracetamol stock is 98, with one history row.

## Fallback

If the rounding line is missing, confirm currency is UGX (guide 01). If there
is no printer, use **Preview PDF** — the behaviour is the same page.

## Snapshot

Save as `~/zedko-demo-state/03-sale/`.

**Next:** [04-companion-scan.md](04-companion-scan.md)
