# 07 — Restock, count correction and close

**Goal:** show the loop from "stock is low" to "goods are on the shelf", then a
manager's close of day with an export and a backup.

**Start from:** guide 06 — the shop has traded, credit is partly settled. Sign
in as `Joy` (manager) for the close.

## Steps

1. `F3` → **Restock → New list**. Name the supplier, add a note like "Saturday
   market", then **Add low stock**. The till fills the list from each product's
   warning line, counting what is on the shelf and what is already planned.
2. Adjust the plan: set one line the shop did not find to **0** — it stays on
   the record as "not bought". Leave a cost empty if you do not know it yet.
   **Save list** keeps the plan and reads it back as **Planned**. Say: "A plan is
   allowed to be wrong; only what comes back becomes stock."
3. Open the planned restock list. Set each quantity to what actually arrived
   and enter a **unit cost**; choose **Per pack** where a pack holds several
   units. The selling price and margin appear as you type. Press **Receive stock**
   twice — the second press is **Confirm receive stock** — because
   receiving cannot be undone. Say: "Save list keeps the plan. Receive stock
   puts the goods on the shelf."
4. Show the result: Catalog counts went up, and each line appears once in the
   product's **History** and in **All stock history**. The cost is now the
   product's last known cost, so margins on later sales have something to work
   with.
5. Create a small discrepancy: click the **Paracetamol count**, choose
   **Counted**, and enter the current count minus **2**. The till records a
   signed adjustment of −2 — it never asks you to type an absolute stock
   number directly. Optionally add a **Spoilage** movement with a reason and a
   note to show the write-off list.
6. `F2` → **Trends**, range **Last 7 days**. Read the KPI cards (takings, sales,
   average basket, margin), the **By person** table and **Top items**. Compare
   Top items with the **Low stock** filter in Catalog.
7. `F2` → **Transactions → Export** to a folder, then **Settings → Terminal →
   Back up now**. Show the newest copies (ten kept):
   `~/.local/share/pos/backups` on Linux, `%APPDATA%\pos\data\backups` on
   Windows.
8. `Ctrl+L`. The cart survives; whoever opens the till next signs in cleanly.
   The app can simply be quit — nothing unsaved is at risk except a live cart.

## Say at this point

"Morning: check warnings and backups. During the day: sell. Close: read the
numbers, export the sales, back up the single file, lock the till. No internet
is needed at any point."

## Check

- The restock list reads **Received**, not Planned, and stock rose once per line.
- Count correction and any write-off appear in History with a person and date.
- Trends shows the day's takings; a backup file and a sales export exist.
- Status bar shows a locked till.

## Fallback

If a line cannot be received because a product is not tracked, turn on
**Track stock** first and enter an opening count, then receive it. If the
export folder cannot be opened, use the till's own picker — it always works.

## Reset for the next client

Close the app and delete its data: on Linux `~/.local/share/pos`, `~/.config/pos`
and `~/.cache/pos`; on Windows `%APPDATA%\pos` and `%LOCALAPPDATA%\pos` (see the
PowerShell commands in [00-demo-prep.md](00-demo-prep.md)). Then start at guide
00. To revisit a chapter, restore its snapshot from guide 00 instead.

**Next:** end of demo. Return to [DEMO.md](DEMO.md) for a fast second run, or
[README.md](README.md) for the product tables.
