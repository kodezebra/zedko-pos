//! Purchases: what the shop means to buy, and what came back.
//!
//! A purchase is a list, not a stock movement. Nothing on the shelf changes
//! until the trip is received, so a list can be made at home, adjusted at the
//! market, or abandoned without leaving a trace in the ledger.

use super::*;
// ---------------------------------------------------------------------------
// Purchases
// ---------------------------------------------------------------------------

/// Restocking trips: what the shop means to buy, and what came back.
///
/// A list is not a stock movement. Nothing on the shelf changes until the trip
/// is received, so a list can be made at home, adjusted at the market, or
/// abandoned without leaving a trace in the ledger. Planning and counting in are
/// the same page: the quantity column is the count sheet.
pub(super) struct Purchases;

/// The name of the trip on screen: its supplier, or what kind of trip it is.
pub(super) fn purchase_title(state: &State) -> String {
    if let Some(draft) = &state.purchase_editor {
        if let Some(supplier) = draft
            .supplier_id
            .as_deref()
            .and_then(|id| state.suppliers.iter().find(|supplier| supplier.id == id))
        {
            return supplier.name.clone();
        }
        return if draft.id.is_none() {
            "New list".to_owned()
        } else {
            "Restock list".to_owned()
        };
    }
    if let Some(detail) = &state.purchase_view {
        return detail
            .purchase
            .supplier
            .clone()
            .unwrap_or_else(|| "Restock list".to_owned());
    }
    "Restock".to_owned()
}

/// The primary action names its outcome, not the status it leaves behind:
/// saving a plan leaves the shelf alone, receiving writes to it. The armed
/// press keeps the verb so both presses read as one act.
pub(super) fn receive_label(draft: Option<&state::PurchaseDraft>) -> &'static str {
    if draft.is_some_and(|draft| draft.confirm_receive) {
        actions::labels::CONFIRM_RECEIVE_STOCK
    } else {
        actions::labels::RECEIVE_STOCK
    }
}

pub(super) fn purchase_header(ui: &mut egui::Ui) {
    components::table_header(ui, "Restock list");
    components::divider(ui);
}

/// Money still due: red while it is owed, muted once the trip is paid up.
fn owed_caption(ui: &mut egui::Ui, text: impl Into<String>, owed: bool) {
    let text = egui::RichText::new(text).size(TYPE.small);
    let text = if owed {
        text.color(egui::Color32::from(theme::current(ui.ctx()).danger))
    } else {
        text
    };
    ui.label(text);
}

/// One trip: what it is and where it stands, with the one action at the edge.
pub(super) fn purchase_row(
    ui: &mut egui::Ui,
    purchase: &Purchase,
    currency: money::Currency,
    owed_minor: i64,
) -> Option<i64> {
    let palette = theme::current(ui.ctx());
    let mut open = false;
    let title = purchase
        .supplier
        .clone()
        .unwrap_or_else(|| "Restock list".to_owned());

    ui.horizontal(|ui| {
        ui.set_min_height(52.0);
        ui.vertical(|ui| {
            ui.label(components::semibold(&title).size(TYPE.body));
            let detail = match purchase.status {
                PurchaseStatus::Planned => format!(
                    "{} · {} · {}",
                    purchase.status.label(),
                    purchase.created_at,
                    purchase.count_label()
                ),
                PurchaseStatus::Received => {
                    let when = purchase.received_at.as_deref().unwrap_or("Received");
                    format!(
                        "{} · {when} · {}",
                        purchase.status.label(),
                        purchase.count_label()
                    )
                }
            };
            components::caption(ui, &detail);
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let response = match purchase.status {
                PurchaseStatus::Planned => actions::primary_compact(ui, "Open"),
                PurchaseStatus::Received => actions::toolbar_compact(ui, "View"),
            };
            if response.clicked() {
                open = true;
            }

            if let Some(cost) = purchase.cost_minor {
                // A list's total is a guess, a received trip's is what was
                // actually paid, so only the guess wears the tilde.
                let money = Money::new(cost, currency).format();
                let shown = match purchase.status {
                    PurchaseStatus::Planned => format!("~{money}"),
                    PurchaseStatus::Received => money,
                };
                components::caption(ui, &shown);
            }
            if owed_minor > 0 && purchase.status == PurchaseStatus::Received {
                owed_caption(
                    ui,
                    format!("owes {}", Money::new(owed_minor, currency).format()),
                    true,
                );
            }
            let color = if purchase.status == PurchaseStatus::Received {
                palette.success
            } else {
                palette.text_muted
            };
            components::badge(ui, purchase.status.label(), color);
        });
    });
    components::divider(ui);

    if open { Some(purchase.id) } else { None }
}

/// Whether a purchase passes the search box. Supplier and note are what a
/// person remembers about a trip; the product list is on the page itself.
pub(super) fn purchase_matches(purchase: &Purchase, needle: &str) -> bool {
    needle.is_empty()
        || purchase
            .supplier
            .as_deref()
            .is_some_and(|supplier| supplier.to_lowercase().contains(needle))
        || purchase
            .note
            .as_deref()
            .is_some_and(|note| note.to_lowercase().contains(needle))
}

pub(super) fn visible_purchases(purchases: &[Purchase], needle: &str, filter: usize) -> Vec<usize> {
    purchases
        .iter()
        .enumerate()
        .filter(|(_, purchase)| {
            let passes = match filter {
                1 => purchase.status == PurchaseStatus::Planned,
                2 => purchase.status == PurchaseStatus::Received,
                _ => true,
            };
            passes && purchase_matches(purchase, needle)
        })
        .map(|(index, _)| index)
        .collect()
}

/// How many products the picker shows before asking the user to search.
const PICKER_LIMIT: usize = 6;

