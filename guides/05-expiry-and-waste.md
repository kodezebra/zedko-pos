# 05 — Dated medicine and waste

**Goal:** show how a pharmacy receives dated stock, sells the oldest batch
first, and removes an expired batch without losing the rest of the delivery.

**Start from:** guide 04 — Amoxicillin is marked *Goes off — date every
delivery*, its count is 60, and all products sit at their warning lines.

## Steps

1. `F3` → **Restock → New list**. Name a supplier if you like (e.g. `Kampala
   Medical Supplies`), add a note, press **Add low stock** — all five products
   appear because each is at its warning line.
2. Keep only Amoxicillin. Set the quantity to **1** box and the unit cost to
   **2,000**, choose **Per pack** because a box holds 20 capsules, and type the
   expiry date 10 days from today (e.g. `2026-12-17`). Press **Receive stock**,
   then **Confirm receive stock**. A date in the past is accepted but flagged;
   never blocked.
3. One product has one line per restock list, so make a **New list** for the
   second batch: add Amoxicillin from the search, set **1** box at **2,000**
   with expiry 40 days from today (e.g. `2027-01-16`), then press **Receive stock**
   twice. Each list writes one movement; Amoxicillin's count rises from 60 to
   100 capsules (20 on each list = 40, plus the original 60).
4. `F3` → Catalog → **Stock: Expiring** (sidebar). The near batch appears
   inside the 30-day warning window; the 40-day batch does not. The row badge
   names the soonest date.
5. `F1` → Sell → sell **5** Amoxicillin capsules at 150 (= 750; cash 800,
   change 50 if you want to show rounding again). The sale takes the **10-day
   batch first**, so that date's remaining count falls from 20 to 15 while the
   40-day batch is untouched.
6. `F3` → Catalog → **Products → Expiring stock** card → **Pull to waste** on
   the near batch. The till writes one dated waste movement for the 15 capsules
   left on that date; the later delivery stays on the shelf.
7. Open Amoxicillin's **History** to show the receive lines, the sale and the
   waste movement, each with a reason, person and signed delta. **All stock
   history** can be filtered by reason — useful for "how much did we lose to
   spoilage?"

## Say at this point

"The date lives on the movement, not in a spreadsheet. Sales take the oldest
date first, so the badge moves by itself. Pull to waste never throws away a
later delivery. An out-of-date pack is flagged, not blocked — the cashier
decides."

## Check

- Two dated receive lines in History, one dated waste line, one sale.
- **Expiring** still shows the 40-day batch only.
- Amoxicillin count reflects 60 + 40 − 5 − 15 = 80.

## Fallback

If a date is rejected, use the `YYYY-MM-DD` form. If a printer is involved,
none is needed here — everything is on screen.

## Snapshot

Save as `~/zedko-demo-state/05-expiry/`.

**Next:** [06-wholesale-and-credit.md](06-wholesale-and-credit.md)
