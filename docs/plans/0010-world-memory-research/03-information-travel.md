# 03 — Information travel

Research dossier, 2026-12-04. Not a design. Nothing here is approved.
Working names, not glossary entries: *news* (a record of an event that an
entity holds without having perceived the event), *carrier* (what moves a
news: an entity, a sound, an object), *teller* (the entity a news came
from), *hand* (the count of tellings between the witness and the holder;
the witness holds it at hand 0). Tags: **[F#]** fetched and read, **[S#]**
search summary only. A claim with no tag is my reasoning. Dossier 08 owns
traces, information that stays in place. This dossier owns information
that moves.

## Question

How does word of an event reach an entity that did not perceive it, with
delay and distortion, at every level of detail, and stay deterministic?

| Sub-question | Answered in |
|---|---|
| 1. Talk of the Town: model, spread, mutation | Science: knowledge models |
| 2. Shipped games: who learns what, what broke | Shipped games |
| 3. Smallest rule to learn a harm not sensed | Science: animals; mechanic 1 |
| 4. Integer models, same odds per level | Science: diffusion; mechanic 4 |
| 5. Degradation that stays deterministic | Science: retelling; mechanic 5 |
| 6. When rumor reads as noise or cheating | Cautions and dissent |

## What the science says

### Animals: signals that carry a harm

- **Calls name a class.** Vervet monkeys give distinct alarms to leopards,
  eagles and snakes. Played back with no predator, each call alone set off
  its own escape [S11]. Later work found the calls less specific than their
  labels; the broad classes hold [S11].
- **Calls grade danger.** Chickadee mobbing calls vary with predator size
  across 15 predator species; small agile predators get more "dee" notes
  [S12]. Nuthatches eavesdrop and answer the high-threat version harder
  [S12].
- **Eavesdropping is mostly learned.** Fairy-wrens learned to treat a new
  sound as an alarm in two days of training [S13]. Birds also learn a new
  alarm by hearing it next to alarms they know, with no predator seen
  [S13]. Listeners often ignore an alarm where its species is absent [S13].
- **Enemy recognition passes by watching.** A blackbird that saw another
  mob an object then mobbed it alone, even a harmless bird or a bottle. The
  response passed along a chain of at least six birds [S14]. Taped mobbing
  calls also taught it, probably less strongly than a live mobber [S14].
- **Second-hand knowledge is coarser.** Crows trapped by a masked person
  told dangerous from neutral masks better than crows that learned it
  socially. It passed between peers and from parents to young [S15].
- **A harm can broadcast itself.** Over 60 aquatic species release or answer
  an alarm cue from damaged skin [S16]. Minnows learn a predator's odor
  from the alarm cue of minnows in its diet [S16]. The injury emits the cue;
  no one decides to warn.
- **Flight is contagious.** In schools of about 150 fish, who saw whom
  predicted who startled next; a fractional contagion fit best [S18].
  Copied flight makes false alarms: one sandpiper study counted 4.5 to 6.8
  false alarms per real one, fewer when flight cost more [S19].
- **Marks carry identity without the owner.** Under scent matching, an
  intruder compares a mark with the animal it meets [S17]. A mark stays put,
  so dossier 08 owns it.

### Knowledge models

- **Talk of the Town, data model.** A belief facet holds owner, subject,
  facet type, value, predecessor facet, evidence list, parent facets (the
  beliefs in other characters it came from), strength and accuracy [F1].
  Evidence has 12 types in five groups: origination (observation,
  reflection, examination, transference, confabulation, lie, implant),
  propagation (statement, eavesdropping), reinforcement (declaration),
  deterioration (mutation) and termination (forgetting) [F1][S1].
- **Talk of the Town, dynamics.** Strength is the sum of evidence strengths,
  which decay with time. A told belief also weighs the teller's strength and
  affinity [F1]. Conversation picks the most salient subjects [F1].
  Mutation follows an authored graph of state changes. Weak beliefs and
  volatile facets (whereabouts) mutate more than stable ones (first name)
  [F1]. A lie is origination, not propagation [F1].
- **Talk of the Town, cost.** A town of a few hundred characters took
  several hours to simulate in full, so the shipped version implants
  beliefs one week before the end [F1]. "Gigabytes of memory": unverified,
  not seen on the spot-check. It keeps no causal
  bookkeeping [F1].

### Diffusion models

- **Rumor as epidemic.** Daley and Kendall split a population into
  ignorants, spreaders and stiflers. A spreader stops once it meets someone
  who knows. From one spreader, about 20% of a large, well-mixed population
  never hears the rumor [S20]. The rumor ends with no timer.
- **Gossip protocols.** Demers and others spread updates by random pairs:
  push, pull or both [S21]. Rumor mongering leaves a residue of sites never
  reached; they back it with periodic full exchange [S21]. A deletion
  cannot spread by silence: it needs a "death certificate" that spreads
  like an update [S21].
- **Threshold and cascade.** Granovetter gives each individual a threshold
  on the "number or proportion of others" in its group who act [S22]. The
  form that counts neighbors is the later network version [S22]. In the
  independent cascade, each newly active node gets one chance per neighbor
  [S22]. The result equals reachability in a graph whose edges are fixed
  live or blocked in advance [F7]. That the order of attempts then does not
  matter is my reasoning; [F7] does not state it. SIR differs: a node retries
  each round until it recovers [F7]. A time-delayed cascade exists [S23].

### Retelling

- **Leveling.** Allport and Postman passed stories along chains. Over 11
  experiments, about 70% of details disappeared [S24]. Kept details gain
  weight (sharpening), and the story bends toward the teller's expectations
  (assimilation) [S24]. Natural rumors do not always shrink [S24].
- **Loss climbs a hierarchy.** In transmission chains, low-level actions
  became high-level summaries, generation after generation [S25]. Social
  information passed better than equivalent non-social facts [S26].
- **Which field goes first is open.** Hovland held that the source is
  forgotten before the content [S27]. A direct test over a week found no
  faster loss of the source [S27]. A study that ranks who, where, when and
  what: not found.

## What shipped games did

- **Dwarf Fortress.** Witnesses create reports that later become rumors
  [F2]. The 2016 dev log raises a worry: a witness who sees only part of a
  sequence "might think you are stealing" a returned object [F2]. That is
  a developer's concern, not shipped behavior. Knowledge of an artifact's
  place has six levels, from holding it to no idea. It fades over weeks
  and years and merges by time stamp [F2]. Tavern patrons carry rumors
  between sites [F2].
  The developer found non-player rumors messier than expected [F2]. News of
  a deed spreads village to village by importance, over a day or two to a
  week [S2]. No false rumor spreads, except about secret identities [S2].
  The player asks, tells and brags [S2]. Identity was meant to survive as
  rumors fade [S3].
- **Talk of the Town and Bad News.** The player meets the town's knowledge
  only through conversation [F1]. The Dwarf Fortress designer warned that
  fallibility can look like a bug unless shown with care [F1].
- **Shadows of Doubt.** The city records who saw whom, when and where; the
  developer calls the volume huge [F4]. Memories grow fuzzier [F4]. Players
  report witnesses who recall one trait, and a bug where a "last seen" time
  shows the current time [S10]. "Right now nobody lies" describes an early
  build, and lying was planned [F4]. That citizens cannot lie in the
  shipped game rests on Steam threads only: unverified [S10].
- **Caves of Qud.** Gossip is an item traded in the water ritual; wanted
  gossip raises standing with a faction by 100 [F5]. Killing a creature one
  shared water with costs 90 to 110 standing with every faction [F5]. Neither
  wiki page names a witness [F5][F6]: the news looks global and instant.
- **Crusader Kings III.** A secret is known per character. Random events or a
  spymaster's task reveal it; the finder exposes it or blackmails [S9]. The
  discovery has no carrier in the world.
- **Thief.** Guards share sense links by speech and by sight, with a
  designer cap on how far knowledge spreads [F3]. When an object leaves a
  guard's view, the guard gets limited "free knowledge" of its path [F3].
  Pillar 2 forbids that kind of help.
- **Oblivion, Skyrim, Kenshi.** Oblivion guards learned of crimes no one
  saw; players called them psychic, and a mod fixed it [S6]. Skyrim made
  witnesses report, horses included; killing them could clear a bounty,
  yet players still report psychic guards [S5]. Kenshi guards must
  recognize a wanted character, and a player still reports a "telepathic"
  bounty [S7].
- **Kingdom Come: Deliverance.** A witness runs to the authorities, and the
  player can stop it on the way [S8]. Players report the bounty notice
  appears at once, on arrival or never [S8]. An unshown delay reads as a
  bug.

## Candidate mechanics

### 1. Second-hand harm from a perceived death

**Rule.** A creature that senses the death of a member of its own species,
struck by an entity it also senses, gains a memory of a harm by the
striker's species. It is marked second-hand and lasts a shorter duration.
This is the smallest rule that answers sub-question 3. The senses already
give a death within reach and the striker's tile and species (creature
behavior, rule 15). It needs no new sense, no new action and no draw. ADR
0007, clause 5, allows it: the rule writes what the entity perceives then.
**Parameters.** Second-hand duration (species); learns from kin deaths, on
or off. **Sign.** A creature that never met a character warns at it on
sight, near a corpse of its kind. **Coarser level.** Deterministic given
who senses whom. It inherits the far-world co-presence problem (dossier 10,
objection 1) and adds none. **Integers and storage.** One flag beside each
memory of a harm, which is one per species already. **Risk.** The glossary
defines a memory of a harm as what an entity keeps of an attack on it.
**Precedent.** Science [S14][S15][S16]. Shipped for wild creatures: not
found.