/// The picker owns a pane beside the list, so adding a line never pushes it
/// down. The share and floors follow the till's cart: wide enough to read a
/// product row, narrow enough to leave the cost/qty fields a real width.
const PICKER_PANE_SHARE: f32 = 0.34;
const PICKER_PANE_MIN: f32 = 300.0;
const PICKER_PANE_MAX: f32 = 400.0;
const LINES_PANE_MIN: f32 = 380.0;
/// The count, cost, pack and trash controls own a fixed slice of a line row.
/// Without a width of their own they measure as wide as the row and squeeze
/// the product name down to an ellipsis.
const LINE_FIELDS_WIDTH: f32 = 360.0;

/// The read-only lists a purchase form is built from, assembled once per frame.
///
/// The supplier dropdown, the product picker and the expiry hints all ask the
/// same questions of `state`. Doing that work inside the draw closure made a
/// click add a line from a list assembled a few lines earlier in the same
/// frame; this snapshot keeps every part of the form reading one answer.
pub(super) struct PurchaseDerived {
    suppliers: Vec<(String, String)>,
    saved_supplier: Option<String>,
    candidates: Vec<StockItem>,
    perishable: Vec<i64>,
    already: Vec<i64>,
    low_to_add: Vec<i64>,
}

impl PurchaseDerived {
    pub(super) fn suppliers(&self) -> &[(String, String)] {
        &self.suppliers
    }

    pub(super) fn saved_supplier(&self) -> Option<&str> {
        self.saved_supplier.as_deref()
    }

    pub(super) fn candidates(&self) -> &[StockItem] {
        &self.candidates
    }

    pub(super) fn perishable(&self) -> &[i64] {
        &self.perishable
    }

