# Pharmacy starter guide

Worked examples for setting up and running a pharmacy till: six products and six
everyday flows. The prices and barcodes below are invented for the example —
replace them with your own. For the full reference see
[USER_GUIDE.md](../USER_GUIDE.md); for installation see [README.md](../README.md).

## Set up the catalogue once

1. **Settings → Business type = Pharmacy**, then **Apply suggested categories**.
   Nothing is inserted until you ask; the suggested shelves are Baby Care,
   Cold & Flu, Digestive Health, First Aid, Over-the-Counter, Pain Relief,
   Personal Care, Prescription, Skin Care, and Vitamins & Supplements.
2. **Catalog (`F3`) → Import / Export ▾ → Save a template…**, fill in
   `name,category,price,barcode`, then **Import from CSV…**. The CSV sets only
   those basic columns — packs, wholesale prices, expiry and stock are finished
   in the product form.
3. Format the barcode column as **text** in the spreadsheet so leading zeros
   survive; the till does not pad barcodes.
4. Edit each product to add a pack, a wholesale price, stock tracking and an
   opening count. Turn on expiry only for products that are dated on delivery.

## Six example products

| Product | Category | Sold as / price | Pack | Wholesale price | Stock setup |
|---|---|---|---|---|---|
| Paracetamol 500 mg | Pain Relief | tablet · 30 | 100/box @ 2,800, own barcode | 25/tablet | Track stock; warn 200; keep 1,000 |
| Amoxicillin 500 mg | Prescription | capsule · 150 | 20/box @ 2,800 | 120/capsule | Track stock + **Goes off — date every delivery**; warn 60; keep 240 |
| ORS sachets | Digestive Health | sachet · 500 | 20/box @ 9,000 | 450/sachet | Track stock; warn 100; keep 400 |
| Vitamin C 1 g | Vitamins & Supplements | tablet · 200 | 60/bottle @ 11,000 | 150/tablet | Track stock; warn 60; keep 300 |
| Infant formula 400 g | Baby Care | tin · 28,000 | none | none | Track stock + expiry dates; warn 12; keep 36 |
| Hand sanitiser 100 ml | Personal Care | bottle · 2,000 | 12/carton @ 22,000 | 1,800/bottle | Track stock; warn 24; keep 72 |

Give the loose strip and the sealed box different barcodes. Cash totals round to
the nearest 100 in UGX **at payment**, not in the product price.

## 1. Walk-in buys paracetamol — cash and change

1. The cashier signs in with name and six-digit PIN; `F1` opens Sell.
2. Search "paracetamol". Tap the tile for one loose tablet, tap the small **×N**
   badge for a sealed box, then tap the tile once more for a second tablet.
   The same product merges into one cart line; scanning the two barcodes does
   the same thing.
3. Cart total: 2,800 + 60 = 2,860, with a note that cash rounds to **2,900**.
4. `Ctrl+Enter` (or **Pay**) → type cash received `3,000` → **Complete sale**.
5. The sale, payment and 102 tablets of stock (100 for the box) are written in
   one go; the change row shows **100**.

## 2. Scan from the Android companion phone

1. Install `zedko-companion-<version>.apk` from the same release page on an
   Android phone. The phone and the till must be on the **same Wi-Fi**.
2. On the till: **Settings → Scanner → Turn on**. The status turns green and
   names port `47831`. The listener is off until you turn it on.
3. On the phone, open **Zedko Companion** and point its camera at the QR code in
   Settings → Scanner, or type the **Address**, **Port** and **Code** shown
   underneath. The code is ten characters; case, dashes and spaces are ignored.
4. On the phone's Sell screen, scan a barcode. It arrives in the till's cart
   exactly like a USB keyboard scanner. Choose **Sell** to add it to the cart,
   or **Add** to open the new-product form with the barcode filled in — **Add**
   needs a manager or the owner.
5. If the till is down or the LAN is off, the phone keeps selling into its own
   queue and syncs when the till returns. Only single-cash-tender sales sync
   automatically; mobile-money and credit sales stay on the Queue screen for
   confirmation on the till.
