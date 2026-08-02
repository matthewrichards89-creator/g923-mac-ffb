# Credits

## Author

**Cesar Ovilla** — reverse engineering, architecture, testing against real hardware (Mac mini M4 + Logitech G923 Xbox variant).

## Pair programming

Built in pair-programming with [Claude](https://claude.com/claude-code) (Anthropic). The assistant helped with protocol decoding, Rust scaffolding, and iterating on the FFB tuning. Every quirk listed in the README was validated on real hardware — not assumed.

## G920 support and environmental feedback

**Matthew Richards** ([@matthewrichards89-creator](https://github.com/matthewrichards89-creator)) — real-hardware G920 testing on macOS, effect evaluation, accessibility feedback, and tuning of the strong environmental profile for ETS2.

The G920 compatibility changes, beginner launcher workflow, and configurable road texture, suspension bumps, landing impacts, inferred collision impulses, and braking feedback were developed in pair-programming sessions with **ChatGPT by OpenAI**. Matthew performed the physical hardware validation and directed the tuning; ChatGPT assisted with code implementation, diagnostics, documentation, and safety checks.

This fork preserves Cesar Ovilla's original Git history and authorship. It does not claim ownership of the upstream work.

## Licensing note

At the time this fork was prepared, the upstream repository did not include a licence file. Forking preserves attribution and history on GitHub, but no additional licence is asserted here. Anyone wishing to redistribute or reuse the code beyond GitHub's fork mechanism should obtain clarification from the upstream author.

## Protocol references

- [hid-logitech-hidpp.c](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-logitech-hidpp.c) — Linux kernel HID++ driver
- [new-lg4ff](https://github.com/berarma/new-lg4ff) — classic FFB driver for Linux
- [fffb](https://github.com/eddieavd/fffb) — FFB for G29/G923 PS on macOS (architectural inspiration)
- [SDL3 PR #11598](https://github.com/libsdl-org/SDL/pull/11598) — classic FFB in SDL3