    /// The picker matches follow the live search box, so they are filtered when
    /// the box is drawn rather than when the snapshot is taken. With an empty
    /// box, products not yet on the list come first; search keeps source order
    /// so a typed match reads the same way every time.
    pub(super) fn matches(&self, search: &str) -> Vec<StockItem> {
        let needle = search.trim().to_lowercase();
        let mut matches: Vec<_> = self
            .candidates
            .iter()
            .filter(|item| {
                needle.is_empty()
                    || item.name.to_lowercase().contains(&needle)
                    || item.category.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();
        if needle.is_empty() {
            // Stable sort: alphabetical order survives inside each group.
            matches.sort_by_key(|item| self.already.contains(&item.product_id));
        }
        matches
    }

    pub(super) fn already_on_list(&self, product_id: i64) -> bool {
        self.already.contains(&product_id)
    }

    /// Whether `Add low stock` would add anything to this list. A product that
    /// is low but already here is not a reason to show the action.
    pub(super) fn has_low_stock_to_add(&self) -> bool {
        !self.low_to_add.is_empty()
    }
}

/// The action on a picker row. A product already on the list has no second
/// Add: the till keeps one line per product, so the row says what happened.
pub(super) fn product_picker_action(already_on_list: bool) -> &'static str {
    if already_on_list { "Added" } else { "Add" }
}

pub(super) fn derive_purchase(state: &State) -> PurchaseDerived {
    derive_purchase_from(
        &state.suppliers,
        &state.stock,
        state.purchase_editor.as_ref(),
    )
}

pub(super) fn derive_purchase_from(
    suppliers: &[Supplier],
    stock: &[StockItem],
    draft: Option<&state::PurchaseDraft>,
) -> PurchaseDerived {
    let active = suppliers
        .iter()
        .filter(|supplier| !supplier.archived)
        .map(|supplier| (supplier.id.clone(), supplier.name.clone()))
        .collect();
    // An old list can point at a supplier that has since been archived. Keep
    // showing that name rather than silently rewriting the trip to "none".
    let saved_supplier = draft
        .and_then(|draft| draft.supplier_id.as_deref())
        .and_then(|id| suppliers.iter().find(|supplier| supplier.id == id))
        .map(|supplier| supplier.name.clone());
    // Keep the whole stock item: the picker draws the same stock pill and
    // tooltip the Catalog page draws for a product, not a name/category tuple.
    let candidates = stock.to_vec();
    // Which lines ask for a date. A product that keeps is not dated; a
    // perishable delivery must be, and the field says so.
    let perishable = stock
        .iter()
        .filter(|item| item.perishable)
        .map(|item| item.product_id)
        .collect();
    let already: Vec<i64> = draft
        .map(|draft| draft.lines.iter().map(|line| line.product_id).collect())
        .unwrap_or_default();
    let low_to_add = stock
        .iter()
        .filter(|item| item.needs_restock() && !already.contains(&item.product_id))
        .map(|item| item.product_id)
        .collect();

    PurchaseDerived {
        suppliers: active,
        saved_supplier,
        candidates,
        perishable,
        already,
        low_to_add,
    }
}

/// Plan a trip: choose a supplier if there is one, list what to buy, and put
/// an expected price beside each line so the total is known before leaving.
///
/// The same page counts the goods in. A quantity is a number of units, and the
/// trip is over when it is marked received, so there is no second screen to
/// learn at the market with one hand full.
pub(super) fn purchase_page(ui: &mut egui::Ui, state: &mut State) {
    let currency = state.currency;
    // The lists a trip is built from do not change while its form is open.
    // Assemble them once, before the draft is borrowed mutably; the picker's
    // matches still follow the live search box, but read this one snapshot.
    let derived = derive_purchase(state);
    // The margin, the meaning of the cost cell and the pack-size guard all
    // belong beside the line while the price is being decided. Computed before
    // the draft is borrowed mutably.
    let help: Vec<LineHelp> = state
        .purchase_editor
        .as_ref()
        .map(|draft| {
            draft
                .lines
                .iter()
                .map(|line| {
                    let cost = money::Money::parse(line.cost.trim(), currency)
                        .ok()
                        .filter(|money| money.minor() > 0)
                        .map(|money| money.minor());
                    let pack_size = line.pack_size.trim().parse::<i64>().unwrap_or(1).max(1);
                    let product = state
                        .products
                        .iter()
                        .find(|item| item.id == line.product_id);
                    let stock = state
                        .stock
                        .iter()
                        .find(|item| item.product_id == line.product_id);
                    LineHelp {
                        margin: line_margin(product, cost, pack_size),
                        per_unit: per_unit_cost(line, product, cost, currency),
                        cost_hover: cost_explanation(line, product, cost, currency),
                        count: count_explanation(line, product),
                        mixup: cost_mixup_hint(line, stock, cost, currency),
                        suggestion: stock.and_then(suggested_note),
                        product_pack_size: product.map(|item| item.pack_size).unwrap_or(1),
                        unit_label: product
                            .map(|item| item.unit_label.clone())
                            .unwrap_or_else(|| "unit".to_owned()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    // The column names follow the list, not one line: a list buying packs is a
    // list of packs even where a single line has been changed back to loose.
    let any_pack = state.purchase_editor.as_ref().is_some_and(|draft| {
        draft
            .lines
            .iter()
            .any(|line| line.pack_size.trim().parse::<i64>().unwrap_or(1).max(1) > 1)
    });

    let Some(draft) = state.purchase_editor.as_mut() else {
        return;
    };
    let mut delete = false;
    let mut add_low = false;
    let mut add_product = None;
    let mut remove_line = None;

    // The list and the picker own one pane each. Adding a line grows only the
    // left pane's scroll content; the search box and its matches stay exactly
    // where the cashier left them, on a window-height card.
    let gap = SPACING.md;
    let full = ui.available_rect_before_wrap();
    let picker_width = (full.width() * PICKER_PANE_SHARE)
        .clamp(PICKER_PANE_MIN, PICKER_PANE_MAX)
        .min((full.width() - LINES_PANE_MIN - gap).max(PICKER_PANE_MIN));
    let picker_rect =
        egui::Rect::from_min_max(egui::pos2(full.max.x - picker_width, full.min.y), full.max);
    let lines_rect = egui::Rect::from_min_max(
        full.min,
        egui::pos2((picker_rect.min.x - gap).max(full.min.x), full.max.y),
    );

    let mut lines_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(lines_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    components::card(&mut lines_ui, |ui| {
        ui.set_min_width(ui.available_width());

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING.md;
            ui.vertical(|ui| {
                components::field_label(ui, "Supplier (optional)");
                ui.add_space(SPACING.xs);
                let selected = derived.saved_supplier().unwrap_or("No supplier").to_owned();
                egui::ComboBox::from_id_salt("pos_purchase_supplier")
                    .width(240.0)
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(draft.supplier_id.is_none(), "No supplier")
                            .clicked()
                        {
                            draft.supplier_id = None;
                            ui.close();
                        }
                        for (id, name) in derived.suppliers() {
                            let selected = draft.supplier_id.as_deref() == Some(id.as_str());
                            if ui.selectable_label(selected, name).clicked() {
                                draft.supplier_id = Some(id.clone());
                                ui.close();
                            }
                        }
                    });
            });
            ui.vertical(|ui| {
                components::field_label(ui, "Notes (optional)");
                ui.add_space(SPACING.xs);
                text_field(ui, &mut draft.note, "Market, stall, reference", 300.0);
            });
        });

        ui.add_space(SPACING.md);
        ui.horizontal(|ui| {
            components::field_label(ui, "Lines");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if derived.has_low_stock_to_add()
                    && actions::toolbar_compact(ui, "Add low stock").clicked()
                {
                    add_low = true;
                }
            });
        });
        components::caption(
            ui,
            if draft.id.is_some() {
                "Change the quantities to what came back. Save list keeps the plan; \
                 Receive stock adds it to the shelf."
            } else {
                "Add what you mean to buy. Save list keeps it as a plan; \
                 Receive stock adds what came back to the shelf."
            },
        );
        ui.add_space(SPACING.xs);

        // Only this pane scrolls. The total sits with the lines so a long list
        // never steals the picker's height or pushes Save out of the toolbar.
        egui::ScrollArea::vertical()
            .id_salt("pos_purchase_lines")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if draft.lines.is_empty() {
                    components::caption(
                        ui,
                        if derived.has_low_stock_to_add() {
                            "Nothing on the list yet. Add a product on the right, or fill it from low stock."
                        } else {
                            "Nothing on the list yet. Add a product on the right."
                        },
                    );
                } else {
                    components::divider(ui);
                    // The number boxes sit in a right-to-left Sides row. Give them
                    // a header built the same way so each box is named before it
                    // is typed into: cost, count, and units in one pack.
                    let head = |ui: &mut egui::Ui, text: &str, width: f32| {
                        let height = ui.spacing().interact_size.y;
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, height),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| components::table_header(ui, text),
                        );
                    };
                    egui::containers::Sides::new()
                        .height(20.0)
                        .shrink_left()
                        .show(
                            ui,
                            |ui| components::table_header(ui, "Product"),
                            |ui| {
                                // Right side first: same order as a line, from the
                                // trash button back to the pack size.
                                head(ui, "", 44.0);
                                head(ui, if any_pack { "Pack cost" } else { "Cost" }, 110.0);
                                components::caption(ui, "×");
                                head(ui, if any_pack { "Packs" } else { "Qty" }, 70.0);
                                head(ui, "Per pack", 54.0);
                            },
                        );
                    for (index, line) in draft.lines.iter_mut().enumerate() {
                        // The pack arithmetic moved into the info icon beside the
                        // name; the per-unit cost and margins share one short line.
                        // Give the row room for whichever captions remain, so
                        // typing a margin never clips a hint mid-key.
                        let facts = help.get(index);
                        let dated = derived.perishable().contains(&line.product_id);
                        let extra_lines = usize::from(line.planned_qty.is_some())
                            + usize::from(facts.is_some_and(|f| {
                                f.per_unit.is_some() || f.margin.is_some()
                            }))
                            + usize::from(facts.is_some_and(|f| f.suggestion.is_some()))
                            + usize::from(facts.is_some_and(|f| f.mixup.is_some()))
                            + usize::from(dated);
                        let row_height = (44.0 + 18.0 * extra_lines as f32).max(74.0);
                        let (_, removed) = egui::containers::Sides::new()
                            .height(row_height)
                            .shrink_left()
                            .truncate()
                            .show(
                                ui,
                                |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(components::semibold(&line.name).size(TYPE.body));
                                        if let Some(info) = facts.and_then(line_info) {
                                            Icon::named("info")
                                                .unwrap_or(Icon::WARNING)
                                                .paint_colored(
                                                    ui,
                                                    13.0,
                                                    theme::current(ui.ctx()).text_muted.into(),
                                                )
                                                .on_hover_text(info);
                                        }
                                    });
                                    if let Some(planned) = line.planned_qty {
                                        components::caption(ui, &format!("Planned {planned}"));
                                    }
                                    if let Some(facts) = facts {
                                        margin_caption(
                                            ui,
                                            facts.per_unit.as_deref(),
                                            facts.margin.as_ref(),
                                        );
                                        if let Some(suggestion) = facts.suggestion.as_deref() {
                                            components::caption(ui, suggestion);
                                        }
                                        if let Some(mixup) = facts.mixup.as_deref() {
                                            components::caption(ui, mixup);
                                        }
                                    }
                                },
                                |ui| {
                                    let mut removed = false;
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(LINE_FIELDS_WIDTH, row_height),
                                        egui::Layout::top_down(egui::Align::Center),
                                        |ui| ui.vertical(|ui| {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if components::icon_button(ui, Icon::TRASH, 44.0)
                                                    .on_hover_text("Remove")
                                                    .clicked()
                                                {
                                                    removed = true;
                                                }
                                                let typed_size = line
                                                    .pack_size
                                                    .trim()
                                                    .parse::<i64>()
                                                    .unwrap_or(1)
                                                    .max(1);
                                                let is_pack = typed_size > 1;
                                                let each = facts
                                                    .map(|fact| fact.unit_label.as_str())
                                                    .unwrap_or("unit");
                                                let cost_hint = if is_pack {
                                                    format!("Cost of one pack of {typed_size} {each}")
                                                } else {
                                                    "Cost of one unit bought".to_owned()
                                                };
                                                text_field(
                                                    ui,
                                                    &mut line.cost,
                                                    if is_pack { "Pack cost" } else { "Cost" },
                                                    110.0,
                                                )
                                                .on_hover_text(cost_hint);
                                                components::caption(ui, "×");
                                                text_field(
                                                    ui,
                                                    &mut line.qty,
                                                    if is_pack { "Packs" } else { "Qty" },
                                                    70.0,
                                                )
                                                .on_hover_text(
                                                    "How many units bought — packs or loose",
                                                );
                                                let product_size = facts
                                                    .map(|fact| fact.product_pack_size)
                                                    .unwrap_or(1);
                                                if line.pack_size_override || typed_size != product_size
                                                {
                                                    text_field(ui, &mut line.pack_size, "1", 54.0)
                                                        .on_hover_text(
                                                            "Base units in one unit bought",
                                                        );
                                                } else {
                                                    ui.add_enabled(
                                                        false,
                                                        egui::Button::new(line.pack_size.clone())
                                                            .min_size(egui::vec2(54.0, 0.0)),
                                                    )
                                                    .on_hover_text(format!(
                                                        "From the product — {product_size} {each} in one pack"
                                                    ));
                                                    if components::icon_button(
                                                        ui,
                                                        Icon::SETTINGS,
                                                        28.0,
                                                    )
                                                    .on_hover_text(format!(
                                                        "Change pack size — currently {product_size} {each} from the product"
                                                    ))
                                                    .clicked()
                                                    {
                                                        line.pack_size_override = true;
                                                    }
                                                }
                                            },
                                        );
                                        }),
                                    );
                                    removed
                                },
                            );
                        // The date is optional on a plan: the shop may not know it
                        // until the goods are in hand. Receiving asks again for a
                        // perishable product, and a date typed there wins. Two
                        // printed dates on one delivery are two lines.
                        if derived.perishable().contains(&line.product_id) {
                            ui.horizontal(|ui| {
                                components::caption(ui, "Expiry");
                                text_field(ui, &mut line.expires_on, "YYYY-MM-DD", 130.0)
                                    .on_hover_text(
                                        "The date printed on the pack — required when you receive it. \
                                     A second dated delivery needs a second restock list.",
                                    );
                            });
                        }
                        if removed {
                            remove_line = Some(index);
                        }
                        components::divider(ui);
                    }
                }

                let (estimated, missing_cost) = purchase_estimate(&draft.lines, currency);
                ui.add_space(SPACING.sm);
                if estimated > 0 {
                    components::caption(
                        ui,
                        &if missing_cost {
                            format!(
                                "Estimated total {} · lines without a cost are not counted.",
                                Money::new(estimated, currency).format()
                            )
                        } else {
                            format!(
                                "Estimated total {}.",
                                Money::new(estimated, currency).format()
                            )
                        },
                    );
                } else {
                    components::caption(ui, "Add a quantity and cost to see the list total.");
                }

                if draft.id.is_some() {
                    ui.add_space(SPACING.sm);
                    let label = if draft.confirm_delete {
                        "Tap again to delete this list"
                    } else {
                        "Delete this list"
                    };
                    if actions::destructive(ui, label).clicked() {
                        delete = true;
                    }
                }
            });
    });

    let mut picker_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(picker_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    components::card(&mut picker_ui, |ui| {
        ui.set_min_width(ui.available_width());
        components::field_label(ui, "Add product");
        ui.add_space(SPACING.xs);
        components::search_field(ui, &mut draft.search, "Name or category");

        let needle = draft.search.trim();
        // Matching follows the live search box, so it happens here rather than
        // in the frame snapshot. Both read the same candidate list.
        let matches = derived.matches(&draft.search);

        ui.add_space(SPACING.xs);
        if derived.candidates().is_empty() {
            components::caption(
                ui,
                "No tracked products yet. Track stock first, then add one to the restock list.",
            );
        } else if matches.is_empty() {
            components::caption(ui, "No other tracked product matches.");
        } else {
            if needle.is_empty() {
                components::caption(
                    ui,
                    "Tracked products — type to find one by name or category.",
                );
            }
            product_picker_header(ui, "Add");
            egui::ScrollArea::vertical()
                .id_salt("pos_purchase_picker")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for item in matches.iter().take(PICKER_LIMIT) {
                        let already = derived.already_on_list(item.product_id);
                        let detail = if item.category.is_empty() {
                            "No category".to_owned()
                        } else {
                            item.category.clone()
                        };
                        let detail = if already {
                            format!("{detail} · already on list")
                        } else {
                            detail
                        };
                        if product_picker_row(
                            ui,
                            &item.name,
                            &detail,
                            Some(item),
                            product_picker_action(already),
                            false,
                        ) {
                            add_product = Some(item.product_id);
                        }
                    }
                    if matches.len() > PICKER_LIMIT {
                        let more_hint = if needle.is_empty() {
                            format!(
                                "{} more — type a name or category to see them.",
                                matches.len() - PICKER_LIMIT
                            )
                        } else {
                            format!(
                                "{} more — keep typing to narrow it.",
                                matches.len() - PICKER_LIMIT
                            )
                        };
                        components::caption(ui, &more_hint);
                    }
                });
        }

        general_error(ui, draft.error.as_ref());
    });

    // Claim the whole row so the workspace grows by the pane's real height.
    ui.advance_cursor_after_rect(full);

    if add_low {
        state.purchase_add_low_stock();
    }
    if let Some(product_id) = add_product {
        state.purchase_add_product(product_id);
    }
    if let Some(index) = remove_line {
        state.purchase_remove_line(index);
    }
    if delete {
        state.delete_purchase();
    }
    if ui.ctx().input(|input| input.key_pressed(egui::Key::Escape)) {
        state.purchase_editor = None;
    }
}