### 2. Warn and flight as teachers (seed 2, examined)

**Rule.** An entity that perceives a warn by species A at species B, and
whose species reads A, gains a second-hand memory of a harm by B. Flight
does the same once flight exists. Hand counts the steps from the harmed
entity. A memory never refreshes from a signal of equal or higher hand, so
two warners cannot keep each other alarmed forever. Beyond the species'
maximum hand, nothing is learned.
**Challenge of the seed.** Regard is a kind, not a quantity, so "weaker"
needs a meaning. Proposal: a second-hand threat opens the band and never
the critical zone. On hearsay a creature warns and holds; only a harm makes
it charge. That split is itself a readable sign. "Shorter" becomes duration
shifted right by the hand.
**Parameters.** Species read (its own first; others learned, as in [S13]);
maximum hand; shift per hand. **Sign.** Warns that ripple ahead of the
character through a group; a hearsay creature warns but never closes.
**Coarser level.** As mechanic 1. **Integers.** `duration >> hand`.
**Risk.** Warn cascades with no cause are false alarms [S19]: honest, but
possibly noise. **Precedent.** Thief shares guard awareness [F3]. A regard
taught by a perceived warn, shipped: not found. The hearsay band is new,
speculation.

### 3. A news with a chain of tellers (seed 1, examined) — new, speculation

