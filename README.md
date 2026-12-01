![VibeToSong songwriting toolkit](docs/assets/toolkit-cover.png)

# VibeToSong toolkit

Write a verse, revise a lyric, or prepare a cue for a scene. Use the methods
by hand or with a writing tool. The Rust command line checks and formats
lyrics on your own machine.

[Website exercises](https://vibe-to-song.web.app/toolkit/) · [Worked examples](examples/creative-methods.md) · [CLI guide](docs/cli.md)

## Write or revise

| Start here | What you’ll finish with |
| --- | --- |
| [Draft from a scene](methods/draft-from-a-scene.md) | A four-line verse and a possible chorus line |
| [Compare hooks for one listener](methods/compare-hooks-for-one-listener.md) | Two hooks in different voices and a reason to choose one |
| [Build a lyric turn](methods/build-a-lyric-turn.md) | Two verses that show what changes, with an optional line between them |
| [Place music in a scene](methods/place-music-in-a-scene.md) | A cue note for the first sound, first vocal and exit |
| [Revise a specific line](methods/revise-a-specific-line.md) | Two alternatives and a note on what to keep |

## Review a draft

| Start here | What you’ll finish with |
| --- | --- |
| [Map the sections of a lyric](methods/map-lyric-sections.md) | A map of what each section does and one transition to examine |
| [Read for repetition](methods/read-for-repetition.md) | A record of repeats and what changes around them |
| [Prepare a clean lyric sheet](methods/prepare-lyric-sheet.md) | A clean copy and a separate list of questions |

Try the [porch light example](examples/porch-light-walkthrough.md) on paper or
see the repeat locations in the sample lyric.

```sh
cargo run --locked -- repetition --input examples/porch-light.txt --format json
```

The [CLI guide](docs/cli.md) covers the four commands, input format and exit
codes. For use from an AI tool, start with [AGENTS.md](AGENTS.md) and the
[method catalogue](catalogue/methods.json) at the revision you intend to use.

Code and content licensing are pending.