/// The sum of every line that has both a quantity and a cost, and whether any
/// line is missing a cost. A missing cost is not zero: the total is a lower
/// bound, and the caption says so.
pub(super) fn purchase_estimate(
    lines: &[state::PurchaseLineDraft],
    currency: money::Currency,
) -> (i64, bool) {
    let mut total = 0_i64;
    let mut missing = false;
    for line in lines {
        let qty = line.qty.trim().parse::<i64>().ok().filter(|qty| *qty > 0);
        let cost = Money::parse(&line.cost, currency)
            .ok()
            .map(|money| money.minor())
            .filter(|cost| *cost >= 0);
        match (qty, cost) {
            (Some(qty), Some(cost)) => total += qty * cost,
            _ => missing = true,
        }
    }
    (total, missing)
}

/// A trip that came home, read as a record.
///
/// There is nothing to change here: the goods are on the shelf and the ledger
/// has moved. This page answers "what did we buy and what did it cost", which
/// is the question a week later.
pub(super) fn purchase_received_page(ui: &mut egui::Ui, state: &mut State) {
    let Some(detail) = state.purchase_view.as_ref() else {
        return;
    };
    let currency = state.currency;
    let purchase_id = detail.purchase.id;
    let owed_minor = crate::db::purchase_owed_minor(&state.store, purchase_id);
    let history = crate::db::supplier_payments(&state.store, purchase_id);
    let mut pay_for = None;

    egui::ScrollArea::vertical()
        .id_salt("pos_purchase_received")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let status = match detail.purchase.received_at.as_deref() {
                Some(at) => format!("Received {at} · {}", detail.purchase.count_label()),
                None => format!("Received · {}", detail.purchase.count_label()),
            };
            components::caption(ui, &status);
            if let Some(note) = detail.purchase.note.as_deref() {
                components::caption(ui, note);
            }

            ui.add_space(SPACING.md);
            if detail.lines.is_empty() {
                components::caption(ui, "No lines on this list.");
            } else {
                components::divider(ui);
                egui::containers::Sides::new()
                    .height(20.0)
                    .shrink_left()
                    .show(
                        ui,
                        |ui| components::table_header(ui, "Product"),
                        |ui| components::table_header(ui, "Unit cost"),
                    );
                components::divider(ui);
                for line in &detail.lines {
                    let margin = receive_margin(state, line);
                    let extra_lines =
                        usize::from(margin.is_some()) + usize::from(line.expires_on.is_some());
                    let height = 44.0 + 18.0 * extra_lines as f32;
                    egui::containers::Sides::new()
                        .height(height)
                        .shrink_left()
                        .truncate()
                        .show(
                            ui,
                            |ui| {
                                ui.vertical(|ui| {
                                    ui.label(components::semibold(&line.name).size(TYPE.body));
                                    components::caption(ui, &bought_label(line));
                                    if let Some(money_line) = margin {
                                        margin_caption(ui, None, Some(&money_line));
                                    }
                                    if let Some(date) = line.expires_on.as_deref() {
                                        components::caption(ui, &format!("Expires {date}"));
                                    }
                                });
                            },
                            |ui| {
                                if let Some(cost) = line.unit_cost_minor {
                                    components::caption(
                                        ui,
                                        &format!("{} each", Money::new(cost, currency).format()),
                                    );
                                }
                            },
                        );
                    components::divider(ui);
                }
            }

            ui.add_space(SPACING.sm);
            match detail.purchase.cost_minor {
                Some(cost) => components::caption(
                    ui,
                    &format!("Bought total {}.", Money::new(cost, currency).format()),
                ),
                None => components::caption(ui, "No cost was recorded for this list."),
            }

            ui.add_space(SPACING.md);
            components::divider(ui);
            ui.add_space(SPACING.sm);
            components::section_title(ui, "Paying the supplier");
            if let Some(due) = detail.purchase.due_date.as_deref() {
                let late = crate::db::days_overdue(Some(due), &crate::db::today(&state.store));
                components::caption(
                    ui,
                    &if late > 0 {
                        format!("Due {due} · {late} days late")
                    } else {
                        format!("Due {due}")
                    },
                );
            }
            owed_caption(
                ui,
                format!("Still owed: {}", Money::new(owed_minor, currency).format()),
                owed_minor > 0,
            );
            if owed_minor > 0 && actions::toolbar(ui, "Record supplier payment").clicked() {
                pay_for = Some(purchase_id);
            }

            if history.is_empty() {
                components::caption(ui, "No payments recorded yet.");
            } else {
                ui.add_space(SPACING.sm);
                components::field_label(ui, "Payments made");
                for payment in &history {
                    ui.horizontal_wrapped(|ui| {
                        components::caption(ui, &payment.created_at);
                        components::caption(
                            ui,
                            &format!(
                                "{} · {}",
                                crate::state::payment_method_label(&payment.method),
                                Money::new(payment.amount_minor, currency).format()
                            ),
                        );
                        if let Some(reference) = payment.reference.as_deref() {
                            components::caption(ui, reference);
                        }
                    });
                    if let Some(note) = payment.note.as_deref() {
                        components::caption(ui, note);
                    }
                }
            }
        });

    if let Some(id) = pay_for {
        state.open_supplier_payment(id);
    }
    if ui.ctx().input(|input| input.key_pressed(egui::Key::Escape)) {
        state.purchase_view = None;
    }
}

