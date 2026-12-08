# 04 — Companion phone scanning

**Goal:** show that a phone on the shop Wi-Fi can scan straight into the till,
and that a till stays usable when the network or the main computer is down.

**Start from:** guide 03 — paired phone ready (guide 00), five products with
stock. Sign in as `Sam`; have `Joy` nearby for an approval.

## Steps

1. On the till: **Settings → Scanner → Turn on**. The status turns green and
   reads "Listening on port **47831**". The listener is off until this switch is
   pressed.
2. On the phone (same Wi-Fi), open **Zedko Companion**. Point the camera at the
   QR code in Settings → Scanner, or type the **Address**, **Port** and
   **Code** shown underneath — ten characters, upper or lower case, dashes
   optional.
3. In the phone's **Sell** screen, scan the ORS barcode (`6002000000002`).
   Choose **Sell** on the phone. The item appears in the till cart exactly as a
   USB keyboard scanner would add it. Complete the sale: **500** due, cash
   **500**, **Complete sale**. ORS stock drops from 100 to 99.
4. Scan an unknown barcode, e.g. `6009999999999`, and choose **Add**. The till
   opens the "No product matches" path with the barcode prefilled. A cashier
   cannot open the product form alone, so the till asks for approval: `Joy`
   approves on the spot for one minute (no logging out, no PIN handed over).
5. Name the new product, set a price and save. It is now in the catalogue with
   the barcode attached.
6. Show the **Queue** idea without inventing a sale: if the till or LAN is down,
   the phone keeps selling into its own local queue and syncs when the till
   returns. Only single-cash-tender sales sync automatically; mobile-money and
   credit sales stay on the Queue screen for confirmation on the main till.

## Say at this point

"The phone is a scanner, not another account. It needs the pairing code, works
only on the shop network, and scans are ignored while the till is locked or a
dialog is open. Anyone who can see the QR can pair a phone — treat that screen
as a secret."

## Check

- Companion shows a green paired status; the till's status strip names the
  listener port.
- ORS stock is 99 and one more sale is in Transactions.
- The new product exists with the scanned barcode.

## Fallback

No phone available? Type `6002000000002` into Sell's search field on the till
and press Enter. On Linux, if the phone cannot reach the till, use **Allow port**
in Settings → Scanner (the OS asks for the administrator password before the
firewall rule is added). On Windows there is no **Allow port** control: Windows
prompts on the first listen, so allow `zedko-pos.exe` through **Windows Defender
Firewall → Allow an app → Private networks** if that prompt was dismissed. Never
port-forward the listener.

## Snapshot

Save as `~/zedko-demo-state/04-phone/`.

**Next:** [05-expiry-and-waste.md](05-expiry-and-waste.md)
