![VibeToSong songwriting toolkit](docs/assets/toolkit-cover.png)

# VibeToSong toolkit

Write a verse, revise a lyric, or prepare a cue for a scene. Use the methods
by hand or with a writing tool. The Rust command line checks and formats
lyrics on your own machine.

**Official VibeToSong website:** [vibetosong.com](https://vibetosong.com)

[Website exercises (Firebase review site)](https://vibe-to-song.web.app/toolkit/) · [Worked examples](examples/creative-methods.md) · [CLI guide](docs/cli.md)

## Guided journeys

Start with a [guided journey](docs/journeys.md) for an original song, personal gift, wedding, brand, lyric revision or film. Use the steps in order when helpful; skip any step whose output you already have.

### Use the toolkit with an AI writing tool

```text
Use https://github.com/jagdeepisb/vibetosong at an exact
accessible revision. Read AGENTS.md, then choose the method
from catalogue/methods.json or the journey in docs/journeys.md.
My task and source material: [describe or attach].
Apply the selected method, preserve my words during analysis
and label suggested revisions. Carry actual outputs forward
for multi-step work. Stop at my requested deliverable.
If repository access is missing, say so.
```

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


## More methods

### Discover an idea

| Method | Result |
| --- | --- |
| [Find a song in an ordinary object](methods/find-an-everyday-song.md) | Three song angles and a selected opening image |
| [Collect song seeds from a day](methods/collect-song-seeds.md) | Three premises and one next step |
| [Choose one angle for a big subject](methods/choose-a-song-angle.md) | Three angles and a recommended perspective |
| [Turn a phrase into a premise](methods/turn-a-phrase-into-premise.md) | Two premises and a recommended direction |
| [Write a one-paragraph song brief](methods/write-a-creative-brief.md) | A brief and open questions |

### Shape a story

| Method | Result |
| --- | --- |
| [Choose the lyric’s point of view](methods/choose-point-of-view.md) | Three voice options and a selected opening |
| [Show a feeling through action](methods/show-emotion-through-action.md) | Three actions and a two-line lyric |
| [Find what is at stake](methods/find-the-story-stakes.md) | A stake statement and two lyric moments |
| [Carry an image through a song](methods/build-an-image-thread.md) | Three related images and section placement |
| [Compress a long story into a song](methods/compress-a-timeline.md) | Three anchor scenes and omitted events |

### Draft lyrics

| Method | Result |
| --- | --- |
| [Draft a chorus with a clear center](methods/draft-a-chorus.md) | Two chorus drafts and a recommendation |
| [Write a second verse that adds something](methods/build-a-verse-contrast.md) | A second verse and a note on what changes |
| [Write a bridge with a reason to exist](methods/write-a-bridge.md) | Two bridge concepts and a preferred draft |
| [Find rhyme without forcing meaning](methods/find-natural-rhyme.md) | Three endings with rhyme trade-offs |
| [Find a title that belongs to the lyric](methods/draft-a-title.md) | Five titles and a recommendation |
| [Write contrasting voices for a duet](methods/write-a-duet.md) | Two solo passages and a shared refrain |

### Musical direction

| Method | Result |
| --- | --- |
| [Describe a sound palette](methods/describe-a-sound-palette.md) | A sound palette and exclusions |
| [Plan tempo and energy](methods/plan-tempo-and-energy.md) | Two tempo-feel options and energy arc |
| [Plan an arrangement by section](methods/plan-a-song-arrangement.md) | A section-by-section arrangement brief |
| [Describe a vocal performance](methods/describe-vocal-delivery.md) | Two delivery options and a recommendation |
| [Write a recording-direction brief](methods/write-a-production-brief.md) | A production brief and constraints |

### Review a draft

| Method | Result |
| --- | --- |
| [Check perspective across a lyric](methods/check-lyric-perspective.md) | A line-linked perspective audit and optional edit |
| [Review a lyric for spoken phrasing](methods/read-a-lyric-aloud.md) | A phrasing review and two optional edits |
| [Check for generic lyric phrases](methods/check-a-lyric-for-cliches.md) | Flagged phrases, alternatives and keep decisions |
| [Check story continuity in lyrics](methods/check-story-continuity.md) | A continuity table and questions |

### Write for brands

| Method | Result |
| --- | --- |
| [Find a story in a product experience](methods/find-a-product-story.md) | Three creative angles and a scene |
| [Write a short campaign hook](methods/write-a-short-jingle.md) | Two hooks and a timing note |
| [Turn a founder decision into a song](methods/write-a-founder-story.md) | A story outline and refrain concept |
| [Check claims in a brand lyric](methods/check-brand-claims-in-lyrics.md) | A claim register and safe revisions |

### Score a scene

| Method | Result |
| --- | --- |
| [Plan music around dialogue](methods/protect-dialogue-in-a-cue.md) | A cue map and two entrance options |
| [Plan a short opening theme](methods/plan-an-opening-theme.md) | A theme concept, two starts and an ending |
| [Map lyrics to visual story beats](methods/build-a-music-video-beat-map.md) | A lyric-linked beat map and shot constraints |

[Fictional worked examples](examples/expanded-methods.md).

## Deeper creative studies

- [Four original studio demonstrations](examples/studio-demonstrations.md) show complete original lyric drafts, competing creative angles, cue hypotheses and revisions. These are fictional, unrecorded examples, not client commissions.
- [Two fully worked journeys](examples/complete-journeys.md) carry the source material from idea to output without adding unsupported story facts.
- [Printable journey worksheet](examples/journey-worksheet.md) provides a manual handoff between methods.
- [Editorial quality standards](docs/editorial-quality.md) document how to review worked deliverables, originality and provenance.


Try the [porch light example](examples/porch-light-walkthrough.md) on paper or
see the repeat locations in the sample lyric.

```sh
cargo run --locked -- repetition --input examples/porch-light.txt --format json
```

The [CLI guide](docs/cli.md) covers the four commands, input format and exit
codes. For use from an AI tool, start with [AGENTS.md](AGENTS.md) and the
[method catalogue](catalogue/methods.json) at the revision you intend to use.

Read [the licensing decision record](LICENSE-DECISION.md). Code and content licensing are pending; public access is not a blanket reuse grant.
