# Demo guides

An ordered runbook for a client demo of Zedko POS. Pick **one** business type
for the running demo; the numbered guides use the pharmacy set. Everything is
local to the computer — no account, no cloud.

## Run order

| Guide | What it shows |
|---|---|
| [DEMO.md](DEMO.md) | One-page live run sheet — keep this open while presenting |
| [00-demo-prep.md](00-demo-prep.md) | Clean data, accounts, license, phone, snapshots |
| [01-first-run.md](01-first-run.md) | Owner, recovery code, currency, shop, staff |
| [02-catalogue.md](02-catalogue.md) | Five products with prices, packs and stock |
| [03-walk-in-sale.md](03-walk-in-sale.md) | Cash sale, rounding, change, receipt, stock drop |
| [04-companion-scan.md](04-companion-scan.md) | Pair phone, scan to cart, unknown barcode |
| [05-expiry-and-waste.md](05-expiry-and-waste.md) | Dated delivery, oldest first, pull to waste |
| [06-wholesale-and-credit.md](06-wholesale-and-credit.md) | Clinic buyer, credit limit, settle later |
| [07-restock-and-close.md](07-restock-and-close.md) | Low-stock list, receiving, count fix, close |
| [pharmacy-starter.md](pharmacy-starter.md) | Deeper pharmacy reference (packs, wholesale, expiry) |

Each numbered guide has: goal, start state, numbered steps, what to say, the
end state to check, a fallback, and the next guide.

## Demo products

Five per business type. Prices are illustrative UGX — replace them with your
own. Add them with **Catalog (`F3`) → New product**, or paste the columns
`name,category,price,barcode` into a spreadsheet and use **Import / Export ▾ →
Import from CSV…** (no CSV file is shipped with these guides).

### Grocery — business type: Supermarket

| Product | Category | Price |
|---|---|---|
| Maize flour 2 kg | Pantry Staples | 8,000 |
| Fresh milk 1 L | Dairy & Eggs | 3,500 |
| Bread 400 g | Bakery | 2,500 |
| Cooking oil 1 L | Pantry Staples | 9,000 |
| Laundry soap 1 kg | Cleaning & Household | 6,000 |

### Pharmacy — business type: Pharmacy

| Product | Category | Price |
|---|---|---|
| Paracetamol 500 mg | Pain Relief | 30 |
| ORS sachet | Digestive Health | 500 |
| Vitamin C 1 g | Vitamins & Supplements | 200 |
| Amoxicillin 500 mg | Prescription | 150 |
| Hand sanitiser 100 ml | Personal Care | 2,000 |

### Electronics — business type: other

There is no seed category list for electronics; type these categories in the
product form.

| Product | Category | Price |
|---|---|---|
| Phone charger USB-C | Accessories | 15,000 |
| Bluetooth speaker | Audio | 65,000 |
| Power bank 10,000 mAh | Power | 45,000 |
| HDMI cable 2 m | Accessories | 12,000 |
| Wireless mouse | Computing | 28,000 |

## Where the till keeps its data

| | Linux | Windows |
|---|---|---|
| Database, backups, logs | `~/.local/share/pos/` | `%APPDATA%\pos\data\` |
| Settings and preferences | `~/.config/pos/` | `%APPDATA%\pos\config\` |
| Cache | `~/.cache/pos/` | `%LOCALAPPDATA%\pos\cache\` |

The live database is `pos.db` in the first row's folder; backups are in
`backups/` beside it and the log is `logs/pos.log`. Uninstalling the Windows app
(Settings → Apps → Zedko POS → Uninstall, or
`%ProgramFiles%\Zedko POS\unins000.exe`) removes only the program — the data
folder stays.

## Reset between runs

Never demo on a real shop's database. Close the app and delete the three Linux
folders above, or on Windows in PowerShell:

```powershell
Stop-Process -Name zedko-pos -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$env:APPDATA\pos", "$env:LOCALAPPDATA\pos" -ErrorAction SilentlyContinue
```

Then start at guide 00. Guide 00 also explains how to save and restore a
snapshot so you can jump to a later chapter without replaying everything.
