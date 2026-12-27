use leptos::prelude::*;

fn section(title: &'static str, items: &'static [&'static str]) -> impl IntoView {
    view! {
        <div class="card guide">
            <h2>{title}</h2>
            <ul>{items.iter().map(|i| view! { <li>{*i}</li> }).collect_view()}</ul>
        </div>
    }
}

const START: &[&str] = &[
    "QuietLedger keeps your ledger in one encrypted file on this computer. It has no account, no cloud and no bank logins.",
    "The first time it opens, choose a passphrase of at least 10 characters. It encrypts the ledger and is asked for each time the app opens.",
    "There is no way to reset a forgotten passphrase unless you have added a security key and kept your recovery codes. Without them, only a restore from your own backup gets your data back.",
    "Make a backup on Import and export after your first changes and keep a copy off this computer.",
    "To try the app with made-up data, open samples/demo-ledger.qlbk from the source code on Import and export. Its passphrase is quietledger-demo.",
];

const UNLOCK: &[&str] = &[
    "Passphrase: with no security key added, type the passphrase and click Unlock.",
    "Security key: add a YubiKey or other FIDO2 key in Settings with your passphrase and the key's PIN, then touch it each time it blinks. Adding takes three touches. The key must have a PIN set. On Windows, Windows shows its own window for the touch and asks for the key's PIN there.",
    "With a key added, unlocking needs the passphrase and the key with its PIN. The passphrase alone opens nothing, not even with a copy of the data folder outside QuietLedger. On Linux, a key whose PIN does not change its secret cannot be added. Windows cannot run that check, as explained under Questions.",
    "Adding the first key changes the key that encrypts the ledger and gives you 8 new recovery codes. Save them in your password manager or print them.",
    "Keys added before 1.1.5 opened the ledger without the passphrase. 1.1.5 removes them the first time it opens and changes the key that encrypts the ledger, so add each key again in Settings.",
    "Spare key: add a second key the same way and keep it somewhere safe. Either key works with the passphrase. Only one key can be plugged in while you add one.",
    "I lost my key: on the unlock screen, enter the passphrase and a recovery code. The code is used up. Then remove the lost key in Settings.",
    "I forgot my passphrase: on the unlock screen, enter a recovery code and a new passphrase, then the key's PIN and a touch. The code is used up, the key that encrypts the ledger changes and any other keys must be added again.",
    "Changing the passphrase always needs the current one. Changing it or removing a key changes the key that encrypts the ledger. When asked, click Touch to keep on each key you want to keep, then touch the key. Any key not marked Kept is removed. Removing every key at once needs REMOVE typed. An old copy of the vault file stops working.",
    "Authenticator app: turn it on in Settings and scan the code. After unlocking, the app asks for the 6 digit code. Each code works once. After a few wrong codes each try waits longer, and 10 wrong codes lock the ledger again.",
    "The authenticator code guards QuietLedger's own unlock screen. It cannot encrypt anything, since the app has to keep its secret. Add a security key for protection that holds outside the app.",
    "To change to a new authenticator, turn the current one off with a code from it, then set up the new one.",
    "Recovery codes: you get 8 when you add your first key or turn on the authenticator. Each one works once, in place of an authenticator code, a lost key or a forgotten passphrase. Making new ones stops the old ones.",
    "Lock: the Lock button at the bottom of the sidebar closes the ledger right away.",
];

const SCREENS: &[&str] = &[
    "Overview: net worth, monthly bills, debts, savings and how long the emergency fund lasts.",
    "Debts: each card, loan or mortgage with its balance, APR, minimum payment and scheduled payment. Mark a debt paid off and closed when it is done.",
    "Payoff plan: pays the smallest balance first. Interest is added each month before the payment. Add an extra monthly amount and click Recalculate to see the new debt free date. With rolling over, a cleared debt's payment moves to the next one.",
    "Recurring expenses: bills grouped into Always needed and Can go away, with blocks for housing, utilities, auto, insurance and health, services, subscriptions, credit cards and loans. Each block shows a monthly total.",
    "Budget: what each paycheck has to cover before the next one. Add income with its amount, how often it is paid and the next payday. The view lines up every bill due before each following payday and shows what is safely left over. That leftover is money that can go toward debt without touching a bill, and one button sends it to the payoff plan as the extra payment. Monthly bills use their exact due day. Bills paid weekly, every two weeks, twice a month, quarterly or yearly are spaced evenly from the first of the month, so their dates in the plan are estimates.",
    "Savings: each account with its institution, purpose, APY and goal.",
    "Emergency fund: how many months your savings cover your debt payments and bills, with targets for 1, 3 and 6 months.",
    "Investments: positions imported from Fidelity.",
    "Precious metals: gold, silver, platinum and palladium purchases with vendor, weight, quantity and price. Set a spot price by hand or use Refresh prices. Without a spot price, metals count at what you paid.",
];

const BACKUPS: &[&str] = &[
    "Export a backup: Import and export writes everything to one encrypted file under a backup passphrase. Anyone with the file and that passphrase can read your ledger, so use a strong one.",
    "Open a backup: choose the file and enter its passphrase. You see what is in it before anything changes. Restoring replaces everything in your ledger, so you type REPLACE to confirm.",
    "Phone backups: backups from the QuietLedger Android app open the same way. A sealed automatic backup also needs the server's private key file. The key is only read to open the backup and is not saved.",
    "Fidelity: in Fidelity, open Positions and choose Download. On Investments, import that CSV file. Each account in the file replaces what is stored for that account, and other accounts are left alone.",
];

const PRIVACY: &[&str] = &[
    "QuietLedger connects to nothing unless you turn on online prices or the update check. Each one asks first and each can be turned off in Settings.",
    "The update check is off until you turn it on in Settings under App updates. On, it asks GitHub for the public release listing and tells you when a newer release exists. It never downloads anything, never installs anything and sends nothing about you.",
    "With online prices on, it fetches delayed prices from api.gold-api.com for metals and query1.finance.yahoo.com for stocks and funds. Only the metal or ticker symbol is sent.",
    "The ledger stays encrypted in the data folder shown in Settings. Back it up yourself. Nothing is copied anywhere else.",
];

const QUESTIONS: &[&str] = &[
    "Why does a key added on Windows say PIN protection not checked? QuietLedger gets a secret from the key and uses it to unlock the ledger. Windows asks for the PIN every time an app asks a key for that secret, so on Windows the key always needs its PIN. When a key is added, QuietLedger also checks that the key gives a different secret without its PIN. Some keys from about 2020 or earlier give the same secret, so their PIN would not protect the ledger on Linux. Windows cannot run that check. To run it, add the same key in QuietLedger on Linux. If it is added without an error, its PIN protects the secret.",
    "Why does a key say Added under the old app ID? Version 1.2.0 changed QuietLedger's app ID from dev.quietwire.quietledger to com.networkoptional.quietledger. A key stores the app ID it was added under, so keys added before 1.2.0 keep working under the old one. To move a key to the new app ID, add it again in Settings, then remove the old entry.",
    "Where did my ledger go after updating to 1.2.0? The first time 1.2.0 opens, it copies the ledger to the new data folder shown in Settings and leaves the old folder as a backup. Once your ledger looks right, you can delete the old folder.",
    "Why did the theme change after updating to 1.2.0? The theme is saved under the app ID, so 1.2.0 starts with System. Choose Light or Dark again in Settings.",
];

#[component]
pub fn Guide() -> impl IntoView {
    view! {
        <h1>"User guide"</h1>
        <p class="muted">"How QuietLedger works and how to keep your data safe."</p>
        {section("Getting started", START)}
        {section("Unlocking", UNLOCK)}
        {section("Screens", SCREENS)}
        {section("Backups and imports", BACKUPS)}
        {section("Prices and privacy", PRIVACY)}
        {section("Questions", QUESTIONS)}
    }
}
