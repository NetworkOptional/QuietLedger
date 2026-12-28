# QuietLedger

Personal finance desktop app for Debian 13, Ubuntu 24.04 or newer and Windows 11. It runs entirely on your own machine with no external server.

Website: [networkoptional.com/quietledger](https://networkoptional.com/quietledger/)

## Status

**Beta.** QuietLedger is not feature complete and is still in testing. Versions 1.2.0 through 1.2.2 were published under a versioning oversight: they are beta quality but were numbered as final releases. They remain available, marked as prereleases. Future releases use 0.x version numbers until the app is feature complete, then release candidates, then 1.0.0.

Version 0.4.0 (beta). Tested on Kubuntu 26.04 and Windows 11, and checked to install and start on Debian 13 and Ubuntu 24.04.

QuietLedger is provided as is, without warranty, under the GPL. Keep your own backups.

## Install

Download the files from the [0.4.0 release](https://github.com/NetworkOptional/QuietLedger/releases/tag/v0.4.0). `quietledger_0.4.0_SHA256SUMS.txt` lists the SHA-256 of every file. If a file does not match, do not install it. Close QuietLedger before you install a new version.

### Debian and Ubuntu

Download `quietledger_0.4.0_amd64.deb` and `quietledger_0.4.0_SHA256SUMS.txt`, then check and install it:

```sh
sha256sum -c quietledger_0.4.0_SHA256SUMS.txt --ignore-missing
sudo apt install ./quietledger_0.4.0_amd64.deb
```

`sha256sum -c` must print `quietledger_0.4.0_amd64.deb: OK`.

On COSMIC, opening the newer `.deb` in COSMIC Store currently shows only an uninstall button because of an [upstream COSMIC Store bug](https://github.com/pop-os/cosmic-store/issues/494). Do not uninstall first. Use the `sudo apt install` command above, which upgrades in place. The package has no install or removal scripts, and apt does not touch QuietLedger's user data.

Your ledger lives in `~/.local/share/com.networkoptional.quietledger`. Removing the package leaves it in place. Version 1.1.6 and earlier kept it in `~/.local/share/dev.quietwire.quietledger`. Version 1.2.0 and later copies it from there on first start and leaves the old folder as a backup. Once your ledger looks right in 1.2.0 or later, you can delete the old folder.

### Windows 11

Download `QuietLedger_0.4.0_x64-setup.exe` and `quietledger_0.4.0_SHA256SUMS.txt`. In PowerShell, print the file's hash and compare it with the line for that file in `quietledger_0.4.0_SHA256SUMS.txt`:

```powershell
(Get-FileHash .\QuietLedger_0.4.0_x64-setup.exe).Hash.ToLower()
```

Then run the setup. It installs for your own user and needs no admin rights. The installers are not code signed yet, so Windows may show "Windows protected your PC". Choose More info, then Run anyway.

Your ledger lives in `%APPDATA%\com.networkoptional.quietledger`. Uninstalling leaves it in place. Version 1.1.6 and earlier kept it in `%APPDATA%\dev.quietwire.quietledger`. Version 1.2.0 and later copies it from there on first start and leaves the old folder as a backup. Once your ledger looks right in 1.2.0 or later, you can delete it, along with `%LOCALAPPDATA%\dev.quietwire.quietledger`, which only holds the window cache.

## Get new releases

To hear when a new version comes out, click **Watch** at the top of the [GitHub page](https://github.com/NetworkOptional/QuietLedger), choose **Custom**, check **Releases** and click **Apply**. You need a free GitHub account. Without one, add the [releases feed](https://github.com/NetworkOptional/QuietLedger/releases.atom) to any feed reader.

If you find QuietLedger useful, you're welcome to star it on GitHub. Stars help other people find it. Questions, problems and ideas are welcome in [issues](https://github.com/NetworkOptional/QuietLedger/issues).

QuietLedger never asks for your email. GitHub sends these notifications under its own privacy policy.

## Features

Working now:

- Debts with a payoff plan, with or without rolling cleared payments into the next debt
- Recurring expenses grouped into what is always needed and what can go away, each with a monthly total
- Savings accounts and an emergency fund view
- Investments with Fidelity positions CSV import
- Precious metals (gold, silver, platinum and palladium) with spot prices and manual entry
- Optional delayed prices for metals, stocks and funds, only after you allow it
- Overview with net worth
- Encrypted database, unlocked with a passphrase and an optional authenticator app. Recovery codes can be copied or saved as a text file
- Add a YubiKey or other FIDO2 security key, and unlocking needs the passphrase and the key with its PIN. The passphrase alone then opens nothing, even outside the app. Recovery codes replace a lost key or a forgotten passphrase, one at a time. Add a second key as a spare. Windows always asks for the PIN when it reads a key's secret, so QuietLedger usually cannot check there that the PIN protects it, and Settings marks a key added that way
- User guide in the app
- Opens backups from the QuietLedger Android app: passphrase backups, and automatic sealed backups when you choose the server key file they were sealed for. The Android app is still in development with no release date or public source repository yet.

Planned:

- Precious metals invoice import from APMEX and SD Bullion
- Code signed Windows installers and GPG signed checksums

## Screenshots

Every name and number below is made up demo data.

**Overview:** net worth, assets, what you owe and what you need each month.

![Overview](docs/screenshots/01-overview.png)

**Debts:** balances, rates and payments for every debt.

![Debts](docs/screenshots/02-debts.png)

**Payoff plan:** smallest balance first, with and without rolling cleared payments into the next debt.

![Payoff plan](docs/screenshots/03-payoff-plan.png)

**Recurring expenses:** bills grouped into what is always needed and what can go away.

![Recurring expenses](docs/screenshots/04-recurring-expenses.png)

**Budget:** what each paycheck has to cover before the next one, and what is safely left over.

![Budget](docs/screenshots/05-budget.png)

**Savings:** accounts with goals and interest rates.

![Savings](docs/screenshots/06-savings.png)

**Emergency fund:** how many months your savings would cover.

![Emergency fund](docs/screenshots/07-emergency-fund.png)

**Investments:** holdings from a Fidelity positions CSV, with optional delayed prices.

![Investments](docs/screenshots/08-investments.png)

**Precious metals:** purchases, spot prices and market value.

![Precious metals](docs/screenshots/09-precious-metals.png)

**Import:** see what a backup holds before anything changes.

![Import](docs/screenshots/10-import.png)

**Settings:** security keys, authenticator app, passphrase and online prices.

![Settings](docs/screenshots/11-settings.png)

**User guide:** how each screen works and how to keep your data safe.

![User guide](docs/screenshots/15-user-guide.png)

**Dark mode:** system, light or dark.

![Dark overview](docs/screenshots/12-overview-dark.png)

![Dark recurring expenses](docs/screenshots/13-recurring-expenses-dark.png)

![Dark budget](docs/screenshots/14-budget-dark.png)

## Try it with demo data

`samples/demo-ledger.qlbk` is a backup full of made-up debts, bills, savings, investments and metals. In the app, open Import and export, choose the file and enter the passphrase `quietledger-demo`.

To build it again:

```sh
cargo run -p quietledger --example demo_backup -- samples/demo-ledger.qlbk
```

## Questions

### Why does a key added on Windows say PIN protection not checked?

QuietLedger gets a secret from the key and uses it to unlock the ledger. Windows asks for the PIN every time an app asks a key for that secret, so on Windows the key always needs its PIN. When a key is added, QuietLedger also checks that the key gives a different secret without its PIN. Some keys from about 2020 or earlier give the same secret, so their PIN would not protect the ledger on Linux. Windows cannot run that check. To run it, add the same key in QuietLedger on Linux. If it is added without an error, its PIN protects the secret.

### Why does a key say Added under the old app ID?

Version 1.2.0 changed QuietLedger's app ID from dev.quietwire.quietledger to com.networkoptional.quietledger. A key stores the app ID it was added under, so keys added before 1.2.0 keep working under the old one. To move a key to the new app ID, add it again in Settings, then remove the old entry.

### Where did my ledger go after updating to 1.2.0?

The first time 1.2.0 opens, it copies the ledger to the new data folder shown in Settings and leaves the old folder as a backup. Once your ledger looks right, you can delete the old folder.

### Why did the theme change after updating to 1.2.0?

The theme is saved under the app ID, so 1.2.0 starts with System. Choose Light or Dark again in Settings.

## Build

```sh
cargo test --workspace
```

## How this project is made

QuietLedger is designed and maintained by Dennis Ayotte. He decides what it does and how it works, tests every build on his own homelab and approves every change before it is published. Devin, an AI software engineer from Cognition, assists with development, testing, screenshots and opening requests.

## License

GPL-3.0-or-later. Copyright (C) 2026 Dennis Ayotte.

Network Optional™ is a trademark of Dennis Ayotte. U.S. Trademark Application Serial No. 50280315 is pending.
