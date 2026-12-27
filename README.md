<p align="center">
  <img src="assets/otti.png" width="128" height="128" alt="otti">
</p>

<h1 align="center">otti</h1>

<p align="center">Your own infrastructure, built and run by your agents.</p>

## Why

Infrastructure should help you reach your goals. It shouldn't be one more
thing to look after.

I wanted to learn new subjects through lessons made for me, so I could listen
to them. No app did quite what I needed, and building one myself used to take
more evenings than the idea was worth. Now my agents build it, deploy it on my
own machines and keep it running. I try an idea, keep what works and throw away
what doesn't, and the app changes within hours. My job is to decide what I want
and steer.

It doesn't take an expensive setup. The main model behind my work is DeepSeek
Flash on the $10-a-month [OpenCode Go](https://opencode.ai/docs/go/) plan. A
cheap subscription buys back your time and energy, so you can aim higher
instead of maintaining servers.

## Give your old devices a job

You don't need new hardware. My homelab is mostly devices I already had:

- a Mac mini runs the network gateway, my apps and their monitoring in six
  virtual machines;
- a 2019 budget Android phone that would otherwise sit in a drawer runs a
  coding agent;
- the router, a projector and a small remote-console dongle are on the map too,
  so agents know what each one does and what depends on it.

Computers report themselves to Otti; phones and appliances are reported over
SSH or ADB. Agents then find the spare capacity and put it to work.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/topology-dark.png">
  <img src="assets/screenshots/topology-light.png" alt="Otti Dashboard network view: a home server hosting six VMs, next to a phone, a KVM, a projector and the router they depend on">
</picture>

## Why not a NAS, or doing it by hand?

| | You get | You pay |
| --- | --- | --- |
| A NAS | Ready-made apps from its catalogue | New hardware, and your own time for anything beyond the catalogue |
| Running it by hand | Full control | Your evenings and weekends |
| Agents with Otti | The apps you actually want, on hardware you already own, looked after for you | An agent subscription, from $10 a month |

## What Otti does for your agents

```mermaid
flowchart LR
  You -->|goals| Agents
  Agents -->|build and run| Apps["Your apps"]
  Otti -->|map and guard rails| Agents
```

An agent working alone sees only its task. It doesn't know that the proxy it
restarts also carries the family photo backup, or that another agent is halfway
through a gateway upgrade. Otti gives every agent the same picture:

- **what you have**, and where it runs, kept up to date automatically;
- **what breaks** if something goes down;
- **who is working on what**, so two agents don't change the same thing at
  once.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/blast-radius-dark.png">
  <img src="assets/screenshots/blast-radius-light.png" alt="Blast radius of the gateway VM: its proxy, the photo backup that depends on the proxy, four routes, and another agent's open change on the gateway">
</picture>

When a second agent tries to restart the proxy, Otti refuses until the gateway
upgrade is done:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/terminal-dark.png">
  <img src="assets/screenshots/terminal-light.png" alt="Terminal: otti change list shows agent-a's open gateway upgrade; agent-b's otti change open on the proxy fails with HTTP 409 change_conflict">
</picture>

The screenshots come from a synthetic demo; [assets/demo](assets/demo/README.md)
recreates them.

Your apps and their data run on your own hardware.

## Get started

Copy this prompt into your coding agent:

```text
Set up Otti on my machines. First install the Otti skill with
`npx skills add OpenBackbone/otti`, then follow its setup guide:
https://github.com/OpenBackbone/otti/blob/main/skills/otti/setup.md
Ask me which machines to use, and ask before installing anything,
opening a port or storing a token.
```

Your agent does the rest and checks with you along the way.

## Go further

- [otti-platform](https://github.com/OpenBackbone/otti-platform): let agents
  deploy and update your apps.
- [otti-dashboard](https://github.com/OpenBackbone/otti-dashboard): see
  everything in your browser.
- [pudu](https://github.com/OpenBackbone/pudu): keep your agents' instructions
  free of contradictions.

## Documentation

- [How it works](docs/how-it-works.md): the pieces, how agents coordinate, and
  installing by hand.
- [Reference](docs/reference.md), [API](docs/api.md) and
  [CI checks](docs/ci-extension.md).
- [Contributing](CONTRIBUTING.md).

## Security

Please don't open a public issue for a suspected vulnerability. Use the
Security tab's "Report a vulnerability" form, or contact the maintainers
privately.

## License

[Apache-2.0](LICENSE).
