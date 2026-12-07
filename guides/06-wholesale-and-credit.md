# 06 — Wholesale buyer and credit

**Goal:** show the same till handling a walk-in, a negotiated clinic price, a
sale on credit, and the later payment — with who owes what always visible.

**Start from:** guide 05 — five products with stock and a regular catalogue.
Sign in as `Sam`.

## Steps

1. `F3` → Shop → **Regulars → New regular**. Name it `Kiswa Clinic`, set
   **Credit limit (0 = none)** to `500000`, save. A name is the only required
   field.
2. `F1` → Sell. Attach `Kiswa Clinic` to the cart in the customer picker, then
   set the cart's **Retail / Wholesale** switch to **Wholesale**.
3. Add **10 Vitamin C** tablets. Point at the line: each is **150**, not the
   shelf price of 200. The wholesale price applies from the first unit — there
   are no quantity-break ladders in this build. A sealed pack still uses its
   pack price, and a regular's discount rate is not added on top of wholesale.
4. `Ctrl+Enter` → tick **Sold on credit** → choose terms **Net 15** →
   **Complete sale**. A credit sale can go out with no cash at all, or with a
   part payment. Open the receipt: it carries a marked **CREDIT SALE** block
   with the due date and the invoice number (the receipt number).
5. Try to imagine a sale over the limit: the till refuses it at the write, not
   just in the UI. No need to create a fake sale.
6. `F3` → **Regulars** → `Kiswa Clinic`: the outstanding balance is listed, and
   would be marked late after its terms. Say: "This is money owed to the shop,
   tracked by person, not a separate spreadsheet."
7. Back in Sell with that customer selected, open **Settle credit sale**. Pick
   the outstanding sale and record **1,000** cash. The balance drops by 1,000;
   the payment is another row against the same sale, so the balance always
   matches money actually received.

## Say at this point

"One till, three kinds of buyer: walk-in retail, negotiated wholesale, and a
regular who pays later. The receipt, the drawer and the balance all come from
the same sale record."

## Check

- Regulars shows `Kiswa Clinic` with a remaining balance of 500.
- The sale's receipt shows the credit block and Net 15 date.
- Vitamin C stock fell by 10 units.

## Fallback

If the credit checkbox is disabled, no customer is attached to the cart — pick
the regular first. If the amount seems wrong, check the cart is still in
**Wholesale** mode; switching back to Retail re-prices the lines.

## Snapshot

Save as `~/zedko-demo-state/06-credit/`.

**Next:** [07-restock-and-close.md](07-restock-and-close.md)