/// Pay a received trip, in the same shape as the checkout tender panel.
pub fn supplier_payment_modal(ctx: &egui::Context, state: &mut State) {
    if state.supplier_payment.is_none() {
        return;
    }
    let mut record = false;
    let mut cancel = false;
    let currency = state.currency;
    let code = currency.code();

    modal(ctx, egui::Id::new("pos_supplier_payment")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(components::semibold("Pay the supplier").size(TYPE.heading));
        let Some(draft) = state.supplier_payment.as_mut() else {
            return;
        };
        components::caption(ui, &draft.trip);
        owed_caption(
            ui,
            format!(
                "Still owed: {}",
                Money::new(draft.owed_minor, currency).format()
            ),
            draft.owed_minor > 0,
        );
        ui.add_space(SPACING.sm);

        components::field_label(ui, "Amount");
        ui.add_space(SPACING.xs);
        let hint = crate::state::plain_amount(draft.owed_minor, currency);
        let field = prefixed_field(ui, &mut draft.amount, code, &hint, ui.available_width());
        if draft.focus {
            field.request_focus();
            draft.focus = false;
        }
        components::caption(ui, "Blank pays the whole balance.");

        ui.add_space(SPACING.sm);
        components::field_label(ui, "Method");
        ui.add_space(SPACING.xs);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(SPACING.xs, SPACING.xs);
            for (key, label) in crate::state::PAYMENT_METHODS {
                let selected = draft.method.eq_ignore_ascii_case(key);
                let text = egui::RichText::new(*label)
                    .size(TYPE.small)
                    .family(theme::semibold());
                let mut button = egui::Button::new(text).min_size(egui::vec2(0.0, 34.0));
                if selected {
                    button = button
                        .fill(theme::current(ui.ctx()).accent)
                        .stroke(egui::Stroke::NONE);
                }
                if ui.add(button).clicked() && !selected {
                    draft.method = (*key).to_owned();
                }
            }
        });

        if !draft.method.eq_ignore_ascii_case("cash") {
            ui.add_space(SPACING.sm);
            components::field_label(ui, "Reference");
            ui.add_space(SPACING.xs);
            text_field(
                ui,
                &mut draft.reference,
                "Transaction id",
                ui.available_width(),
            );
        }
        ui.add_space(SPACING.sm);
        components::field_label(ui, "Notes (optional)");
        ui.add_space(SPACING.xs);
        text_field(
            ui,
            &mut draft.note,
            "e.g. paid at the market",
            ui.available_width(),
        );

        string_error(ui, draft.error.as_ref());

        ui.add_space(SPACING.sm);
        actions::footer(ui, |ui| {
            if actions::primary(ui, "Record payment").clicked() {
                record = true;
            }
            if actions::secondary(ui, "Close").clicked() {
                cancel = true;
            }
        });
    });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }
    if record {
        state.record_supplier_payment();
    }
    if cancel {
        state.close_supplier_payment();
    }
}

