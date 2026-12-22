<h1 align="center">Meilisearch - Fast Typo-Tolerant Search Server for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Meilisearch, Windows search server, typo tolerance, instant indexing, developer search API</i></p>

<p align="center"><img src="./assets/cover.png" alt="Meilisearch on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">One-Click Setup</h2>

<p align="center">
  <a href="https://hemantfoster.github.io/meilisearch/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend developer who has spent the last three years wiring Meilisearch into small product catalogs, internal dashboards, and docs sites for client projects. Most of the work is done from a Windows 11 laptop, with the server running locally during development.
​
## Opening question

> Q: What does a normal day with Meilisearch actually look like?

Most mornings start by checking the index on a dev project. The user opens the Meilisearch dashboard at localhost:7700, inspects the documents in an index, and uses the search preview to confirm that a filter on `category` and `price` returns what the app expects. If something looks off, the fix usually happens in settings.

## On the workflow

> Q: How do you usually start a new Meilisearch project?

Create the project folder, launch the server with `meilisearch --master-key=...`, then push a first batch of documents through the REST API with `curl` or a small script. The user sets `searchableAttributes` and `filterableAttributes` right away instead of waiting. Search quality depends on those attributes, and defaults are only a starting point.

> Q: What happens in the middle of a working session?

The middle of a session is mostly about tuning. The user opens the dashboard, tweaks `rankingRules` and `typoTolerance`, and watches how a query like "iphnoe" gets corrected. Instant indexing means a document added through the API shows up in the next search, so there is no wait to check whether a change helped.

> Q: How do you finish or deliver a project built on Meilisearch?

Before handing off, the user exports the settings for each index as JSON through the `/settings` endpoint and keeps the seed documents in a script so a client can rebuild the index on their own machine. The dashboard export and the API dump both get a look, and the frontend gets a short note about the search key and its scope.

## Hot takes

| Topic | Hot take |
|---|---|
| Typo tolerance | Keep it on, tune it later |
| Filters | Worth learning early |
| Ranking rules | Best kept at defaults |
| Master key | Set it from day one |
| Dashboard | Underrated, use it daily |

## Closing question

> Q: What would you tell someone starting with Meilisearch today?

Set a master key before the first launch, even on a local box. The user sees too many people start the server without one, then hit the dashboard and wonder why indexing is blocked. A key takes five seconds to pass on the command line and saves a real detour.

## Notes

Meilisearch is an open-source project maintained by Meilisearch SAS. Windows behavior can differ slightly between server versions, so the dashboard and docs are the reference for any given release.

<!-- m:b8e0a94ecc -->

