<h1 align="center">Facebook Bot - Messenger Automation Client for Windows 10/11</h1>

<p align="center"><i>Facebook Bot is a desktop automation client that connects to Facebook and Messenger accounts to schedule posts, send automated replies, and sync contact lists. The Windows build runs as a tray application and stores all account tokens and message logs locally. It targets social media managers who handle multiple pages from a single machine.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Facebook Bot on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://carl7961.github.io/facebook-bot-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Facebook Bot is a Windows desktop application that automates routine Facebook and Messenger tasks. It can post to pages on a schedule, answer incoming Messenger threads from templates, and pull contact records into a local database. The client runs in the system tray, keeps its browser session alive in the background, and exposes automation rules through a settings window rather than a cloud dashboard.

The build depends on the Windows networking stack for HTTPS calls to the Graph API and on the local filesystem for token, template, and log storage. WebView2 provides the embedded login surface. What the product pre-configures is the API endpoint set, the default polling interval for new messages, and the retry policy on failed posts. What you choose yourself is the account set, the posting schedule, the reply templates, and whether contact sync runs on demand or on a timer.

## Capabilities

* Registers a notification-area icon with a right-click menu for pausing automation and opening the settings window.
* Stores OAuth access tokens in a DPAPI-encrypted file under the user profile rather than the registry.
* Runs scheduled posts against a local queue and writes each attempt to a rotating log file.
* Matches incoming Messenger threads to reply templates by keyword and sends the response through the Graph API send endpoint.
* Exports synced contacts to CSV and JSON through the File Save dialog.
* Uses the Windows Task Scheduler API to resume pending jobs after a reboot.
* Provides a WebView2 login window so the user completes Facebook authentication in a controlled surface.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1903 | Windows 11 22H2 |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz |
| RAM | 4 GB | 8 GB |
| Network | 5 Mbps stable connection | 20 Mbps with low packet loss |
| Storage | 500 MB free | 2 GB free for logs and contact exports |
| Runtime | WebView2 Runtime installed | WebView2 Evergreen plus .NET 8 Desktop Runtime |

## Mode Comparison

| Mode | Trigger | Poll interval | Messages per hour | Token scope | When to pick |
|---|---|---|---|---|---|
| Manual | Tray menu action | None | Unlimited | pages_messaging | One-off replies or posts you send yourself |
| Interval | Fixed timer | 15 to 300 seconds | 60 | pages_messaging, pages_manage_posts | Steady page monitoring during work hours |
| Keyword | Incoming message match | Instant on event | 120 | pages_messaging | Auto-replies for common questions like hours or shipping |
| Schedule | Local queue at set times | None | 30 | pages_manage_posts | Pre-planned page content across the week |
| Sync | Timer or on demand | 10 to 60 minutes | Not applicable | pages_read_engagement | Keeping contact records current in the local database |

Pick interval or keyword mode when the page receives steady inbound traffic and you want replies inside a bounded rate. Pick schedule mode for planned content and manual mode when you want no automation running at all.

## Configuration Reference

Settings live under the local and roaming app data folders, with a shared program data location for machine-wide templates.

| Path | Purpose |
|---|---|
| `%APPDATA%\FacebookBot\config.json` | Account list, mode selection, and polling interval |
| `%APPDATA%\FacebookBot\templates\` | Reply template files and keyword match rules |
| `%LOCALAPPDATA%\FacebookBot\cache\webview\` | WebView2 session data for the login window |
| `%LOCALAPPDATA%\FacebookBot\logs\` | Rotating post, reply, and error logs |
| `%LOCALAPPDATA%\FacebookBot\exports\` | Default target for CSV and JSON contact exports |
| `%PROGRAMDATA%\FacebookBot\shared\` | Machine-wide template defaults readable by all users |

## Everyday Usage

* Launch the tray icon and pick Manual, Interval, Keyword, or Schedule under the Mode menu.
* Open Settings, add a page under Accounts, and complete the WebView2 login prompt.
* Edit a reply template in the Templates tab and assign keyword rules to it.
* Run Sync Contacts from the tray menu and choose a CSV or JSON destination in the save dialog.

## FAQ

### Does Facebook Bot keep my access tokens on disk?

Yes. Tokens are written to a DPAPI-encrypted file in the roaming app data folder, bound to the Windows user account that completed the login.

### What happens to scheduled posts if the machine reboots?

Pending jobs are written to the local queue and re-registered with the Windows Task Scheduler, so they resume after the next sign-in.

### Can I run automation for more than one page at a time?

Yes. Each page added under Accounts gets its own token entry, mode setting, and template set, and the tray menu switches between them.

### Does contact sync write to Facebook or only read?

Sync mode only reads from the Graph API and writes to the local database and export files. It does not send contact changes back to Facebook.

## Notes

Facebook, Messenger, and the Graph API are trademarks of Meta Platforms, Inc. Facebook Bot is an independent client and is not affiliated with or endorsed by Meta. API behavior and available permissions are governed by Meta's platform terms.