/// What the page needs beside a line before it borrows the draft mutably.
struct LineHelp {
    /// The two margins, signed so each can be painted by its own direction.
    margin: Option<MarginNote>,
    /// The compact per-unit figure, folded into the margin caption.
    per_unit: Option<String>,
    /// The full division, folded into the info icon's tooltip.
    cost_hover: Option<String>,
    /// The pack conversion, folded into the info icon's tooltip.
    count: Option<String>,
    mixup: Option<String>,
    suggestion: Option<String>,
    product_pack_size: i64,
    unit_label: String,
}

/// The margin beside a line, when its cost and a selling price are both known.
///
/// Square puts Price, Unit Cost and Profit Margin together at receiving so a
/// shop can spot a bad price while the delivery note is still in hand. A line
/// bought as a pack carries a pack cost, so it is divided down to one base
/// unit before it is set beside the selling price.
///
/// A shop that sells both retail and wholesale needs to see both: a box can
/// look healthy at the shelf price and thin at the trade price.
pub(super) fn line_margin(
    product: Option<&Product>,
    pack_cost: Option<i64>,
    pack_size: i64,
) -> Option<MarginNote> {
    let product = product?;
    let pack_cost = pack_cost?;
    let pack_size = pack_size.max(1);
    let cost = (pack_cost + pack_size / 2) / pack_size;
    if product.price_minor == 0 {
        return None;
    }
    let price = product.price_minor;
    let retail = ((price - cost) * 100 + price / 2) / price;
    let wholesale = product
        .wholesale_price_minor
        .filter(|price| *price > 0)
        .map(|price| ((price - cost) * 100 + price / 2) / price);
    Some(MarginNote { retail, wholesale })
}

/// The two margins as signed percentages, so a thin trade price can be painted
/// red without dragging a healthy shelf margin down with it.
#[derive(Clone, Copy)]
pub(super) struct MarginNote {
    retail: i64,
    wholesale: Option<i64>,
}

impl MarginNote {
    /// The short text form, asserted by the margin tests.
    #[cfg(test)]
    pub(super) fn text(self) -> String {
        match self.wholesale {
            Some(trade) => format!("{}% R · {}% W", self.retail, trade),
            None => format!("{}% margin", self.retail),
        }
    }
}

