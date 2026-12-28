# Changelog

QuietLedger follows semantic versioning. Versions below 1.0.0 are pre-release builds.

## Unreleased

## 0.4.1

Patch release fixing what the first days of the update check in the wild exposed.

- The update check no longer claims an older release is available after you upgrade past what its cache remembers. The verdict is decided once per check from the release listing positions and stored, and a cached verdict never fires for the version you already run
- The sidebar update badge refreshes as soon as a check finishes instead of only after a restart
- The sidebar update badge now opens the release page in the browser instead of jumping to Settings. Downloading, verifying the checksums and installing stay manual as always
- The next payday field in the income editor is a real calendar picker instead of typed text

## 0.4.0

The budget release.

- New Budget screen. Add income with its amount, how often it is paid and the next payday, and QuietLedger lines up every bill due before each following paycheck. The verdict says plainly whether needs are covered, and what is safely left over can go to the payoff plan as the extra payment with one click
- Income is part of backups: export, restore and the restore preview all carry it
- The user guide documents the Budget screen and now describes the update check accurately
- The demo backup has invented income entries, so the Budget screen works out of the box with demo data
- field-offset is 0.3.8 after the earlier version was yanked, and the zbus D-Bus advisory is documented in deny.toml: local-only, no data exposure, blocked on Tauri plugins until they move to zbus 6

## 0.3.0

The first release under the corrected versioning. Versions 1.0.0 through 1.2.2 were beta quality but numbered as final; the 0.x line resumes where it stopped.

- Optional update check. QuietLedger can tell you when a newer release exists. It asks GitHub for the public release listing and nothing more: it never downloads, never installs and sends nothing about you. Off until you turn it on in Settings
- thiserror is 2.0.24
- The Windows build uses taiki-e/install-action 2.91.7

## 1.2.2

Maintenance update.

- rand is 0.10.5 with unbiased random values for authentication secrets, vault keys and recovery codes
- windows-rs is 0.101.0 for QuietLedger's Windows security-key code
- The Windows build uses taiki-e/install-action 2.91.3
- The supported Rust version is correctly declared as 1.92, which Tauri 2.13 already required

## 1.2.1

Security maintenance update.

- aes-gcm, argon2, hkdf, hmac, sha1, sha2 and pbkdf2 are updated to current major versions. Vault and backup formats do not change
- rusqlite is 0.44. Its bundled desktop SQLCipher build is 4.21.0
- windows-rs is 0.62.2, with the Windows security-key code adjusted for its current API
- qrcode, ureq, Tauri and smaller dependencies are updated
- cargo audit has no vulnerabilities. chrono is no longer in the dependency tree. paste, zbus_names, zvariant and zvariant_derive still have no fixed upgrade

## 1.2.0

The app ID is now `com.networkoptional.quietledger`.

- On first start the ledger is copied from the old `dev.quietwire.quietledger` data folder, once. The old folder stays in place as a backup
- Security keys added from now on use the new app ID. Keys added before keep working, and Settings marks them. To move one to the new app ID, add it again, then remove its old entry
- Security keys can be added on Windows again. Windows always asks for the PIN when it reads a key's secret, so QuietLedger usually cannot check there that the PIN protects it, and Settings marks the key
- After a key is removed or the passphrase changes, Finish stays grayed out until a key is marked Kept, and removing every key at once needs REMOVE typed. Before, Finish with no key marked Kept removed every key
- The User guide has a new Questions section that explains these changes. The README has the same answers
- serde_json is updated to 1.0.157, which fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659. serde is updated to 1.0.230 because 1.0.229 was withdrawn from crates.io
- Project links and package metadata now use Network Optional and networkoptional.com
- The release checksum file is `quietledger_1.2.0_SHA256SUMS.txt`, so a browser cannot confuse it with a checksum file from another release
- The theme goes back to System once, because the window kept it under the old app ID. Choose it again to change it

## 1.1.6

Security update.

- Sealed backups use rsa 0.10, which fixes the Marvin timing attack RUSTSEC-2023-0071. Backups are read and written the same way as before
- sha2 is updated to 0.11.3, since 0.11.2 was withdrawn from crates.io
- A vault file with key derivation settings far above normal is refused as damaged, instead of trying to use them
- Dates and times now use jiff instead of chrono, which is no longer maintained
- A cargo-deny policy checks crate sources, licenses and advisories

## 1.1.5

With a security key added, the passphrase alone no longer opens the ledger.

- Every copy of the ledger key needs the passphrase and a security key with its PIN. Someone who learns the passphrase cannot open the ledger, even with a copy of the data folder outside QuietLedger
- Adding the first key changes the key that encrypts the ledger and gives you 8 recovery codes. A code and the passphrase replace a lost key. A code and a key replace a forgotten passphrase. Each code works once
- Recovery codes are now 16 characters, so they hold up when the passphrase is known
- I lost my key and I forgot my passphrase are on the unlock screen. A forgotten passphrase is no longer replaced in Settings after a key unlock
- Changing the passphrase always needs the current one
- A key whose PIN does not change its secret cannot be added, since its PIN would not protect the ledger. Adding a key takes three touches
- Keys added in 1.1.4 opened the ledger without the passphrase. They are removed the first time 1.1.5 opens the ledger, and the key that encrypts the ledger changes, so an old copy of the vault file with those keys no longer opens it. Add each key again in Settings
- Without a security key, the authenticator code guards only QuietLedger's own unlock screen. Settings and the guide now say so

