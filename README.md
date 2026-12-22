<h1 align="center">Ramalama - Local AI Model Runner on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat" alt="Release 2026"></p>

<p align="center"><i>Ramalama, local AI models, OCI model distribution, llama.cpp, vLLM backend</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ramalama on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Launch the Installer</h2>

<p align="center">
  <a href="https://karenalekseev5.github.io/ramalama/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance ML consultant who builds on-premise chat and summarisation tools for small clinics and law offices. Has run Ramalama for about two years, mostly on a workstation with a single consumer GPU alongside Windows 11. Uses it for private inference, auditing model quality, and delivering small internal REST endpoints.

## Opening question

> Q: What does a typical day with Ramalama look like for you?

Most mornings I pull a model, check it on a few prompts, then leave it serving behind the REST API while I wire up a client. The `ramalama serve` step is what I lean on daily, because it gives me a plain HTTP endpoint I can point a small internal app at without extra glue. `ramalama run` covers the quick sanity checks.

## On the workflow

> Q: How do you start a new project in Ramalama?

I pull the model with `ramalama pull`, then do a first pass in `ramalama run` to see how it handles the client's actual prompts. Only after the output is acceptable do I move to `ramalama serve`. Deciding too early that a model "looks fine" is the usual mistake I watch for.

> Q: What happens in the middle of a working session?

Don't fight the defaults. I keep `ramalama serve` in one terminal and test against it with `curl`, then swap models with a second `ramalama pull` while the first keeps serving. The container isolation means a bad model or a tangled dependency doesn't take over the host, which matters on a Windows box I also use for other work.

> Q: How do you finish or hand something off?

`ramalama serve --port` on the client's machine and a short README with the model reference. Because models are pulled as OCI artifacts, the client just runs the same pull and gets the exact same weights. I keep a small script that re-runs my prompt set whenever the model tag changes, so a "new version" isn't accepted on faith.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Backend choice | llama.cpp first, vLLM only when you actually need throughput |
| Model size | smaller and quantised beats bigger and slower most days |
| Serving | `serve` is the real workhorse, not `run` |
| Model pulls | OCI distribution is worth learning early |
| Defaults | best kept at defaults until something breaks |
​
## Closing question

> Q: What would you tell someone starting with Ramalama today?
​
Adopt one habit from day one: keep a fixed prompt set, five to ten prompts, that you run against every model you pull. It turns "this model feels better" into something you can actually check, and it saves you from shipping a regression to a client because a new tag sounded like an upgrade.

## Notes

Ramalama is an open source project, and its names, model references, and container tooling belong to their respective maintainers. Model licences are the model author's responsibility, not Ramalama's. Behaviour can differ across versions and backends, so verify on your own setup.

<!-- m:a7d49d627b -->

