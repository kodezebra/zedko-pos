# Live demo run sheet

One page to keep open while presenting (25–30 minutes). Uses the five pharmacy
products from [README.md](README.md). Full steps and fallbacks are in the
numbered guides linked at each heading. Start from a clean till — see
[00-demo-prep.md](00-demo-prep.md).

**Talk track throughout:** "Everything lives on this computer. No account, no
cloud. The till keeps selling if the internet is down."

## 1. First run — [01](01-first-run.md)

- Launch → **Set up this till** → owner `Amina`, password `shopdemo123`, confirm.
- Write down the one-time **recovery code** (shown once). Say: "This is the only
  way back in if the password is lost."
- Currency **UGX** → Business type **Pharmacy** → **Apply suggested categories**.
- Settings → Terminal → shop name `Amina Pharmacy` → **Save**.
- Settings → Staff → add manager `Joy` and cashier `Sam`; write down each
  generated six-digit PIN. Say: "PINs are shown once; only a hash is kept."

## 2. Products — [02](02-catalogue.md)

- `F3` → **New product** for the five pharmacy rows. Set selling prices.
- On each: **Track stock**, opening counts 200 / 60 / 100 / 60 / 24, warning
  lines at the same numbers, **Keep in stock** 1,000 / 240 / 400 / 300 / 72.
- Paracetamol: pack 100 @ 2,800, wholesale 25. Vitamin C: pack 60 @ 11,000,
  wholesale 150. Amoxicillin: **Goes off — date every delivery**.
- Say: "Stock is a ledger; nothing is edited directly."

## 3. Walk-in sale — [03](03-walk-in-sale.md)

- Sign in as `Sam`. `F1` → search "paracetamol". Tap tile once, tap **×N** for a
  box, tap tile again.
- Total 2,860 → "Rounds to **2,900** in cash" → `Ctrl+Enter` → cash `3,000` →
  **Complete sale**. Change **100**. Stock falls by 102 tablets.
- Open the receipt: Transactions (`F2`) → sale → **Preview PDF** (or **Print
  A4**). Say: "Exact money, and the books match the drawer."

## 4. Phone scanner — [04](04-companion-scan.md)

- Settings → Scanner → **Turn on** (port 47831). Phone on the same Wi-Fi opens
  **Zedko Companion** and scans the QR, or types Address / Port / Code.
- Phone scans an ORS barcode → **Sell** → item appears in the till cart.
- Scan an unknown code → **Add** → manager `Joy` approves on the spot (one
  minute) → new product form opens with the barcode filled in.
- Say: "A scan lands in the same cart as a USB scanner. The phone can also queue
  sales when the till is down." If the phone cannot connect, type the barcode
  into Sell instead.

## 5. Dated medicine — [05](05-expiry-and-waste.md)

- `F3` → **Restock → New list → Add low stock** → open Amoxicillin → receive two
  lines with expiry dates 10 and 40 days from today, unit cost per pack.
  **Receive stock** twice.
- **Stock: Expiring** shows the nearer batch; a sale takes that date first.
- Products → **Expiring stock** → **Pull to waste** on the near batch: one dated
  waste movement, later batch stays. Say: "Oldest out first; nothing is silently
  thrown away."

## 6. Wholesale and credit — [06](06-wholesale-and-credit.md)

- Shop (`F3`) → **Regulars → New regular** `Kiswa Clinic`, **Credit limit**
  500,000.
- Sell → attach customer → cart switch **Wholesale** → 10 Vitamin C at 150
  (not 200) → `Ctrl+Enter` → **Sold on credit**, terms **Net 15** → complete.
- Regulars shows what is owed. With that customer selected: **Settle credit
  sale** → record 1,000 cash. Balance drops. Say: "Same till, retail and clinic
  pricing, and who owes what."

## 7. Restock and close — [07](07-restock-and-close.md)

- Restock → **Add low stock** → receive with a unit cost (choose *per pack*
  where relevant) → **Receive stock** twice. Stock returns; cost feeds margin.
- Click the Paracetamol count → **Counted** = shelf number → signed difference
  recorded in **History**. Add a **Spoilage** write-off if you want to show the
  reasons.
- `F2` → **Trends**, range **Last 7 days** → KPI cards, **By person** →
  Transactions → **Export** → Settings → Terminal → **Back up now** → `Ctrl+L`.
- Close: "Local only. One file. Backed up and locked."

## Reset before the next client

Close the app. Linux: delete `~/.local/share/pos`, `~/.config/pos` and
`~/.cache/pos`. Windows (PowerShell):

```powershell
Stop-Process -Name zedko-pos -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$env:APPDATA\pos", "$env:LOCALAPPDATA\pos" -ErrorAction SilentlyContinue
```

Then start at step 1. To jump to a later chapter, restore the matching snapshot
from [00-demo-prep.md](00-demo-prep.md).
