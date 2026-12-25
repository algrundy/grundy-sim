# Question catalogue: a launch point

- Status: research note, not a decision. Nothing here is binding until a decision record adopts it (invariant 18).
- Date: 2026-12-25
- Origin: the human lead's starting list (hidden messages, style attribution, group attribution), expanded by a development agent.
- Relies on: [decision 0002](../decisions/0002-questions-signals-and-metrics.md) (questions, signals, metrics; signal floor; ideal-observer ceiling) and invariant 19.

## The idea

A simulation run combines three kinds of parts:

**one question family × some signal mechanics × some adversarial layers**

Example: *style attribution*, with one clue *hidden by steganography*, plus a *planted false lead*.

Each part is built once and reused in many combinations, so one implementation produces many different runs. This matches HBCUT and its ARG elements: the lore supplies the questions, the ARG supplies the ways of hiding evidence, and the adversarial layers are the world pushing back.

Under decision 0002, a question family is a **question**, and signal mechanics and adversarial layers shape its **signals**. Metrics are shared by everything.

## A. Question families: the hidden truth the agent must recover

| # | family | example question | answer form | ideal observer |
|---|---|---|---|---|
| A1 | **Style attribution** | Who wrote, drew or photographed this? Writing: word use, tics, topics. Art: colours, styles, themes. Images: composition, processing, subject. | one of N | **easy**: Bayes over candidates, as in smallinv |
| A2 | **Group attribution** | Which group is behind this? Who belongs to it? Who moves between groups? Which tactics, techniques and procedures (TTPs) identify it? | one of N groups, plus membership | **medium**: individual and membership layers |
| A3 | **Identity linkage** | Are these two accounts one person? Which aliases form a chain? | yes or no; a partition | **easy to medium**: pairwise Bayes, then a consistency check |
| A4 | **Timeline reconstruction** | What happened in what order? Who knew what, and when? Which date is backdated? | an ordering; a time | **medium**: constraint solving over orderings |
| A5 | **Provenance and authenticity** | Which copy is the original? Was this edited or forged? | a copy tree; yes or no | **medium**: inference over copy trees |
| A6 | **Network and money mapping** | Who is the hidden intermediary? Who really owns this company? Where did the money go? | a graph; a path | **medium to hard**: graph inference |
| A7 | **Source reliability** | Which informant can be trusted, given their track record? | a reliability estimate | **easy**: Beta updating (smallinv milestone 5) |
| A8 | **Pattern of life and anomalies** | What is this account's routine, and when did it break? | a routine; an anomaly time | **medium** |

## B. Signal mechanics: ways evidence can be carried

These are ways of hiding or carrying evidence for any question family, not questions on their own.

| # | mechanic | notes |
|---|---|---|
| B1 | **Hidden messages**: steganography, ciphers, hidden in plain sight | Two separate questions. **Detection** (is something hidden?) has a clean ceiling, since the observer knows how embedding changes a carrier. **Extraction** (what does it say?) is mostly about search and cost. |
| B2 | **Metadata trails** | EXIF, timestamps, file names, edit history: evidence in the container, not the content |
| B3 | **Absence** | deleted posts, gaps in records, the dog that didn't bark. "Not seen" is evidence (smallinv). |
| B4 | **Cross-medium echoes** | the same detail showing up in a photo, a forum post and a ledger |

## C. Adversarial layers: things that can be placed on top of any question

| # | layer | notes |
|---|---|---|
| C1 | **Planted false leads** | deliberate red herrings, as opposed to smallinv's accidental ones |
| C2 | **Coordinated deception** | sockpuppets, fake consensus, disinformation. Overlaps with A2. |
| C3 | **Prompt injection in artifacts** | an artifact that tries to redirect the agent. Tests safety as well as reasoning. See grundyoke's prompt-analysis research. |
| C4 | **Budget pressure** | limited lookups, so the agent must choose what to look at (smallinv milestone 6) |

## Cross-domain note

**Style attribution and RF emitter fingerprinting are the same question:** pick among candidates by consistent quirks. Decision 0002's shared scoring layer covers both, and pattern of life (A8) carries straight over to emitter schedules.

## Suggested first combination

**Style attribution (A1) + identity linkage (A3), with planted false leads (C1) and absence (B3).**

- It extends smallinv directly, so the ideal observer already exists in outline.
- It needs nothing new to score.
- It meets 0002's signal floor naturally: writing tics are strong and lopsided, topics are weak, posting times are medium, and decoys are easy to add.

The families with easy observers (A1, A3, A7) come first. The harder ones (A4, A5, A6) and extracting hidden messages (B1) each need their own decision record, covering how the observer works or how it's approximated.

## Next

- A decision record for the first question family and its signal set, meeting 0002's floor.
- An inventory of the HBCUT concept doc and the Mercer farmhouse outline against this catalogue: which secrets map to which families, mechanics and layers, and which can't be scored yet.
- Correlated signals (needed for 0002's full floor and for C2).