6. On Linux, if the phone cannot reach the till, use **Allow port** in Settings →
   Scanner (the till runs `pkexec firewall-cmd` or `pkexec ufw` after the OS asks
   for the administrator password). On Windows there is no **Allow port**
   control: Windows prompts on first listen, so allow `zedko-pos.exe` through
   **Windows Defender Firewall → Allow an app → Private networks** if that
   prompt was dismissed. Do **not** port-forward the listener or put the till on
   an untrusted network. Scans are ignored while the till is locked or a dialog
   is open, and anyone who can see the pairing screen can pair a phone.

**Unknown barcode:** scanning a code with no product opens the "No product
matches" path on the till → **Add product** with the barcode prefilled. Set the
name, price and category, turn on stock tracking with an opening count, and
save; the item lands in the cart. A cashier needs a manager's one-minute
approval to open the product form.

## 3. Date-sensitive medicine — oldest first, then waste

1. Edit Amoxicillin → **Expiry** → tick **Goes off — date every delivery**.
   *Shelf life (days)* is only a reminder on the receive form; the printed date
   wins.
2. **Restock → New list → Add low stock**, then receive with the expiry from the
   pack (`2026-12-31`). Two different dates on one delivery are two lines with
   their own quantities and dates; the date is required at receive, not at
   planning.
3. **Catalog → Stock: Expiring** narrows to products inside the 30-day warning
   window; the row badge names the nearest date. Sales consume the **earliest
   date first**, so the badge moves on by itself.
4. When a batch expires: **Products → Expiring stock → Pull to waste**. That
   writes one dated waste movement for what is left on that date; later
   deliveries stay on the shelf. Sales are flagged, not refused, for out-of-date
   stock — the cashier decides.

## 4. A clinic buyer wants wholesale prices

1. In Sell, switch the cart's **Retail / Wholesale** control to **Wholesale**.
2. Loose units price from each product's **Wholesale price** from the first
   unit; a sealed pack still uses its pack price (Paracetamol box stays at
   2,800). A product with no wholesale price stays at shelf price.
3. A regular's discount rate is not added on top of wholesale prices. Switch
   back to **Retail** for the next walk-in — the mode belongs to the cart.

## 5. A regular buys on credit, pays later

1. **Shop (`F3`) → Regulars → New regular** e.g. "Kiswa Clinic" with a **Credit
   limit** (500,000; `0` means none).
2. In the sale, attach that customer, build the cart, `Ctrl+Enter`, tick **Sold
   on credit**, choose terms **Net 15**, then complete (part cash is allowed).
   The till refuses a sale that would breach the limit. The receipt carries a
   marked **CREDIT SALE** block with the due date and invoice number (the
   receipt number).
3. Later, with that customer selected in Sell, open **Settle credit sale**, pick
   the outstanding sale and record the payment — partial or full. **Regulars**
   shows who owes and what is late.

## 6. Restock list, then a shelf-count disagreement

1. **Shop (`F3`) → Restock → New list**, name the supplier if there is one, add
   a note, press **Add low stock**, adjust quantities, then **Save list** as
   **Planned**. Saving keeps the plan; it does not move stock.
2. At the market, buy what is available. On return, open the plan: set the
   quantity that actually arrived (unavailable lines = 0) and enter the **unit
   cost** — choose *Per pack* when a pack holds several. Press **Receive stock**
   twice to confirm. Each line writes one stock movement; the cost becomes the
   product's last known cost for margin reporting.
3. If the shelf says 37 but the till says 41: click the stock count on the
   product row (or **More actions → Stock history**) and record **Counted = 37**.
   The till writes the signed difference.
4. Use **Damage / Spoilage / Loss** for write-offs, with a reason and note. Every
   movement appears in the product's **History** and in **All stock history**.
   Sales never fail because stock ran out — the count just goes negative.

## Limits of this build

- **Prescription** is a category label only; the app does not capture
  prescriptions.
- Expiry dates are advisory: no sale is refused for out-of-date stock.
- Payments are treated as cash in the user guide; non-cash tenders can be
  recorded with a reference but are not processed.
- One till, one database file — there is no sync between desktop terminals.
  The companion phone queues sales locally and syncs to its till.