/// The cost meaning on one line: per-unit figure and margin side by side, each
/// margin coloured by its own sign. The separators stay muted; the minus sign
/// means colour is reinforcement, never the only signal.
fn margin_caption(ui: &mut egui::Ui, per_unit: Option<&str>, margin: Option<&MarginNote>) {
    let palette = theme::current(ui.ctx());
    let tint = |value: i64| -> Rgb {
        match value.cmp(&0) {
            std::cmp::Ordering::Greater => palette.success,
            std::cmp::Ordering::Less => palette.danger,
            std::cmp::Ordering::Equal => palette.text_muted,
        }
    };
    let mut parts: Vec<(String, Rgb)> = Vec::new();
    if let Some(per) = per_unit {
        parts.push((per.to_owned(), palette.text_muted));
    }
    if let Some(note) = margin {
        parts.push((format!("{}% R", note.retail), tint(note.retail)));
        if let Some(trade) = note.wholesale {
            parts.push((format!("{}% W", trade), tint(trade)));
        }
    }
    if parts.is_empty() {
        return;
    }
    ui.horizontal(|ui| {
        for (index, (text, color)) in parts.iter().enumerate() {
            if index > 0 {
                components::caption(ui, "·");
            }
            ui.label(
                egui::RichText::new(text)
                    .size(TYPE.small)
                    .color(egui::Color32::from(*color)),
            );
        }
    });
}

/// What the info icon says: the pack conversion and, once a cost is typed, the
/// division that produced the per-unit figure. Both used to be permanent rows.
fn line_info(facts: &LineHelp) -> Option<String> {
    match (facts.count.as_deref(), facts.cost_hover.as_deref()) {
        (Some(count), Some(division)) => Some(format!("{count}\n{division}")),
        (Some(count), None) => Some(count.to_owned()),
        (None, Some(division)) => Some(division.to_owned()),
        (None, None) => None,
    }
}

/// The per-unit cost in its shortest useful form: `USh 12/tablet`.
///
/// It shares the margin caption, so a pack line does not need another row
/// under the numbers. The division itself is on the info icon's tooltip.
pub(super) fn per_unit_cost(
    line: &state::PurchaseLineDraft,
    product: Option<&Product>,
    cost_minor: Option<i64>,
    currency: money::Currency,
) -> Option<String> {
    let size = line.pack_size.trim().parse::<i64>().ok()?.max(1);
    if size <= 1 {
        return None;
    }
    let cost = cost_minor.filter(|cost| *cost > 0)?;
    let unit = product
        .map(|product| product.unit_label.as_str())
        .unwrap_or("unit");
    let per = (cost + size / 2) / size;
    Some(format!("{}/{unit}", Money::new(per, currency).format()))
}

/// The pack conversion shown on the info icon: `3 × 10 = 30 tablets`.
///
/// It is the count a cashier checks against the delivery note, using the pack
/// size already typed on the row. A loose line needs no arithmetic.
pub(super) fn count_explanation(
    line: &state::PurchaseLineDraft,
    product: Option<&Product>,
) -> Option<String> {
    let size = line.pack_size.trim().parse::<i64>().ok()?.max(1);
    if size <= 1 {
        return None;
    }
    let qty = line.qty.trim().parse::<i64>().ok().filter(|qty| *qty > 0)?;
    let unit = product
        .map(|product| product.unit_label.as_str())
        .unwrap_or("unit");
    Some(format!(
        "{qty} × {size} = {} {unit}",
        qty.saturating_mul(size)
    ))
}

/// The per-unit price behind a pack cost, under the cost field: `500 per tablet`.
///
/// It is the same division margin and cost of goods use; this only says it
/// out loud where the cashier typed the pack cost.
pub(super) fn cost_explanation(
    line: &state::PurchaseLineDraft,
    product: Option<&Product>,
    cost_minor: Option<i64>,
    currency: money::Currency,
) -> Option<String> {
    let size = line.pack_size.trim().parse::<i64>().ok()?.max(1);
    if size <= 1 {
        return None;
    }
    let cost = cost_minor.filter(|cost| *cost > 0)?;
    let unit = product
        .map(|product| product.unit_label.as_str())
        .unwrap_or("unit");
    let per = (cost + size / 2) / size;
    Some(format!(
        "{} per {unit} ({} ÷ {size})",
        Money::new(per, currency).format(),
        Money::new(cost, currency).format()
    ))
}

/// Why a low-stock item is on the list, in the units the shop buys. The
/// quantity itself is only a suggestion; the arithmetic behind it is what the
/// cashier needs at the market, so say it beside the line.
pub(super) fn suggested_note(item: &StockItem) -> Option<String> {
    if !item.needs_restock() {
        return None;
    }
    let size = item.pack_size.max(1);
    let units = item.suggested();
    let target = item.target();
    if size <= 1 {
        return Some(format!(
            "Suggested {units} {} · {units} short of {target}",
            item.unit_label
        ));
    }
    let qty = (units + size - 1) / size;
    Some(format!(
        "Suggested {qty} {} · {units} {} short of {target}",
        if qty == 1 { "pack" } else { "packs" },
        item.unit_label
    ))
}

/// A non-blocking hint for the classic mix-up: a per-tablet price typed into
/// a box line. Compared with the last pack cost on the product, so a shop
/// with no purchase history is never nagged.
pub(super) fn cost_mixup_hint(
    line: &state::PurchaseLineDraft,
    stock: Option<&StockItem>,
    cost_minor: Option<i64>,
    currency: money::Currency,
) -> Option<String> {
    let size = line.pack_size.trim().parse::<i64>().ok()?.max(1);
    if size <= 1 {
        return None;
    }
    let cost = cost_minor.filter(|cost| *cost > 0)?;
    let last_pack = stock?.pack_cost_minor()?;
    if last_pack <= size {
        return None;
    }
    let per_unit = (last_pack + size / 2) / size;
    if cost.abs_diff(per_unit) > 2 || cost >= last_pack {
        return None;
    }
    let each = stock.map(|item| item.unit_label.as_str()).unwrap_or("unit");
    Some(format!(
        "That reads as one {each}. One box of {size} was last {}.",
        Money::new(last_pack, currency).format()
    ))
}

