# 02 — Catalogue

**Goal:** turn an empty till into a stocked pharmacy, and show that stock is a
ledger built from movements, not a number someone types in.

**Start from:** guide 01 — owner, manager, cashier, UGX, shop name and
pharmacy categories are set. Stay signed in as `Sam`; the owner/manager can edit
products, so use the approval prompt if the till asks.

## Steps

1. `F3` → Catalog → **New product**. Add the five products from
   [README.md](README.md) with these selling prices:
   - Paracetamol 500 mg — Pain Relief — 30
   - ORS sachet — Digestive Health — 500
   - Vitamin C 1 g — Vitamins & Supplements — 200
   - Amoxicillin 500 mg — Prescription — 150
   - Hand sanitiser 100 ml — Personal Care — 2,000

   Use **Pick…** beside Category to choose a suggested name. Give each a
   distinct barcode, e.g. `6001000000001` … `6005000000005`.
2. Open **Pack & barcodes** on each product and set:
   - Paracetamol: 100 per box, pack price 2,800, own pack barcode.
   - ORS: 20 per box, pack price 9,000.
   - Vitamin C: 60 per bottle, pack price 11,000.
   - Amoxicillin: 20 per box, pack price 2,800.
   - Sanitiser: 12 per carton, pack price 22,000.
3. Set a **Wholesale price** on each loose unit: 25, 450, 150, 120 and 1,800.
   Say: "A wholesale buyer pays this from the first unit. The sealed pack is
   already the bulk deal."
4. Press **Track stock** on each and enter the opening count, warning line and
   **Keep in stock** level:

   | Product | Opening | Warning | Keep in stock |
   |---|---:|---:|---:|
   | Paracetamol | 200 | 200 | 1,000 |
   | ORS | 100 | 100 | 400 |
   | Vitamin C | 60 | 60 | 300 |
   | Amoxicillin | 60 | 60 | 240 |
   | Sanitiser | 24 | 24 | 72 |

5. Edit **Amoxicillin → Expiry**: tick **Goes off — date every delivery**.
   Shelf life is optional; the date printed on the pack wins.
6. Under **Stock** in the sidebar, show **All stock**, then **Low stock** —
   all five appear because each opening count is at its warning line. This is
   deliberate: it feeds the restock demo in guide 07.

## Say at this point

"Stock is the sum of movements. An opening count is a movement; a sale removes
units; receiving adds them. Nothing is edited directly, and every change has a
history with a person and a date."

## Check

- Catalog shows five products with counts.
- **Low stock** filter lists all five.
- Amoxicillin's row carries the expiry flag.

## Fallback

Typing five products takes time. Alternative: use **Import / Export ▾ → Save a
template…**, fill `name,category,price,barcode`, import, then edit only the
packs, wholesale prices and stock settings. Barcodes starting with `0` must be
text in the spreadsheet.

## Snapshot

Save this stage as `~/zedko-demo-state/02-products/`.

**Next:** [03-walk-in-sale.md](03-walk-in-sale.md)
