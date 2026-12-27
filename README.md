<h1 align="center">Soft Perfect Switch Port Mapper Pro - Switch Port Mapping Utility on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Soft Perfect Switch Port Mapper Pro, switch port mapping, SNMP discovery, VLAN tracking, Windows network tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Soft Perfect Switch Port Mapper Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>

<p align="center">
  <a href="https://emekadubey.github.io/soft-perfect-switch-port-mapper-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network administrator at a 400-seat managed services provider, using Soft Perfect Switch Port Mapper Pro for about three years to keep client switch cabinets documented without climbing into ceilings every quarter.

## Opening question

> Q: What does a typical day with Soft Perfect Switch Port Mapper Pro look like for you?

Most mornings start with a fresh SNMP discovery against two or three client switches. I let the scan walk the ARP and MAC tables, then cross-check the connected device report against last month's export. The port map view makes it obvious when a desk phone has moved or an unmanaged switch appeared on a wall port.

## On the workflow

> Q: How do you start a new mapping job?

I create a new project, add the switch credentials, and run the SNMP discovery against the subnet before touching anything else. Getting the full MAC and ARP table on day one means every later report has something to diff against, which matters when a client insists nothing changed.

> Q: What happens in the middle of a session?

Mid-session is mostly the port map grid and the VLAN assignment view. I filter by VLAN, tag the ports I can identify from labels, and use the connected device report to resolve the rest. Anything I cannot match stays flagged as unknown until I can send someone to look.

> Q: How do you wrap up and hand the work over?

I export the connected device report and the port map as CSV, then drop them into the client's documentation folder. The VLAN assignment column is the part clients actually read, so I check it against the switch config one more time before exporting.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| SNMP v3 | worth the setup pain early |
| Auto discovery | best kept to scheduled scans |
| CSV export | underrated, use it every job |
| Labelling | manual tags beat guessing |
| Unmanaged switches | always the real culprit |

## Closing question

> Q: What would you tell someone starting with Soft Perfect Switch Port Mapper Pro today?

Save a baseline export before you change a single port. Adopt a naming convention for your project files from day one, so a diff against last quarter's connected device report takes minutes instead of an afternoon of guesswork.

## Notes

Soft Perfect Switch Port Mapper Pro is a product of Soft Perfect. Windows is a trademark of Microsoft Corporation. This page is an independent write-up and is not affiliated with or endorsed by either company.

<!-- m:ce259da643 -->