**Rule.** For entities that tell (characters, later peoples). A news is a
record in the holder's own state: event key, kind, subject, place, time, a
precision rung per field, hand, teller identity, time heard. Telling is an
action with a cost. The listener perceives it as a perceived change, and a
rule writes the record (clause 5). The holder keeps only its immediate
teller. The chain lives in the world, one link per holder: the player asks
"who told you?" and walks to the next link. A chain breaks honestly: a
teller died (its corpse remains), forgot, or left. Two copies of one event
merge: keep each field's finer rung and the lower hand, as Dwarf Fortress
merges by time stamp [F2].
**Challenge of the seed.** A record that carries its whole chain grows
without bound and turns each holder into an archive. One link per holder
is constant size, and "no carrier, no news" then holds by construction:
every link is a telling some entity perceived.
**Parameters.** Capacity K; telling cost; kinds a species tells; a
credulity threshold (mechanic 4). **Sign.** The telling, perceived; the
named teller. **Coarser level.** Mechanic 4. **Storage.** K fixed records;
evict the highest hand, then the oldest. About 40 bytes per record (my
arithmetic). **Precedent.** Talk of the Town stores parent facets [F1]. A
player walking the chain in play: not found.

### 4. One fixed threshold per listener; contact is the only variable

**Rule.** No draw per contact. A listener accepts a news when its weight
(a function of hand and of the regard toward the teller's species) reaches
the listener's credulity threshold. The threshold is drawn once, at
creation, as in Granovetter [S22]. A teller stops telling a news after it
tells someone who already knew it (Daley and Kendall) [S20]. The spread
then ends with no clock, and leaves gaps. Arrival time is the sum of the
carriers' travel along the first chain that delivers it; the scheduler
holds it as a pending arrival.
**Why.** With a draw per contact (SIR), the outcome depends on how many
contacts each level simulates. With one fixed draw per listener, the
outcome depends only on who met whom, at every level. ADR 0006 holds as
written: one draw per entity, one purpose, index 0. The live-edge variant
([F7]: one draw per news and listener) needs a pair as subject, which ADR
0006 lists as a revisit.
**Parameters.** Credulity threshold; stop rule on or off. **Sign.** Gaps:
some hamlets never heard. **Integers.** Comparisons; route costs.
**Storage.** One integer per entity. **Risk.** The 20% gap holds for a
well-mixed population, not measured on a map. Contacts at a coarse level
stay the open problem. **Precedent.** Models [S20][S21][S22]. Used for
level-of-detail parity: new, speculation.

### 5. Retelling as a precision ladder — new, speculation

**Rule.** Each field holds a rung in a fixed hierarchy. Who: identity,
then species, then "something". Where: tile, then chunk, then region.
When: time, then "N days before the telling", then "recent" or "old".
What: outcome, then kind (harm, death), then "trouble". Each telling lowers
one rung of one field, in an order the teller's species sets. A lower rung
replaces a value by its parent; it never invents one. A value is false only
through a lie (origination by a liar) or a partial witness. The partial
witness is my reasoning: the dev log raises it only as a worry [F2]. The
shipped norm is that no false rumor spreads, except about secret
identities [S2].
**Default order, argued.** When first, since absolute time becomes relative
at the first telling. Then where, then who. What goes last, since the gist
is what sharpening keeps [S24][S25]. Dissent: Dwarf Fortress chose to keep
identity [S3], and identity is what a reputation needs. No study ranks the
fields [S27].
**Parameters.** Order of loss; rungs lost per telling. **Sign.** The player
compares tellers: a precise one stands near the witness. **Coarser level.**
No draw: the rungs are a pure function of the witness record and the
tellers on the chain, so every level gives the same record. **Integers and
storage.** Four rungs of two bits. **Precedent.** Six levels for one field
[F2]; a random mutation graph that can lie [F1]. Never false, deterministic,
per field: not found.

### 6. The reputation front (seed 3, examined) — new, speculation

**Rule.** No global reputation. What a place knows of a character is what
the entities there hold. A news moves only with an entity that moves and
arrives when it arrives. The player can outrun it (be faster), intercept it
(stop the carrier) or ride ahead (arrive first and tell a version, with the
character as teller: an origination others can trace).
**Challenge of the seed.** Interception makes killing witnesses the best
answer, as Skyrim and KCD players found [S5][S8]. In this model that act is
an event with its own witnesses and its own front: honest, but the human
must accept the play style. A front no one sees reads as cheating [S7][S8],
so the sign is mandatory.
**Parameters.** Carrier speed; kinds it tells; telling cost. **Sign.** A
gate guard who does not know yet; a traveller ahead on the road; a telling
the character overhears. **Coarser level.** A carrier's trip is one pending
arrival with an integer delay: route cost over speed. **Precedent.** Delay
by distance [S2]; a running witness [S8]. A front the player races and
reads: not found.

### 7. The ellipsis as a news window — new, speculation

**Rule.** No new rule: mechanics 1 to 6 run during the ellipsis. The
death spreads from its witnesses while no one plays. The stranger arrives
where the death is known in some places only, and learns how its
predecessor died only from a witness or a teller. **Sign.** A creature that
saw its kin killed warns the stranger at once. **Why.** Death rule 15 names
"a witness" among what passes; this gives the witness a voice, and partly
answers "what a corpse tells". **Precedent.** Not found.

### 8. Carriers where nobody speaks

**Rule.** A death or a fight emits a sound: the noise flood of dossier 03.
A hearer gains a news at hand 0, coarse: where is a tile, what is "fight",
who is unknown. Gathering scavengers (dossier 04, mechanic 6) are a moving
sign. A written object carries a news whose teller is its writer. No draw;
loudness and hearing threshold are per-entity integers. **Sign.**
Creatures turn toward a fight out of sight. **Precedent.** Noise floods
(dossier 03); a bard carrying a book about his village [F2].

## Minimal version for the first cast

- Mechanic 1 alone, then mechanic 2 with maximum hand 1, own species only.
- No telling: the first cast holds no teller. Mechanics 3 to 6 wait.
- Test: on a fixed seed, a creature that saw a kill warns the stranger on
  first sight. Measure whether a player can say why.

## Interfaces with the other layers

- **Creature behavior.** Rules 11 to 13 (memory of a harm), 15 (a death
  sensed), 29 and 30 (the warn as a perceived outcome).
- **Death.** Rules 12 and 15: a witness is the carrier those rules name.
- **ADR 0006.** Mechanic 4 fits as written; its live-edge variant needs a
  pair as subject. **ADR 0007.** Clause 5 licenses every write here.
- **Dossiers 03 and 04.** Group memory (03, mechanic 7) and eavesdroppers
  (04, mechanic 6) become mechanic 2; the noise flood feeds mechanic 8.
- **Dossier 08.** A corpse and a mark stay put; a news moves. A written
  object is a carrier, not a trace.
- **Dossiers 07 and 09.** Contact at a coarse level is the one variable
  left; everything above it is level-invariant.

## Cautions and dissent

- **Patent facts, not advice.** US 10,926,179 claims, in outline, a change
  of a second non-player character's parameters after an event between the
  avatar and a first one (dossier 03, [F13] there). Mechanics 1, 2 and 7 have
  that outline when the striker is a character. A lawyer's reading comes
  before any design.
- **Noise.** Dwarf Fortress players call crowded talk a chore, and stale
  rumors of empty lairs read as broken quests [S4]. Fallibility can read as
  a bug [F1]. A news with no reason to act on it is clutter.
- **Cheating, perceived.** Psychic guards broke trust [S5][S6][S7]. Even an
  honest delay reads as a bug when shown inconsistently [S8]. Rule: no news
  without a perceivable carrier or telling.
- **Randomness that lies.** Talk of the Town mutation invents values [F1];
  Crusader Kings reveals secrets by a roll [S9]. Both break "a trace comes
  only from a real past event".
- **Cost.** See [F1] and [F4]. Store only what a holder perceived or was
  told, K records per entity, no global log.
- **Loops and thin evidence.** Repetition makes a told lie believed [F1];
  mechanic 2 needs its no-refresh rule. The order of loss is unsourced;
  natural rumors sometimes grow [S24].

## Open questions for the human

1. Does a second-hand harm amend "memory of a harm", or take a new term?
2. On hearsay, does a creature warn and never charge (mechanic 2)?
3. Fixed thresholds per listener (ADR 0006 as is), or one draw per news
   and listener (a pair as subject, an ADR change)?
4. Which field does a retelling lose first? Who last, or who first?
5. May a character lie? A lie is an origination that others can trace.
6. Is killing a witness an acceptable answer to a reputation front?
7. A patent reading before mechanics 1, 2 or 7 enter a design?
8. Does a character perceive a telling it overhears between two others?

## Sources

Fetched:

- [F1] Ryan, thesis ch. 9: https://jamesryan.computer/thesis/09-talk-of-the-town.md
- [F2] Bay 12 dev log 2016: http://www.bay12games.com/dwarves/dev_2016.html
- [F3] Thief senses: https://www.gamedeveloper.com/programming/building-an-ai-sensory-system-examining-the-design-of-i-thief-the-dark-project-i-
- [F4] Shadows of Doubt devblog 2: https://colepowered.com/shadows-of-doubt-devblog-2-finding-the-game/
- [F5] https://wiki.cavesofqud.com/wiki/Water_ritual
- [F6] https://wiki.cavesofqud.com/wiki/Reputation
- [F7] IC against SIR: https://arxiv.org/html/2408.11470

Search summary only:

- [S1] Ryan and Mateas, Game AI Pro 3, ch. 37 (PDF unreadable): https://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter37_Simulating_Character_Knowledge_Phenomena_in_Talk_of_the_Town.pdf
- [S2] https://dwarffortresswiki.org/index.php/Rumor (fetch refused, 429); the spot-check read it at web.archive.org/web/20260819044542/https://dwarffortresswiki.org/index.php/Rumor
- [S3] Bay 12 dev log 2017: http://www.bay12games.com/dwarves/dev_2017.html
- [S4] https://steamcommunity.com/app/975370/discussions/0/4353368554006641968/
- [S5] https://en.uesp.net/wiki/Skyrim:Crime ; https://www.gamesas.com/guards-this-game-are-dumb-and-omniscient-the-same-time-t274395.html
- [S6] https://en.uesp.net/wiki/Oblivion:Crime ; https://www.nexusmods.com/oblivion/mods/5524
- [S7] https://steamcommunity.com/app/233860/discussions/2/1776010325109195208/
- [S8] https://kingdomcomedeliverance.wiki.fextralife.com/Crime+System
- [S9] https://ck3.paradoxwikis.com/Hooks ; https://www.pcinvasion.com/crusader-kings-3-intrigue-schemes-hooks-secrets/
- [S10] https://steamcommunity.com/app/986130/discussions/0/3833172420317344261/ ; https://steamcommunity.com/app/986130/discussions/0/4034728517973888271/
- [S11] Seyfarth, Cheney, Marler 1980: https://www.semanticscholar.org/paper/Monkey-responses-to-three-different-alarm-calls:-of-Seyfarth-Cheney/1aa290ee20ca207ce65c09d1a58d0cca44606223 ; https://www.nature.com/articles/srep13220
- [S12] Templeton et al. 2005: https://www.science.org/doi/10.1126/science.1108841 ; https://www.npr.org/templates/story/story.php?storyId=9004706
- [S13] Magrath et al. 2015: https://onlinelibrary.wiley.com/doi/abs/10.1111/brv.12122 ; https://www.cell.com/current-biology/fulltext/S0960-9822(15)00722-8 ; https://www.cell.com/current-biology/fulltext/S0960-9822(18)30775-9
- [S14] Curio et al. 1978: https://www.science.org/doi/10.1126/science.202.4370.899 ; https://www.sciencedirect.com/science/article/abs/pii/S0003347280801102
- [S15] Cornell et al. 2012: https://royalsocietypublishing.org/doi/10.1098/rspb.2011.0957 (fetch refused, 403)
- [S16] Chivers and Smith 1998: https://www.semanticscholar.org/paper/Chemical-alarm-signalling-in-aquatic-predator-prey-Chivers-Smith/431383fc399faf396bd085092bb3a76709f7ebc4 ; Mathis and Smith 1993: https://bearworks.missouristate.edu/articles-cnas/2263/
- [S17] Gosling 1982: https://onlinelibrary.wiley.com/doi/abs/10.1111/j.1439-0310.1982.tb00492.x
- [S18] Rosenthal et al. 2015: https://www.pnas.org/doi/10.1073/pnas.1420068112
- [S19] Gray et al. 2023: https://onlinelibrary.wiley.com/doi/full/10.1111/brv.12932
- [S20] Daley-Kendall, Sudbury: https://arxiv.org/html/2006.07992
- [S21] Demers et al. 1987: https://www.cs.cornell.edu/courses/cs6452/2012sp/papers/demers-epidemic.pdf
- [S22] Granovetter 1978, Kempe et al. 2003: https://arxiv.org/pdf/1604.05490 ; https://www.cs.cornell.edu/home/kleinber/kdd03-inf.pdf (PDF unreadable); threshold wording per https://en.wikipedia.org/wiki/Threshold_model
- [S23] Time-delayed cascade: https://arxiv.org/pdf/1204.3074
- [S24] Allport and Postman 1947: https://www.encyclopedia.com/social-sciences-and-law/sociology-and-social-reform/sociology-general-terms-and-concepts/rumor ; https://en.wikipedia.org/wiki/Rumor
- [S25] Mesoudi and Whiten 2004: https://www.semanticscholar.org/paper/The-Hierarchical-Transformation-of-Event-Knowledge-Mesoudi-Whiten/77ac6ba7447b558c138ba0b096a5ea9f53d14869
- [S26] Mesoudi, Whiten, Dunbar 2006: https://onlinelibrary.wiley.com/doi/full/10.1348/000712605X85871
- [S27] Pratkanis et al. 1988 (Hovland): https://faculty.washington.edu/agg/pdf/Pratkanis&GLB.JPSP.1988.pdf ; Bornstein and LeCompte 1995: https://digitalcommons.unl.edu/cgi/viewcontent.cgi?params=%2Fcontext%2Fpsychfacpub%2Farticle%2F1326%2F&path_info=Bornstein_PBR_1995_Comparison_of_item.pdf
