# Contributing to Skald

Skald is built by Thomas Seljen Tvedt with AI agents: Claude Code sessions write the code and the documents,
and Thomas decides what Skald should be and what is merged. [docs/working-method.md](docs/working-method.md)
says how the work is run.

## Issues

Bugs and ideas go in as [issues](https://github.com/icebit-no/skald/issues/new/choose), in Norwegian or
English. A security problem goes privately, as [SECURITY.md](SECURITY.md) says, not as an issue.

## What Skald holds to

[CLAUDE.md](CLAUDE.md) has every rule the project works by. The ones a contribution meets first:

- **Norwegian only.** Skald transcribes Norwegian, and everything a user reads in the app is bokmål, or nynorsk
  when Skriftspråk is nynorsk, each text written as a pair with `Language::pick` (D-66). There are no other
  interface languages, and none will be added. Code, comments, docs and commit messages are in English.
- **Nothing leaves the machine.** No telemetry, no cloud, no account. The network is used for two things only:
  downloading a model (pinned revision, SHA-256 checked) and checking for a new release.
- **Only free, open-source dependencies, pinned to exact versions** (`=1.2.3` in `Cargo.toml`). A pull request
  that adds one says how much of its API Skald uses and what it pulls in, and runs
  `python3 scripts/notices/notices.py` so [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) follows.
- **Never copy code from GPL or AGPL projects** (VoiceInk, FluidVoice, Whispering, Voquill, VoiceTypr). Handy
  and transcribe.cpp are MIT and may be borrowed from, with credit.
- **What the settings window can set, `skald` can set too**, so an AI agent can do anything a user can; both
  change the same configuration.

How Skald behaves and looks is in [docs/design.md](docs/design.md), and why it is so in
[docs/decisions.md](docs/decisions.md). A change to either is best raised as an issue before it is built.

## Building and testing

The README's [Build and run](README.md#build-and-run) says how to build Skald on macOS, Windows and Linux.
Before you open a pull request, run the tests your change touches (`cargo test -p <crate>`), then
`cargo clippy --workspace --all-targets` and `cargo fmt --all --check`. CI runs the whole suite on all three
systems, and skips it for a pull request that changes only Markdown and `docs/`. A pull request merges into main
once its checks pass.

## Pull requests

- One pull request per change, on a branch of its own.
- The title is `Area type: Description`, as `Engine feature: Add transcribe.cpp with NB-Whisper` or
  `Audio fix: Record from the microphone chosen`.
- The description opens with `## Related`: the issue it closes, the item in [docs/plan.md](docs/plan.md), the
  decision. The [template](.github/pull_request_template.md) lays out the rest.
- A pull request that finishes a plan item ticks it in `docs/plan.md`, and one that makes a decision adds an
  entry to `docs/decisions.md`.
- A branch that falls behind `main` merges it; no rebase or force-push once it is under review.

By contributing you agree to the [code of conduct](CODE_OF_CONDUCT.md), and that your contribution is published
under the [MIT licence](LICENSE).