fn receive_margin(state: &State, line: &crate::db::PurchaseLine) -> Option<MarginNote> {
    let product = line
        .product_id
        .and_then(|id| state.products.iter().find(|product| product.id == id));
    line_margin(product, line.unit_cost_minor, line.pack_size)
}

/// What came home on one line, in the fewest words that are still true.
///
/// Buying more than planned is not a shortfall, so only a genuine short count
/// spells out both numbers.
pub(super) fn bought_label(line: &crate::db::PurchaseLine) -> String {
    if line.qty_received == 0 {
        "not bought".to_owned()
    } else if line.qty_received < line.qty_ordered {
        format!("{} of {} bought", line.qty_received, line.qty_ordered)
    } else {
        format!("{} bought", line.qty_received)
    }
}
impl Module for Purchases {
    /// The editor owns a two-column frame with its own pane scrolls, the
    /// received view owns its table scroll, and the list wraps itself below.
    /// A page-level scroll would make the picker's height unbounded again.
    fn scrolls(&self) -> bool {
        false
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, state: &mut State) {
        components::section_title(ui, "Buying");
        components::field_label(ui, "Show");
        ui.add_space(SPACING.xs);
        for (index, label) in ["All", "Planned", "Received"].into_iter().enumerate() {
            if regions::nav_item(ui, state.purchase_filter == index, label).clicked() {
                state.purchase_filter = index;
            }
        }

        ui.add_space(SPACING.md);
        components::caption(
            ui,
            "Plan a restock list before you go. Save list keeps the plan; \
             Receive stock adds what came back to the shelf.",
        );
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, state: &mut State) {
        let can_manage = state.permits(crate::auth::Permission::ManageInventory);

        // A trip takes the whole tab: the heading names what is open, and the
        // one way back is on the same row, so the page never hides its exits.
        if state.purchase_editor.is_some() || state.purchase_view.is_some() {
            let editing = state.purchase_editor.is_some();
            let title = purchase_title(state);
            // Receiving writes stock and cannot be undone, so the button asks
            // twice: the first press turns it into a confirmation. Both labels
            // name the same outcome, so the two presses read as one act.
            let label = receive_label(state.purchase_editor.as_ref());
            let mut back = false;
            let mut save = false;
            let mut receive = false;
            action_bar(ui, PageLeft::Title(&title), |ui| {
                if editing && can_manage {
                    if actions::primary_compact(ui, label).clicked() {
                        receive = true;
                    }
                    if actions::toolbar_compact(ui, actions::labels::SAVE_LIST).clicked() {
                        save = true;
                    }
                }
                if actions::quiet_compact(ui, "Back").clicked() {
                    back = true;
                }
            });
            if receive {
                state.receive_purchase();
            }
            if save {
                state.save_purchase();
            }
            if back {
                state.purchase_editor = None;
                state.purchase_view = None;
            }
            return;
        }

        if !can_manage {
            return;
        }

        let mut new = false;
        let mut low = false;
        let any_low = state.stock.iter().any(|item| item.needs_restock());
        action_bar(
            ui,
            PageLeft::Search {
                text: &mut state.purchase_search,
                hint: "Supplier or note",
                count: None,
            },
            |ui| {
                if actions::primary_compact(ui, "New list").clicked() {
                    new = true;
                }
                if any_low && actions::toolbar_compact(ui, "Add low stock").clicked() {
                    low = true;
                }
            },
        );
        if new {
            state.start_purchase();
        }
        if low {
            state.start_purchase();
            state.purchase_add_low_stock();
        }
    }

    fn workspace(&mut self, ui: &mut egui::Ui, state: &mut State) {
        if !state.permits(crate::auth::Permission::ManageInventory) {
            return locked_card(ui, crate::auth::Permission::ManageInventory);
        }

        if state.purchase_editor.is_some() {
            return purchase_page(ui, state);
        }
        if state.purchase_view.is_some() {
            return purchase_received_page(ui, state);
        }

        let mut open = None;
        egui::ScrollArea::vertical()
            .id_salt("pos_purchase_list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                components::caption(
                    ui,
                    "A restock list for the shop. Add what is low, adjust the quantities \
                     at the market, then receive what you actually bought.",
                );
                if let Some(notice) = state.notice.as_deref() {
                    components::caption(ui, notice);
                }

                if state.purchases.is_empty() {
                    components::empty_state_card(
                        ui,
                        "No lists yet",
                        "Start a list before the next trip. Everything that is low can be \
                         added in one click.",
                        180.0,
                    );
                    return;
                }

                let to_buy = state
                    .purchases
                    .iter()
                    .filter(|purchase| purchase.status == PurchaseStatus::Planned)
                    .count();
                let received = state.purchases.len() - to_buy;
                ui.add_space(SPACING.xs);
                components::caption(ui, &format!("{to_buy} to buy · {received} received"));

                let needle = state.purchase_search.trim().to_lowercase();
                let visible = visible_purchases(&state.purchases, &needle, state.purchase_filter);
                if visible.is_empty() {
                    components::empty_state_card(
                        ui,
                        "Nothing matches",
                        "Clear the search or choose another filter.",
                        160.0,
                    );
                    return;
                }

                let currency = state.currency;
                components::card(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    purchase_header(ui);
                    for &index in &visible {
                        let purchase = &state.purchases[index];
                        let owed = if purchase.status == PurchaseStatus::Received {
                            crate::db::purchase_owed_minor(&state.store, purchase.id)
                        } else {
                            0
                        };
                        if let Some(id) = purchase_row(ui, purchase, currency, owed) {
                            open = Some(id);
                        }
                    }
                });
                ui.add_space(SPACING.xl);
            });

        if let Some(id) = open {
            state.edit_purchase(id);
        }
    }
}
