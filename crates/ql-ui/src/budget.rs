use leptos::prelude::*;
use ql_core::payload::Income;
use ql_core::Frequency;

use crate::api;
use crate::common::*;
use crate::fmt::{date, money};
use crate::Ctx;

fn read_date(raw: &str) -> Result<i64, String> {
    let t = raw.trim();
    let parts: Vec<&str> = t.split('-').collect();
    if parts.len() != 3 {
        return Err("The next payday must look like 2026-01-02.".into());
    }
    let (y, m, d) = match (parts[0].parse::<i32>(), parts[1].parse::<u32>(), parts[2].parse::<u32>()) {
        (Ok(y), Ok(m), Ok(d)) => (y, m, d),
        _ => return Err("The next payday must look like 2026-01-02.".into()),
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err("That is not a real date.".into());
    }
    let date = js_sys::Date::new_0();
    date.set_full_year(y as u32);
    date.set_month(m - 1);
    date.set_date(d);
    date.set_hours(12);
    Ok(date.get_time() as i64)
}

#[component]
pub fn Budget() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let editing = RwSignal::new(None::<Income>);
    let deleting = RwSignal::new(None::<Income>);
    let incomes = move || {
        let mut v: Vec<Income> = ctx.data.with(|d| d.as_ref().map(|d| d.ledger.incomes.clone()).unwrap_or_default());
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    };
    view! {
        <h1>"Budget"</h1>
        <p class="muted">"What each paycheck has to cover before the next one, and what is safely left over. Everything here comes only from what you entered."</p>
        <div class="toolbar">
            <button class="btn primary" on:click=move |_| editing.set(Some(Income {
                frequency: "BIWEEKLY".into(), is_active: true, ..Income::default()
            }))>"Add income"</button>
            <span class="spacer"></span>
            <span class="muted">{move || ctx.data.with(|d| d.as_ref().map(|d| {
                let b = &d.budget;
                format!("In {} a month, needing {}", money(b.monthly_income_minor), money(b.monthly_need_minor))
            }).unwrap_or_default())}</span>
        </div>

        {move || {
            let rows = incomes();
            if rows.is_empty() {
                return view! { <p class="card muted">"No income yet. Add what you are paid and the budget appears."</p> }.into_any();
            }
            view! {
                <div class="card">
                    <table class="table">
                        <thead><tr><th>"Name"</th><th class="num">"Amount"</th><th class="num">"Per month"</th><th>"Next payday"</th><th></th></tr></thead>
                        <tbody>
                            {rows.into_iter().map(|i| {
                                let edit = i.clone();
                                let del = i.clone();
                                view! {
                                    <tr class=if i.is_active { "" } else { "closed" }>
                                        <td>{i.name.clone()}{(!i.is_active).then(|| view! { <span class="pill">"ended"</span> })}</td>
                                        <td class="num">{money(i.amount_minor)}" "<span class="muted">{Frequency::from_stored(&i.frequency).label()}</span></td>
                                        <td class="num">{money(i.monthly_amount().minor())}</td>
                                        <td>{if i.next_pay_date > 0 { date(i.next_pay_date) } else { "not set".into() }}</td>
                                        <td class="actions">
                                            <button class="btn small" on:click=move |_| editing.set(Some(edit.clone()))>"Edit"</button>
                                            <button class="btn small" on:click=move |_| deleting.set(Some(del.clone()))>"Delete"</button>
                                        </td>
                                    </tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }.into_any()
        }}

        {move || ctx.data.with(|d| d.as_ref().map(|d| {
            let b = d.budget.clone();
            if b.periods.is_empty() {
                return ().into_any();
            }
            let surplus = b.monthly_surplus_minor;
            view! {
                <div class=if b.needs_covered { "card verdict ok" } else { "card verdict bad" }>
                    {if b.needs_covered {
                        if surplus > 0 {
                            format!("Covered. About {} a month is left after everything needed.", money(surplus))
                        } else if surplus == 0 {
                            "Covered, but exactly. Nothing is left over in a month.".to_string()
                        } else {
                            format!("Bills are covered period by period, but the month as a whole is short {}. Weekly or every-two-weeks pay can hide that in the periods below.", money(-surplus))
                        }
                    } else if surplus < 0 {
                        format!("At least one paycheck does not cover what is due before the next one, and the month as a whole is short {}.", money(-surplus))
                    } else {
                        "At least one paycheck does not cover what is due before the next one, even though the month as a whole balances. Moving money between paydays is what the periods below are for.".to_string()
                    }}
                </div>
                {if surplus > 0 {
                    let apply = move |_| {
                        ctx.extra.set(surplus);
                        ctx.notice.set(Some(format!("The payoff plan now uses {} extra a month.", money(surplus))));
                    };
                    view! {
                        <div class="card">
                            <p>{format!("{} a month can go toward debt without touching a bill.", money(surplus))}</p>
                            <button class="btn" on:click=apply>"Use it in the payoff plan"</button>
                        </div>
                    }.into_any()
                } else { ().into_any() }}
                <h2>"Paycheck by paycheck"</h2>
                {b.periods.into_iter().map(|p| {
                    let net_positive = p.net_minor >= 0;
                    view! {
                        <div class="card period">
                            <div class="period-head">
                                <b>{p.pay_date.clone()}</b>
                                <span class="muted">{format!("in {}", money(p.income_minor))}</span>
                                <span class=if net_positive { "num ok" } else { "num bad" }>{format!("{} left", money(p.net_minor))}</span>
                            </div>
                            {if p.due.is_empty() {
                                view! { <p class="muted small">"Nothing due before the next payday."</p> }.into_any()
                            } else {
                                view! {
                                    <table class="table small">
                                        <tbody>
                                            {p.due.into_iter().map(|item| view! {
                                                <tr>
                                                    <td>{item.date.clone()}</td>
                                                    <td>{item.name.clone()}{(!item.needed).then(|| view! { <span class="pill">"can go away"</span> })}</td>
                                                    <td class="num">{money(item.amount_minor)}</td>
                                                </tr>
                                            }).collect_view()}
                                            <tr class="period-total">
                                                <td></td><td>"Due this period"</td><td class="num">{money(p.due_minor)}</td>
                                            </tr>
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                        </div>
                    }
                }).collect_view()}
                <p class="muted small">"Bills paid weekly, every two weeks, twice a month, quarterly or yearly are spaced evenly from the first of this month, so their dates are estimates. Monthly bills use their exact due day."</p>
            }.into_any()
        }).into_any())}

        {move || editing.get().map(|i| view! { <IncomeEditor income=i on_close=Callback::new(move |_| editing.set(None)) /> })}
        {move || deleting.get().map(|i| {
            let id = i.id;
            view! {
                <ConfirmDelete what="income".into() name=i.name.clone()
                    on_cancel=Callback::new(move |_| deleting.set(None))
                    on_confirm=Callback::new(move |_| ctx.run("Deleting", api::delete_income(id), move |_| deleting.set(None))) />
            }
        })}
    }
}

#[component]
fn IncomeEditor(income: Income, on_close: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let title = if income.id == 0 { "Add income".to_string() } else { format!("Edit {}", income.name) };
    let name = RwSignal::new(income.name.clone());
    let amount = money_field(income.amount_minor);
    let frequency = RwSignal::new(income.frequency.clone());
    let payday = RwSignal::new(if income.next_pay_date > 0 { date(income.next_pay_date) } else { String::new() });
    let active = RwSignal::new(income.is_active);
    let notes = RwSignal::new(income.notes.clone());
    let error = RwSignal::new(None::<String>);
    let base = StoredValue::new(income);
    let save = move |_| {
        let built = (|| -> Result<Income, String> {
            let mut i = base.get_value();
            i.name = name.get_untracked().trim().to_string();
            if i.name.is_empty() {
                return Err("A name is required.".into());
            }
            i.amount_minor = read_money("Amount", &amount.get_untracked())?;
            i.frequency = frequency.get_untracked();
            i.next_pay_date = read_date(&payday.get_untracked())?;
            i.ended_at = match (active.get_untracked(), i.ended_at) {
                (false, None) => Some(now_millis()),
                (false, at) => at,
                (true, _) => None,
            };
            i.is_active = active.get_untracked();
            i.notes = notes.get_untracked();
            Ok(i)
        })();
        match built {
            Ok(i) => ctx.run("Saving", api::save_income(i), move |_| on_close.run(())),
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <Modal title=title>
            <div class="form">
                <Field label="Name" value=name />
                <Field label="Amount" value=amount placeholder="0.00" />
                <Choice label="Paid" value=frequency options=frequency_options() />
                <Field label="Next payday" value=payday placeholder="2026-01-02" />
                <Field label="Notes" value=notes />
                <Check label="Still active" value=active />
                {move || error.get().map(|e| view! { <p class="error">{e}</p> })}
                <div class="actions">
                    <button class="btn primary" on:click=save>"Save"</button>
                    <button class="btn" on:click=move |_| on_close.run(())>"Cancel"</button>
                </div>
            </div>
        </Modal>
    }
}

