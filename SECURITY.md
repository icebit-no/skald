# Security policy

## Reporting a vulnerability

Report a vulnerability privately, not in an issue or a pull request:

- on GitHub, under the repository's **Security** tab → **Report a vulnerability**
  (https://github.com/icebit-no/skald/security/advisories/new), or
- by email to skald@icebit.no.

Write in Norwegian or English. Say what an attacker could do, on which system and Skald version
(`skald --version`, or Om in the settings window), and how to reproduce it.

## Supported versions

| Version | Gets security fixes |
|---|---|
| The latest release | Yes |
| Older releases | No |

A fix comes as a new release. Until the first release, fixes go to `main`.

## What is in scope

Skald runs on your own machine, with your rights, and keeps what you say there. What it opens to others:

- **The local socket** the `skald` command line talks to the running app over: a Unix socket with mode 0600 in
  a folder with mode 0700 on macOS and Linux, and on Windows a named pipe that only your own account may open
  and that refuses remote clients. Anyone else reaching the app through it is in scope. `skald mcp` serves the
  same commands over standard input and output, to the program that started it.
- **The network**, which Skald uses for these things only: downloading a model from Hugging Face over HTTPS, at a
  pinned revision, checked against a SHA-256 built into the program before it is used; asking GitHub once a day
  for the newest release (D-98); and, from the release after 0.1.0, downloading that release where Skald updates
  itself, checked against an Ed25519 signature and, on a Mac, the Developer ID before it is used (D-99). A way to
  make Skald load another file than the pinned or signed one, install an update that is not Skald's own, or send
  anything anywhere else, is in scope.
- **The release files and packages**: the archives on the releases page with their `SHA256SUMS`, the Homebrew
  cask, the Scoop manifest and the AUR package `skald-bin`, all made by
  [.github/workflows/release.yml](.github/workflows/release.yml).

What a program already running as your user can do anyway is out of scope: read Skald's configuration and
history, or ask the running Skald over the socket for a dictation, as an AI agent does. So are wrong
transcriptions.
