# 01 — First run

**Goal:** show that a shop can set itself up in a few minutes, with no online
account, and that every person who touches the till is known by name.

**Start from:** guide 00 — clean data, app installed.

## Steps

1. Launch the app. The first screen is the lock screen in **Set up this till**
   mode, not the sign-in list.
2. Create the owner: name `Amina`, password `shopdemo123`, enter it again,
   **Create the owner**. Say: "Length beats symbol rules — twelve characters is
   plenty."
3. The till shows a one-time **26-character recovery code**. Write it down on
   the demo sheet and press **I have written it down**. Say: "This works once.
   Keep it away from the till."
4. Choose currency **UGX**. Point out the caption: cash rounds to the nearest
   100. Say: "The currency locks after the first sale — old totals are never
   re-priced."
5. In **Settings → Terminal**, set **Business type = Pharmacy**, press **Apply
   suggested categories**, then set the shop name `Amina Pharmacy` and **Save**.
   The name is what prints on receipts.
6. **Settings → Staff → Add a person** twice: `Joy` as **Manager**, `Sam` as
   **Cashier**. The till generates a six-digit PIN for each and shows it once —
   write both down before leaving the page.
7. Sign in as the cashier `Sam` with the PIN, look at the status bar (name,
   role, version, "local only"), then leave the till signed in as `Sam` for the
   next guide. An owner who also works the counter should have a second staff
   record — mention that without changing it now.

## Say at this point

"Three roles: cashier, manager, owner. A cashier can sell and lock; everything
else asks for a one-minute approval. Nobody shares a password."

## Check

- Settings → Staff lists Amina, Joy and Sam.
- Catalog → **New product** → **Pick…** beside Category lists pharmacy seeds.
- Status bar shows the signed-in name and role.

## Fallback

If the recovery code is lost during rehearsal, delete the demo data and start
again. Linux: close the app, then `rm -rf ~/.local/share/pos ~/.config/pos`.
Windows: `Stop-Process -Name zedko-pos -ErrorAction SilentlyContinue`, then
`Remove-Item -Recurse -Force "$env:APPDATA\pos"`.

## Snapshot

With the app closed, save this stage as `~/zedko-demo-state/01-setup/`.

**Next:** [02-catalogue.md](02-catalogue.md)
