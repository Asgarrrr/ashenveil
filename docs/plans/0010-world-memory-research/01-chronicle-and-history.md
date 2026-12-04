# 01 — Chronicle and history

Status: research, 2026-12-04. Not a design. Nothing here is approved.
[n] refers to Sources, where each entry says "fetched" or "search summary
only". Reference games give mechanisms only, never names, lore or text.

## Question

How does a simulated world record its own past, so that the coarsest level
of detail ("history") holds the same events as full fidelity? How does that
past become readable inside the world, as chronicles (pillar 4)? This
dossier builds on `08-traces-and-deduction.md`. Dossier 08 covers what a
tile keeps. This one covers what the world keeps after the tile forgets.

## What the research says

**History theory: three forms of record.**

- Annals list events by year, with no link and no rank between them. A
  chronicle has a central subject but no closure: it simply stops. Only a
  history has closure and meaning (Hayden White, 1980) [34]. A raw event
  log is an annal. Nothing in the simulation turns it into a history.
- A story needs its events to have culminated. Ryan applies Danto's
  "narrative sentences": an event reads as a beginning only after its end
  exists [13]. A chronicle written during an event cannot know its meaning.
- Oral societies remember their origins and the recent past. The middle is
  forgotten or folded back into origins. The gap moves forward with each
  generation (Vansina's "floating gap") [35].
- Communicative memory spans 80 to 100 years, or 3 to 4 generations. It is
  informal and lives in people. Cultural memory is fixed in texts, icons,
  rituals and monuments. It needs institutions and specialized carriers
  (Assmann) [36].

**Narratology: what is worth telling.** Tellability is what makes a story
worth telling. It depends on significant or surprising incidents, after
Labov [37].

**Story sifting.**

- Ryan's curationist architecture names nine elements, among them a
  chronicler, a lossy chronicle, a story sifter, a narrativizer, a media
  experience and data bundles. The narrativizer recounts; it does not
  invent [13].
- Causal bookkeeping records contingency links as events occur. Ryan's
  earlier simulations lacked it [13]. A later one recorded it, which
  "greatly facilitated" automatic sifting; sifting does not require it
  [13]. A raw trace "will almost always lack story structure" [14].
- Sifting patterns are templates over event sequences. Sifting heuristics
  are policies, for example "favor improbable sequences" [13].
- Feedback curation mounts a story back into the world. Non-player
  characters can sift too; a story told becomes an event of a later story
  [13]. The approach is "overgenerate and curate" [15].
- Kreminski's Felt matches an ordered event sequence, other events allowed
  in between. Reflection actions create motive tokens that later actions
  consume, which writes causal links as a side effect [17].
- Select the Unexpected scores a match by the frequency of its properties
  among all matches of its pattern; lower is more surprising. One pattern
  can yield tens of thousands of matches. Three raters agreed with it in
  38 of 45 cases; the authors call this tentative [16].
- Winnow sifts incrementally: partial matches advance with each event [18].

**Event sourcing.**

- A system that stores events can rebuild any past state, answer temporal
  queries and take snapshots. Replay is hard when code changes [32].
- Log compaction keeps at least the last value per key. It limits history
  per key, not the number of keys [33].
- Dossier 09 adds the largest cost: schema evolution of stored events.

## What shipped games did

**Dwarf Fortress: simulate, then record.**

- The historical event structures are the same in every mode. Some modes
  record more detail [1].
- Generation from one seed can run to year 110, or stop at 100 and let the
  player play the rest. Both histories stay nearly identical until the
  player intervenes [1].
- Where generation stops, existing historical figures fill the roles [1].
- A world produces 500,000 to 1,000,000 historical events, by Tarn Adams.
  Nobody reads them all. Legends mode composes events into small stories.
  Zach Adams gives "about 10,000" historical figures, without certainty [2].
- Wildlife stays abstract until an animal gets a name, for example by
  killing a dwarf. A named creature becomes a historical figure [3][4]. A
  setting caps living historical figures; another culls minor ones [8].
- Size: a long world's XML export can reach a gigabyte or more [5]. A
  browser tool reports exports over 400 MB, needing "approx twice the
  amount of memory", not stated as twice the file size [6]. One player's
  100-year world held 17,489 historical figures [7].
- Generation length defaults to 250 years, within 2 to 10,000. Rejection
  parameters discard worlds that fail criteria [8].
- Books store events, knowledge and art. Historical figures write them at
  generation; scholars write them in play; travellers carry them [9].
  Engravings depict events [9]. Knowledge spreads by books, observation,
  rumors and apprenticeship [10]. Players report about one book per 1 to 2
  years from a fortress's own scholars [41].
- Early descriptive features failed as story catalysts. They had no link
  to mechanics or player choices. Taverns and libraries had an outsized
  effect on emergent narrative [11].

**Caves of Qud sultans: generate a text, then back-fill.**

- The paper aims to "simulate historical accounts", not a world [19].
- Five generated rulers plus a fixed sixth. Each gets 10 to 22 events,
  usually 11 to 14. The history ends in a death event, which a later event
  can reverse [42].
- The event is chosen first. Its cause is then read from the ruler's state.
  When no cause exists, the generator alters state to create one [19]. The
  wording "the effect causes the cause": unverified; the spot-check could
  not read the paper's body.
- Shrines, paintings and engravings are generated as players explore. Each
  depicts one account chosen at random [19]. Characters share accounts.
  A journal sorts them by date [19].
- Future work named: conflicting accounts from different perspectives [19].
- Here, a shrine generated near the player is a trace made for the player,
  which dossier 08 forbids. Text fixed at world generation is allowed.
- Grinblat contrasts it with Dwarf Fortress. There, events are "newsworthy"
  picks from a larger pool, linked by the simulation's own logic [12].

**Ultima Ratio Regum: generated at world generation, method unclear.**

- History reaches the player through locals, libraries, books, altars,
  graves, sarcophagi and pottery. Generators run in a fixed order under
  consistency rules [21].
- About 2,000 years of history and about 40 civilizations [22].
- All books exist from world generation, so puzzles can point to pages
  [23]. Statues link to historical figures [24].
- Whether history is simulated year by year: not found.

**Talk of the Town: simulate the past, back-fill the beliefs.**

- World generation simulates 140 years of a town of 300 to 500 people.
  Knowledge is not simulated then; it is implanted at the end, for speed
  [25].
- A belief keeps its owner, subject, value, sources, evidence, strength
  and accuracy. Evidence has eleven types, among them observation,
  confabulation, lie, mutation and forgetting. Each inhabitant holds 800 to
  1,200 belief facets [25].
- A related game showed too many misremembered addresses; the team lowered
  the mutation rate [25]. Much knowledge is hair colors, "not very prone"
  to intrigue [15].

**Other records.**

- A strategy game's dynasty chronicle records births, marriages, wars and
  deaths in period prose. It exports to text. It is a UI log, not an object
  in the world [26]. A successor's chronicle: not found.
- RimWorld art stores a seed and a reference to a "tale". Its description
  is generated from that tale [27]. Old tales expire; a few kinds are
  permanent [28]. One report: art lost its tale when the pawn involved was
  cleaned from memory [28]. Expiry numbers: not found.
- Dark Souls bloodstains replay the last seconds before a player's death.
  A small header is kept apart from the bulky replay, fetched on demand
  [29][30]. Players faked clusters of bloodstains [29].
- Rain World saves per region only living creatures and used items [31].
- Kenshi off-screen history: nothing beyond dossier 07.

## Candidate mechanics

Fields follow the bestiary README. "Integers" adds determinism and size.

### 1. The record is a by-product of an effect

**Rule.** `apply` writes one record per notable effect, after resolution.
A record holds its kind, time, place, the identities involved and up to two
cause links: ids of earlier records that made this one possible. A death
links the wound that caused it; the wound links the attack. Records are
never edited. A trace of dossier 08 holds a record id, not a copy of truth.
**Parameters.** Per record kind: which identities it names.
**Sign.** None by itself. It feeds every other sign below.
**Coarser level of detail.** A coarse resolution writes the same record
kinds. Writing consumes no draw, so odds cannot change.
**Integers.** Kind u16, time u64, place u32, four identity ids, two cause
ids: 62 bytes, padded to 64 (arithmetic, unmeasured). Ids follow apply
order, which is deterministic. Ids are never reused (ADR 0001).
**Cost and risk.** At 64 bytes, a million records take 64 MB (arithmetic).
That is the order of a long Dwarf Fortress world [2]. Schema evolution is
the main risk (09).
**Precedent.** Shared event structures [1]; causal bookkeeping [13][14].

### 2. Invariant kinds and fine-only kinds

**Rule.** Each record kind declares whether every level writes it. Death,
birth, wound by an identified entity, den founded: invariant. A single
step or parry: fine-only. A rule may read invariant kinds only. Fine-only
kinds feed traces and the player's view.
**Parameters.** None per entity. One flag per kind.
**Sign.** Precision differs by level, as pillar 2 allows: near the player
the record says where each blow landed.
**Coarser level of detail.** By construction: a creature never acts on a
record its level could not write. This is the record form of the
10-synthesis rule that rules read only data every level writes.
**Integers.** One flag per kind.
**Cost and risk.** A test must check that rules read only invariant kinds.
**Precedent.** "Some modes record more detail" [1]. The read rule: new.

### 3. Notability by identity, with compaction

**Rule.** A record persists past an age horizon only if it names an
identified entity (dossier 07, M6) or is a death. Others fold into counts
per region, kind and period, then disappear. An identity keeps its latest
state, its death and its notable records forever.
**Parameters.** Per species: whether a kill makes the killer identified.
**Sign.** Named creatures appear in tales. Unnamed ones survive only as
counts: "many herd animals died that season".
**Coarser level of detail.** Compaction depends on age, never on level. A
region the player saw and one the player never saw keep the same kinds.
**Integers.** One u32 counter per region, kind and folded period.
**Cost and risk.** The identified set only grows (07), so storage grows
with identities. A budget per century is needed.
**Precedent.** Kill grants a name [3][4]; culling [8]; compaction [33].

### 4. The witnessed chronicle (seed a, improved)

**Seed.** An in-world author writes from its own perception. Chronicles
can disagree; the player triangulates. The simulation never lies.
**Challenge.** Talk of the Town reaches disagreement through mutation and
confabulation [25]. Both invent: confabulation draws from a distribution,
not from the past. Mutation needed tuning after players saw too many
errors [25]. Second, triangulation needs two authors on one event; sparse
authors make it rare.
**Rule, improved.** A carrier (carving, grave, tale) holds entries. An
entry is a record id plus a mask of the fields its author perceived: who,
what, where, order. An inference ("the one seen near the corpse killed
it") is allowed only as an entry that lists its evidence record ids.
Disagreement arises from masks and inferences only. Rejected: mutation,
confabulation, lies. A lie is an act with a motive and needs its design.
**Parameters.** Per author: senses (dossier 08), what it values (kin,
deaths, own deeds).
**Sign.** "The carving shows the beast and the dead, not the slayer." Two
graves name different killers; one names its evidence.
**Coarser level of detail.** The author's perception at coarse level is
the hard point. Coarse perception must use invariant kinds only (2).
**Integers.** Entry: record id u64, mask u8, author id u64. A carrier
holds at most 8 entries: under 140 bytes (arithmetic).
**Cost and risk.** Perception is evaluated when the author acts, not later.
**Precedent.** Partial [9][19][25]. Disagreement from perception masks only,
with no mutation: new, speculation.

### 5. The sifter as courier (seed b, improved)

**Seed.** The sifter never invents. It only picks which true past event
reaches the player, and through which object.
**Challenge.** Pillar 2 lets the game choose what the player learns. But
if the sifter picks what an author carves, a creature that reads the
carving acts on that choice: the sifter changes what happens.
**Rule, improved.** Split it in two.
- In-world selection is an author's rule (4). It runs at every level with
  keyed draws. It is simulation, not sifting.
- The player sifter is downstream of every rule. It ranks carriers and
  tellers the character already perceives. Its output reaches the
  character's view only, never a creature or another character.
It scores a candidate by summed frequency counts of its properties, as in
[16], with integers. Lowest wins; ties go to the lowest record id. It
prefers closed chains, whose last cause link ends in a death [13].
**Parameters.** None per entity. Properties are record kinds and links.
**Sign.** The teller the character asks speaks of the strangest true
death nearby.
**Coarser level of detail.** It reads invariant kinds only (2).
**Integers.** Counters per property, updated on write, as in [18].
**Cost and risk.** The "only the character's view" boundary needs a test.
**Precedent.** [13][16][18]. The boundary: new.

### 6. The floating gap

**Rule.** A tale lives in a creature or character as a belief entry, with
a generation count. Telling it to someone of a later generation increments
the count. Beyond a limit it is no longer told. Durable carriers
(carvings, graves) are exempt and last until destroyed.
**Parameters.** Per species: generation limit, whether it tells tales.
**Sign.** Elders know the last decades. Carvings know the founding. The
middle is missing, and the gap moves (Vansina) [35][36].
**Coarser level of detail.** A count and a comparison, at every level.
**Integers.** Count u8 per entry.
**Cost and risk.** The limit could hide the very past a lineage needs.
**Precedent.** Theory [35][36]. In a game: new, speculation.

### 7. The grave as a record

**Rule.** A burial is an action by an entity that knew the dead. It makes
a grave: the identity of the dead, the death record id, and the burier's
mask (4). The corpse expires (dossier 08); the grave stays.
**Parameters.** Per species: whether it buries, and whom.
**Sign.** A row of graves dates a lineage. An empty "how" field means the
burier did not witness the death.
**Coarser level of detail.** A burial is an invariant kind.
**Integers.** Grave: two ids, one mask: 17 bytes (arithmetic).
**Cost and risk.** Answers two open questions of the death design: what a
corpse tells, and corpses without bound.
**Precedent.** Graves as carriers of history [21]. Mask: new.

### 8. Inheritance through a carrier

**Rule.** An heir starts with no knowledge of the predecessor's past. It
learns it only through carriers in the world: a tale told during life, a
grave, a carving left behind. What passes, passes through the world
(death design, rule 15).
**Parameters.** Per character: which carriers it made in life.
**Sign.** The heir visits the grave to learn how the parent died.
**Coarser level of detail.** The ellipsis (10,000 time units) runs at any
level; carriers made before it persist.
**Integers.** Ids only.
**Cost and risk.** It may feel punitive; a tale told before death helps.
**Precedent.** Not found. New, speculation.

## Minimal version for the first cast

The first cast has no author species. Authors, sifter, graves and the
floating gap wait for characters other than the player. Build only:

1. Record kinds: death, wound by an identified entity, birth, den founded,
   den abandoned. All invariant. One cause link per wound and death.
2. Notability by identity (3), with no compaction yet.
3. Extend the level-equivalence experiment of 10-synthesis: the same seeds
   must give the same invariant records at tile grain and coarse grain.
4. A corpse holds its death record id; perception shows the fields of
   dossier 08 only.

## Interfaces with the other layers

- ADR 0001: `apply` is the only write path; ids are never reused. A
  journal comes cheap. The record store is that journal, filtered.
- Dossier 07: M6 decides notability. Level 3 is the compacted store.
- Dossier 08: a trace holds a record id. Perception reads trace fields.
- Dossier 09: effects are the one stream; records are a store fed by it.
- Death design: corpse, grave, ellipsis, rule 15.
- Keyed draws (ADR 0006): author selection uses its own purpose. The
  player sifter uses no draw.
- Brainstorm 0003: F2 (a chronicle names a dead entity forever) and F3
  (identity is granted, as for historical figures).

## Cautions and dissent

- Volume is not story. Nobody reads a million events [2]. Players remember
  a handful [38]. Legends reads as "dry" to some [39].
- Story needs a link to mechanics. Descriptive features without one failed
  as catalysts [11].
- Back-filled history reads as noise to some players: rulers as "random
  weirdos" whose stories do not matter beyond sites and relics [20].
- A record is a weapon. Players faked bloodstain clusters [29].
- References break. Art lost its tale when a pawn was cleaned up [28]. Ids
  never reused (ADR 0001) avoid this; compaction must not drop a record a
  carrier points to.
- Sifting evidence is thin: 45 judgments by three raters [16].
- Revealing the big picture as a reward may beat revealing all [40].

## Open questions for the human

1. Notability: which kinds survive forever, and who sets the threshold?
2. Pre-history: simulate it at world generation, as Dwarf Fortress does,
   or generate it as text? Pillar 2 allows both at generation. Only the
   first gives a past made by the same rules as the present.
3. May an author be wrong only through perception and inference, or also
   through memory decay and lies?
4. Does a record outlive every carrier that holds it?
5. Storage budget per century of world time?
6. May the player sifter use surprise, or only recency and kinship?
7. Is a journal UI allowed, given pillar 4? Qud added one because players
   could not hold accounts in mind [19].
8. Policy for stored records across versions (schema evolution).

## Sources

1. https://www.gamedeveloper.com/programming/how-tarn-adams-upgraded-and-optimized-dwarf-fortress-for-its-official-steam-release — fetched
2. https://gamerant.com/dwarf-fortress-interview-evolution-after-release/ — fetched
3. https://dwarffortresswiki.org/index.php/Historical_figure — search summary only (fetch refused, 429)
4. https://dwarffortresswiki.org/index.php/DF2014:Name — search summary only
5. https://dwarffortresswiki.org/index.php/XML_dump — search summary only
6. https://github.com/robertjanetzko/LegendsBrowser — search summary only; fetched by the spot-check
7. https://renegadeoctopus.wordpress.com/2016/06/13/dwarf-fortress-week-legends/ — search summary only
8. https://dwarffortresswiki.org/index.php/Advanced_world_generation — search summary only
9. https://dwarffortresswiki.org/index.php/Book — search summary only
10. https://dwarffortresswiki.org/index.php/Knowledge — search summary only
11. https://library.oapen.org/bitstream/handle/20.500.12657/49637/9783839453452.pdf — search summary only
12. https://media.gdcvault.com/gdc2018/presentations/Grinblat_Jason_Procedurally_Generating_History.pdf — fetched
13. https://jamesryan.computer/thesis/05-refining-emergent-narrative.md — fetched
14. https://escholarship.org/content/qt1340j5h2/qt1340j5h2.pdf — search summary only
15. https://emshort.blog/2019/05/28/curating-simulated-storyworlds-james-ryan-ch-6f/ — fetched
16. https://mkremins.github.io/publications/StU_ICIDS2022.pdf — fetched
17. https://mkremins.github.io/publications/Felt_SimpleStorySifter/ — fetched
18. https://ojs.aaai.org/index.php/AIIDE/article/view/18903 and https://github.com/mkremins/winnow — search summary only (fetch refused)
19. https://freeholdgames.com/papers/Generation_of_mythic_biographies_in_Cavesofqud.pdf — fetched
20. https://steamcommunity.com/app/333640/discussions/0/4624727344207160308/ — fetched
21. https://www.gamedeveloper.com/design/the-10-year-journey-of-ultima-ratio-regum-the-culture-generating-roguelike — fetched
22. https://www.cs.kent.ac.uk/events/2015/AISB2015/allThePDFFiles_AISB_2015/AIGames.pdf — search summary only
23. https://www.markrjohnsongames.com/2025/03/15/ultima-ratio-regum-0-11-update-31-continuing-notes-continuing-books/ — search summary only
24. https://www.markrjohnsongames.com/2023/07/12/ultima-ratio-regum-0-11-update-6-relics-lands-and-statues/ — search summary only
25. https://jamesryan.computer/papers/2017_ryan_simulating_character_knowledge_phenomena_in_talk_of_the_town.pdf — fetched
26. https://ck2.paradoxwikis.com/Charlemagne — search summary only (fetch failed)
27. https://steamcommunity.com/app/294100/discussions/0/1643170903484501774/ — search summary only
28. https://github.com/pengin0503/Rimworld-Statistics/issues/393 — search summary only
29. https://darksouls.fandom.com/wiki/Bloodstain and https://www.giantbomb.com/bloodstain/3015-9479/ — search summary only
30. https://timleonard.uk/2022/06/18/reverse-engineering-dark-souls-3-networking-part-6 — search summary only
31. https://rainworld.miraheze.org/wiki/Technical_Glossary/Abstractization — search summary only
32. https://martinfowler.com/eaaDev/EventSourcing.html — fetched
33. https://www.conduktor.io/kafka/kafka-topic-configuration-log-compaction — search summary only
34. https://mgaggi.wordpress.com/2013/09/16/hayden-whites-the-value-of-narrativity-in-the-representation-of-reality/ — search summary only
35. https://pueaa.unam.mx/uploads/materials/Jan-M.-Vansina.pdf — search summary only
36. https://www.gshdl-intern.uni-kiel.de/de/lectureexchange/concepts-of-memory-culture/handouts/handout_-jan-assmann — fetched
37. http://lhn.sub.uni-hamburg.de/index.php/Tellability.html — search summary only
38. https://steamcommunity.com/app/975370/discussions/0/5570437336436974214/?ctp=6 — search summary only
39. https://themadwelshman.com/exploring-dwarf-fortress-legends-mode/ — search summary only
40. https://big-owl-interactive.itch.io/glorious-dawn/devlog/194325/weekly-update-6-1182020 — search summary only
41. https://steamcommunity.com/app/975370/discussions/0/4629232886909803404/ and https://steamcommunity.com/app/975370/discussions/0/5943121463503842997/ — search summary only
42. https://wiki.cavesofqud.com/wiki/Sultan_histories — fetched by the spot-check