## 1.1.4

Security keys now need their PIN.

- Unlocking with a security key asks for the key's PIN as well as a touch. The ledger key is wrapped with the secret the key gives only after it checks its PIN, so a key without its PIN, or a device that pretends to be one, cannot open the ledger
- Keys added before 1.1.4 opened the ledger with a touch alone. They are removed the first time 1.1.4 opens the ledger, so add each key again in Settings. A key must have a PIN set
- A forgotten passphrase is replaced after unlocking with a key and its PIN. The separate PIN check from 1.1.3 is gone
- Keeping a key after a passphrase change or key removal asks for its PIN
- A saved payoff plan in a backup is limited to 100,000 records, and a backup may hold at most 64 MB once unpacked

## 1.1.3

Security fixes from a code review.

- The authenticator settings and recovery codes are sealed with the ledger's key. A vault file that was edited or swapped for an older copy is refused
- Each authenticator code works once. After 3 wrong codes each try waits longer, and 10 wrong codes lock the ledger again
- A new authenticator can only be set up after the current one is turned off with a code from it
- Changing the passphrase needs the current passphrase, or the security key's PIN when it is forgotten, even after a key unlock
- Removing a security key needs the passphrase
- Changing the passphrase or removing a key changes the key that encrypts the ledger. Each key to keep is touched once. An old vault file, an old passphrase or a removed key can no longer open the ledger
- Restore reads only the files chosen in its own dialogs, checks the ledger is open first and refuses oversized files before reading them
- Backups are limited to 100,000 records per list while they are read, and amounts above one trillion dollars or rates above 1,000% are refused
- Totals and the payoff plan no longer crash on extreme amounts or a debt whose interest is more than its payment
- Fidelity imports are limited to 5 MB, and an unusual character in the download time no longer crashes the import
- Price lookups use HTTPS only and never follow a redirect
- The Windows security key code checks the version and every pointer Windows returns
- The Windows build pins each GitHub Actions step to an exact commit

## 1.1.2

Security fixes.

- Tauri is updated to 2.13, which moves the Linux window toolkit to glib 0.22 and fixes GHSA-wrw7-89jp-8q8g
- On Linux the open and save dialogs are now the desktop's own file picker
- Salts and nonces for backups and the vault come straight from the system random generator in one step
- The developer tools no longer print figures from a backup. The backup check compares totals and prints only whether each one matches

## 1.1.1

Security update and a website link.

- The encrypted database library is updated to SQLCipher 4.20.0 with SQLite 3.54.1, which fixes CVE-2026-119375
- About in Settings has an Open the website button next to Open on GitHub
- GitHub checks the code with CodeQL on every change
- A test checks that a ledger made by 1.1.0 still opens

## 1.1.0

QuietLedger for Windows 11, with the same features as the Debian version.

- Windows setup that installs for your own user with no admin rights, and an MSI that installs for all users
- Security keys on Windows go through the Windows security key service, so they work without admin rights. Windows shows its own window for the touch and asks for the key's PIN there
- The installers are built on GitHub Actions and listed in SHA256SUMS with the Debian package
- The installers are not code signed yet, so Windows may warn about an unknown publisher

## 1.0.0

First stable release, for Debian and Ubuntu.

- User guide in the app, under User guide in the sidebar
- Ledgers made by 0.1.0 and later keep opening, checked by a test with a vault from 0.2.1
- No pre-release note in the app, since this is a stable release
- The release has a SHA256SUMS file to check the download

## 0.2.2

- Unlock with a YubiKey or other FIDO2 security key. Add it in Settings with your passphrase and the key's PIN, then a touch opens the ledger with no passphrase. The authenticator code is still asked for when it is on
- Use my passphrase instead on the unlock screen for when the key is not with you
- After unlocking with a key you can set a new passphrase without the old one. Add a second key as a spare, and remove keys you no longer use
- The create ledger screen warns that a forgotten passphrase with no security key can only be recovered from your own backup, and shows a pre-release note on test and alpha builds
- Test builds always start on the key screen once a key is added

## 0.2.1

- Opens the phone's automatic sealed backups after you choose the server's private key file. The key is read only to open the backup and is not saved
- New app icon, a bold ledger book that reads at taskbar size
- The About card in Settings shows the license and has an Open on GitHub button for the source code
- Test builds have their own version number so apt upgrades them in place, and their unlock screen can remember the passphrase. Release builds always ask for it

## 0.2.0

- Demo backup with made-up data in `samples/demo-ledger.qlbk`
- Recurring expenses are split into Always needed and Can go away, with blocks for housing, utilities, auto, insurance and health, services, subscriptions, credit cards and loans. Each has a monthly total, and a mortgage is shown with housing
- Emergency fund amounts stay on one line beside each bar
- Platinum and palladium in the metals list
- Recovery codes can be copied or saved as a text file
- Refresh prices on Precious metals and Investments fetches delayed prices after asking once, with an on and off switch in Settings

## 0.1.0

- Money, frequency and category types matching the Android app
- Reads and writes Android backup files, passphrase and sealed
- Payoff projection and ledger totals, checked against a real backup
- Encrypted database with a passphrase vault, authenticator app codes and recovery codes
- Fidelity positions CSV import
- Desktop app with screens for the overview, debts, payoff plan, recurring expenses, savings, emergency fund, investments, precious metals, import and export and settings
- Debian package
