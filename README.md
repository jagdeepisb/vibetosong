# VibeToSong toolkit

Reusable methods and a local lyric-checking command line for songwriters and
editing tools. This repository is a private review of the toolkit. The studio
website maintains its own customer exercises and commission brief.

## Choose a method

| To do | Method | What you leave with |
| --- | --- | --- |
| Start from a single memory | [Draft from a scene](methods/draft-from-a-scene.md) | Four lines and a possible chorus line |
| Try two voices for the same listener | [Compare hooks for one listener](methods/compare-hooks-for-one-listener.md) | Two hooks and a recommendation |
| Show what changes in a story | [Build a lyric turn](methods/build-a-lyric-turn.md) | Two short verses and a possible turn line |
| Decide where a cue should enter | [Place music in a scene](methods/place-music-in-a-scene.md) | A cue note and a proposed entry |
| Revise one line while keeping the voice | [Revise a specific line](methods/revise-a-specific-line.md) | Two alternatives and a recommendation |
| Clarify the job of each section | [Map the sections of a lyric](methods/map-lyric-sections.md) | A source-linked section map and one possible change |
| Decide whether a repeat earns its place | [Read for repetition](methods/read-for-repetition.md) | A list of deliberate and questionable repeats |
| Make an existing draft easier to hand off | [Prepare a clean lyric sheet](methods/prepare-lyric-sheet.md) | A clean lyric sheet and a separate list of editing questions |

The [catalogue](catalogue/methods.json) describes the inputs, outputs, supported
tools and manual fallbacks. The five creative methods can be followed by hand
or by an AI tool with permission to read the files and need no CLI. See the
[creative examples](examples/creative-methods.md), or try the
[fictional lyric](examples/porch-light.txt) with the
[analysis walkthrough](examples/porch-light-walkthrough.md).

## Run the CLI

Review the source at one revision. Install Rust 1.85 or later from the official
Rust distribution. Cargo installs dependencies from the committed lockfile at
build time. The resulting executable reads a local file or stdin and writes to
stdout. It has no network calls, telemetry or credential requirements.

```sh
cargo build --locked
cargo run --locked -- parse --input examples/porch-light.txt --format json
cargo run --locked -- repetition --input examples/porch-light.txt --format json
cargo run --locked -- validate --input examples/porch-light.txt --require Chorus --format json
cargo run --locked -- format --input examples/porch-light.txt --style plain
```

Use one standalone bracketed label per section, such as `[Verse 1]` or
`[Chorus]`. Expand repeated choruses in the lyric if you want the tool to compare
the text. A cue like `[Chorus ×2]` is a literal label. Blank lines do not split a
section. The parser keeps unlabeled opening lines as a block and reports them.
It reports questionable bracket syntax rather than guessing what it meant.

- `parse` returns labels, lines and 1-based source locations. Empty input returns
  an empty result with a warning.
- `repetition` counts lyric words and lines and lists repeated lines and whole
  labeled blocks. It ignores case and treats punctuation as word boundaries.
  Lines with no letters or digits count as lyric lines but are skipped for
  repeat matching. Labels are excluded from word counts. There is no
  dictionary, script-specific segmentation or Unicode normalization.
- `validate` reports empty sections, malformed bracket headings and missing
  named sections. Use `--require` more than once if needed. A required section
  must contain a line. Names are matched ignoring case and runs of whitespace.
  An unlabeled lyric can pass when no specific labels are required.
- `format` writes plain bracketed lyrics with one blank line between sections,
  trimming surrounding whitespace. It leaves punctuation and words alone.

Outputs are UTF-8. Input is capped at 256 KiB. The analysis commands use a
[versioned JSON envelope](schemas/cli-result.schema.json). Exit code 0 means the
command completed, 1 means validation failed and 2 means the command could not
run. Command errors use the same envelope, even for `format`.

The tools preserve multilingual text. Frequency results are rough for languages
that use combining marks or do not separate words with spaces. The toolkit
does not infer rhyme, meter, pronunciation, song duration or artistic quality.

## Check the toolkit

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For agent use, read [AGENTS.md](AGENTS.md) and the relevant method. Public
distribution and code and content licensing are pending owner approval.
