# 06 — Decision

## Question

Which mechanism turns needs, senses, memory, bonds and place into one action
each time the scheduler makes a creature due? The behavior must be credible
and stable. A player must read it without a UI readout. The mechanism must use
integers and seeded randomness only, stay cheap, and explain itself to a
developer.

Working names in this dossier, not glossary entries: a *drive* is one reason
to act (safety, young, hunger, territory, rest). An *intention* is the drive
and target a creature holds across several turns. A *display* is an action
whose only effect is a perceived change that announces an intention.

Source tags: `[Sn]` points to the source list. `[U]` marks an unverified
claim.

## What the science says

- **Classical models.** Lorenz and Tinbergen proposed the innate releasing
  mechanism; Lorenz added a "psychohydraulic" model. Both are now regarded as
  outdated for their energy-flow metaphor [S9]. Tinbergen's hierarchy of
  instinct centres: no source fetched [U].
- **Tyrrell (1993).** He built a simulated animal environment and tested the
  drive model, Lorenz's hydraulic model and Maes's spreading activation
  network. He then proposed a new mechanism [S8]. Reported outcome: his
  free-flow hierarchy came first. Its assets were free information flow,
  combination of evidence and compromise candidates [S18, S21]. Bryson's
  slides add that the two simple models were "hard to beat" and that Maes's
  network scaled poorly [S20]. Tyrrell's 1994 paper blames central design
  features of Maes's network [S19]; a fetched page repeats that critique [S10].
- **Bryson (2000).** A reactive hierarchy with sequences scored significantly
  better than Tyrrell's best fully parallel mechanism. She argues that full
  reactivity costs more than it returns [S22]. The two comparisons agree on
  hierarchy. They disagree on how much parallel scoring a hierarchy needs.
- **Persistence.** Blumberg uses mutual inhibition between behaviors: a larger
  gain gives a stickier behavior. A "level of interest" decays while a
  behavior runs, so another takes its turn (time-sharing) [S23]. Rohlfshagen
  and Bryson's flexible latching switches a drive on at one threshold and off
  at another. An interruption triggers a re-evaluation of the latch. In a
  follow-up, static latches gave high agent deaths under interruption [S24].
- **Escape is economic.** Flight starts where the benefit of flight exceeds
  its cost [S11]. Flight distance changes with distance to refuge, habituation,
  arousal, social context and the predator's approach direction [S11, S12].
  Hediger separated flight distance (the escape boundary) from critical
  distance (the attack boundary) [S12, uncited in the article]. A cornered
  animal attacking inside its critical distance is the usual reading [U].
- **Displacement activity.** An animal with two strong, conflicting drives
  performs an unrelated act. Birds peck at grass when unsure whether to attack
  or flee. Tinbergen and Kortlandt described it in 1940 [S13].
- **Honest signals.** Cheetahs abandon more hunts when a gazelle stots, and
  kill less often when they chase one. FitzGibbon and Fanshawe call stotting
  an honest signal of condition. Caro holds that the evidence supports only
  "you are detected" [S14]. Hasson explains pursuit-deterrent signals by a
  shared gain from information [S25].

## What shipped games did

- **Halo 2** [S1]. A behavior graph of about 50 behaviors. Children compete
  through a binary relevancy test and a prioritized list. Graded scores were
  rejected: with twenty or more choices they are "almost impossible" to
  balance. Events insert *stimulus behaviors* for one or two seconds. A
  stated goal: an untrained observer can guess the AI's state. Costs: about
  10,350 parameters, tamed by inheritance between character files. Styles
  (lists of allowed behaviors) are "very dangerous": a bad one leaves no
  behavior to run. The Flood swarm needed its own graph.
- **Infinite Axis Utility System** [S2, S26]. A behavior's score is the
  product of its considerations; one zero vetoes it. The highest score wins,
  or a weighted draw among the top few. The last choice gets a flat 25%
  bonus. Reported pitfall: choices that are consistent but "too subtle" to
  read.
- **Dual utility** [S27]. Each option has a rank and a weight. Only the top
  rank survives, then weights far below the best are cut, then a weighted
  draw decides. The cut exists because a pure weighted draw sometimes picks a
  stupid option. Zoo Tycoon 2 animals are the cited use.
- **The Sims** [S3, S28]. A need combined with an object's score chooses the
  action. The Sims 3 draws from a Boltzmann distribution whose temperature
  rises as the Sim does badly [S3, secondary]. One paper reports a draw among
  the four best objects [S28].
- **RimWorld** [S4]. A think tree walks its children in priority order; the
  first giver that returns a valid job wins. A second, constant tree runs
  every 30 ticks and can override the job. Community advice: keep that tree
  interruptible and stateless.
- **Rain World** [S5, S6, S7]. Each utility module returns a score; the
  highest takes control. A relation has a type and an intensity (Eats 80%,
  Afraid 50%) and routes the other creature to a prey, threat or rival
  tracker. Some species use fixed scores (White Lizard lurk: 50%). In the
  early devlog, a creature ignores sounds during a known chase, and stops
  "as if listening" when it hears one.
- **F.E.A.R. (GOAP)** [S15]. About 70 goals and 120 actions, yet plans were
  typically one or two actions long. Constant replanning cost time: rats kept
  replanning after the player left. Planners assume only the planner changes
  the world. Adoption has fallen in favor of HTN.
- **Directors** [S16, S29, S30]. Alien: Isolation's director knows both
  positions and hints an area to the creature. A menace gauge sends it away at
  a threshold. Left 4 Dead cycles build-up, peak, fade and relax on an
  intensity estimate. A reception study reports players debating whether the
  Alien plays fair [S30].
- **Testing** [S17, S31, S32]. Factorio tests end to end through the input
  layer and covers each bug by a test before the fix. A survey shows a suite,
  probably Sea of Thieves', made mostly of small actor-level tests [S31]. One
  hobby report: an emergent trap passed every unit test; the proposed answer
  is long headless runs with run-level invariants [S32].
- **Dropped leads.** Red Dead Redemption 2: no primary source found. Halo 3
  objectives direct squads, not one creature [S33].

## Candidate mechanics

### M1. Drive ladder with latches

- **Rule.** Each drive has a rank, fixed per species. A drive switches on when
  its need crosses an on-threshold and stays on until it falls below an
  off-threshold. The highest-ranked active drive owns the turn. Only that
  drive proposes actions.
- **Parameters.** Rank order per species. On and off thresholds per entity.
- **Sign.** A change of owning drive is the event that fires a display (M5).
- **Coarser level.** Pure integer comparisons on needs, with no draw. The
  same needs give the same owner at any level.
- **Integers.** Comparisons only.
- **Cost and risk.** O(drives). Rigid: no compromise between drives, which is
  Tyrrell's objection. A badly placed threshold starves a low drive.
- **Precedent.** Shipped: Halo 2, RimWorld. Research: POSH, flexible latching.

### M2. Dual-utility choice in integers

- **Rule.** Inside the owning drive, each offer gets a weight: the product of
  up to four considerations. Each consideration is a score from 0 to 1000,
  read from an integer lookup curve. Offers below a set fraction of the best
  weight are cut. One seeded draw picks among the rest in proportion.
- **Parameters.** Curve tables per species. Cut fraction. Temperament scales
  the fear and boldness considerations per entity.
- **Sign.** None alone.
- **Coarser level.** The same weights and one draw. Coarser offers (regions,
  not tiles) need a proof that odds match; layer 7 owns it.
- **Integers.** Four factors reach 10^12 at most, so products and their sum
  are exact in `u64`. Pad a missing consideration with 1000; no compensation
  factor is needed. The draw is `next_u64` modulo the total. The modulo bias
  stays below one in a million [U, own arithmetic].
- **Cost and risk.** O(offers × considerations). Heavy tuning. Subtle
  choices do not read.
- **Precedent.** Shipped in floats: Zoo Tycoon 2, ArenaNet. The integer form
  is new: no source found.

### M3. Intention with commitment and typed interrupts

- **Rule.** A creature holds one intention: drive, target, start time. When
  due, it first checks a closed list of interrupts: a hit taken, an entity
  crossing a distance of M4, target lost, need satisfied. With no interrupt it
  keeps the intention and picks the offer that advances it. It decides again
  when the intention ends, an interrupt fires, or a minimum hold has passed.
  The held intention then gets a bonus of one quarter.
- **Parameters.** Minimum hold and give-up time per drive, in time units, per
  entity.
- **Sign.** Stability. A creature that stalks keeps stalking.
- **Coarser level.** An intention is the natural step of a coarser level:
  "hunt for N time units" resolves at once. Odds hold only if that step
  derives from the level 0 rule.
- **Integers.** Time units; bonus is `weight + weight / 4`.
- **Cost and risk.** One component. Too long a hold and the creature ignores
  a new danger (static latching). Too short and it oscillates.
- **Precedent.** Shipped: 25% momentum, Halo 2 stimulus behaviors, RimWorld
  jobs. Research: flexible latching.

### M4. Regard distances

- **Rule.** For each perceived entity, the regard and a few distances give an
  appraisal. Beyond alert distance: nothing. Inside it: watch. A threat inside
  flight distance: flee if a way out exists. A threat inside critical
  distance, or no way out: attack. Prey inside pursuit distance: hunt, when
  hunger owns the turn. The situation shifts the distances: refuge near, young
  near, a wound, group size.
- **Parameters.** Regard per species pair. Alert, flight, critical and pursuit
  distances per regard, deviated per individual. A timid herbivore has a long
  flight distance and a critical distance of 1. A being hostile by nature has
  a flight distance of 0 and a critical distance equal to its alert distance.
  A mother measures her critical distance from her young.
- **Sign.** The distance at which a creature lifts its head, backs off or
  charges. The number never appears; the pattern does.
- **Coarser level.** The same integer thresholds on a coarser distance.
  Precision drops; the rule does not.
- **Integers.** Chebyshev tile distance, since a diagonal move costs the same.
- **Cost and risk.** O(perceived entities). A hard threshold invites edge
  play: a character dancing one tile outside. Context modifiers soften it.
- **Precedent.** Ethology for the distances. Rain World for typed relations
  with intensity. One distance rule that covers all hostility is new.

### M5. Display before the act

- **Rule.** The first action of a new intention aimed at another entity is a
  display: a costed action whose outcome is a perceived change (stare, raised
  hackles, alarm call). The attack comes only if the intention survives to the
  next turn. A species may skip the display toward a regard it ambushes. A
  prey's "seen you" display lowers an ambusher's hunt weight.
- **Parameters.** Display base cost per drive. Ambush flag per regard.
  Deterrence multiplier.
- **Sign.** This is the sign. It is honest by construction: only a held
  intention emits it. No rule emits a display for a player.
- **Coarser level.** The same cost in time units and the same deterrence
  multiplier, so hunts are abandoned at the same odds.
- **Integers.** Time units and a multiplier out of 1000.
- **Cost and risk.** One action. The target gains a turn, which lowers
  danger. An ambusher needs its sign elsewhere (layer 8).
- **Precedent.** Halo 2's observer goal, Rain World's listening pause, the
  stotting evidence. As a turn-based rule: new [U].

### M6. Displacement on a near tie

- **Rule.** When the two best appraisals differ by less than a margin, the
  creature performs a short unrelated action (groom, paw the ground), then
  decides again.
- **Parameters.** Margin per entity; a bold creature has a small one.
- **Sign.** Indecision becomes visible: it has not chosen yet.
- **Coarser level.** The same comparison and the same cost.
- **Integers.** `|a − b| × 1000 < margin × max(a, b)`.
- **Cost and risk.** Trivial. It can read as an idle bug. Cap the repeats.
- **Precedent.** Ethology only. No game precedent found: new.

### M7. Decision record

- **Rule.** `choose` returns the action and a record: active drives, owner,
  best offers with weights, interrupt fired, draw. The same code path builds
  both. The record is derivable, never saved, never sent to a player.
- **Parameters.** None.
- **Sign.** None for the player. It answers the developer's "why".
- **Coarser level.** One record shape at every level, so a test can compare
  decision distributions between levels.
- **Integers.** Plain data.
- **Cost and risk.** An allocation per decision.
- **Precedent.** Halo 2 used impulses for logging [S1]. Property tests over
  the record are new: the action is always an offer; same inputs, same action;
  no new intention before the minimum hold without an interrupt; more hunger
  never lowers feeding.

## Minimal version for the first cast

Use M1, M3, M4, M5 and M7. Skip M2: inside a drive, take the offer that best
closes or opens the distance, and break ties with one even draw, as the wander
does today. Add M6 only if play shows oscillation on a tie line.

| Role | Drives, by rank | Distances |
|---|---|---|
| Herbivore | safety, hunger, roam | long flight, critical 1 |
| Predator with den | young, safety, hunger, rest | critical measured from young |
| Being hostile by nature | attack, roam | flight 0, critical = alert |

## Interfaces with the other layers

- **1, species.** Supplies the regard table, the distances and temperament.
- **2, needs.** Supplies each drive's level and thresholds.
- **3, senses and memory.** `choose` reads only the creature's perception and
  its own components (ADR 0001, point 4). Appraisals run on remembered
  entities too.
- **4, bonds.** Young create a drive and move the critical distance.
- **5, space.** A den is a refuge that shortens flight distance.
- **7, level of detail.** The intention is the candidate coarse step.
- **8, traces.** Displays and abandoned hunts are real events that can leave
  traces.
- **9, architecture.** One creature controller replaces the wander and the
  aggression. The intention is a component of the closed schema.

## Cautions and dissent

- "One mechanism, parameters only" has a shipped counterexample: the Flood
  needed its own graph [S1]. The being hostile by nature is the test case.
- Per-entity parameters multiply. Halo 2 reached about 10,350 numbers [S1].
- Graded scores across many choices were judged unbalanceable [S1]. This
  argues for ranks first and weights only inside a rank.
- Planners buy little here: shipped plans were one or two actions long [S15].
- The Tyrrell and Bryson results are search summaries only. Treat them as
  weak evidence.
- A director solves pacing, relief and a threat that loses the player [S16].
  An honest system must get these from satiation, give-up times, decaying
  interest and information. World generation may still choose where dens sit.
- Today's code ties rules to controllers, and attack rule 13 forbids a
  creature from attacking a creature. Both conflict with the brainstorm
  decisions.
- Limits: three PDF sources were unreadable. The search budget ran out
  before the Tinbergen and Sims primary sources were checked.

## Open questions for the human

1. Is a seeded draw wanted inside decisions, or only to break exact ties?
2. Does every species pay a display turn, the being hostile by nature included?
3. What does a character perceive as disposition once hostility is a situation?
4. Does the being hostile by nature ever flee, or is its flight distance 0 for good?
5. Is commitment counted in time units or in turns?
6. May the decision record exist in release builds, or in tests only?
7. Do you approve amending attack rule 13 and merging the two controllers?

## Sources

Fetched:

- S1. Isla, "Handling Complexity in the Halo 2 AI". https://www.gamedeveloper.com/programming/gdc-2005-proceeding-handling-complexity-in-the-i-halo-2-i-ai
- S2. Curvature wiki, "Utility Theory Crash Course". https://github.com/apoch/curvature/wiki/Utility-Theory-Crash-Course
- S3. Wikipedia, "Utility system". https://en.wikipedia.org/wiki/Utility_system
- S4. RimWorld AI tutorial, part 1. https://github-wiki-see.page/m/CBornholdt/RimWorld-AI-Tutorial/wiki/Part-1---Introduction
- S5. Rain World wiki, user draft, "Artificial intelligence". https://rainworld.miraheze.org/wiki/User:Alphappy/Artificial_intelligence
- S6. Rain World wiki, user draft, "Behaviors". https://rainworld.miraheze.org/wiki/User:Alphappy/Live/Behaviors
- S7. Rain World devlog archive, first 100,000 characters only. https://candlesign.github.io/Rain-World-Devlog/Full%20devlog
- S8. Tyrrell, thesis record and abstract. https://era.ed.ac.uk/handle/1842/20257
- S9. Wikipedia, "Action selection". https://en.wikipedia.org/wiki/Action_selection
- S10. Wikipedia, "Winner-take-all in action selection". https://en.wikipedia.org/wiki/Winner-take-all_in_action_selection
- S11. Wikipedia, "Escape distance". https://en.wikipedia.org/wiki/Escape_distance
- S12. Wikipedia, "Flight zone". https://en.wikipedia.org/wiki/Flight_zone
- S13. Wikipedia, "Displacement activity". https://en.wikipedia.org/wiki/Displacement_activity
- S14. Wikipedia, "Stotting". https://en.wikipedia.org/wiki/Stotting
- S15. "Building the AI of F.E.A.R. with Goal Oriented Action Planning". https://www.gamedeveloper.com/design/building-the-ai-of-f-e-a-r-with-goal-oriented-action-planning
- S16. Thompson, "Revisiting the AI of Alien: Isolation". https://www.gamedeveloper.com/design/revisiting-the-ai-of-alien-isolation
- S17. Factorio Friday Facts 366. https://www.factorio.com/blog/post/fff-366

Search summary only:

- S18. Tyrrell, "The Use of Hierarchies for Action Selection" (fetch refused). https://journals.sagepub.com/doi/10.1177/105971239300100401
- S19. Tyrrell, "An Evaluation of Maes's Bottom-Up Mechanism". https://doi.org/10.1177/105971239400200401
- S20. Bryson, workshop slides. https://www.princeton.edu/~yael/NIPSWorkshop/BrysonSlides.pdf
- S21. de Sevin, EPFL thesis. https://infoscience.epfl.ch/server/api/core/bitstreams/f0f74d44-4b38-4eb4-a291-daa50ef46321/content
- S22. Bryson, "Hierarchy and Sequence vs. Full Parallelism in Action Selection" (record fetched, no abstract). https://researchportal.bath.ac.uk/en/publications/hierarchy-and-sequence-vs-full-parallelism-in-action-selection/
- S23. Blumberg, thesis and Hamsterdam paper (PDF unreadable). https://characters.media.mit.edu/Theses/blumberg_phd.pdf and https://characters.media.mit.edu/Papers/sab94.pdf
- S24. Rohlfshagen and Bryson, "Flexible Latching" (fetch refused); Gaudl and Bryson follow-up. https://link.springer.com/article/10.1007/s12559-010-9057-0 and https://swen.interactions.se/research/papers/2018-CognitiveSystems-ExtendedRamp-Gaudl-Bryson-preprint.pdf
- S25. Hasson, "Pursuit-deterrent signals". https://www.sciencedirect.com/science/article/abs/pii/0169534791900405
- S26. Mark and Lewis, "Building a Better Centaur"; Lewis, Game AI Pro 3, chapter 13 (PDF unreadable). https://gdcvault.com/play/1021848/Building-a-Better-Centaur-AI and https://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter13_Choosing_Effective_Utility-Based_Considerations.pdf
- S27. Dill, "Dual-Utility Reasoning". https://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter03_Dual-Utility_Reasoning.pdf
- S28. "SimSim" paper on Sims-style AI. https://arxiv.org/pdf/2008.11258
- S29. Booth, "The AI Systems of Left 4 Dead". https://steamcdn-a.akamaihd.net/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf
- S30. Švelch, "Should the Monster Play Fair?" (connection refused). https://gamestudies.org/2002/articles/jaroslav_svelch
- S31. "A Survey of Video Game Testing". https://arxiv.org/pdf/2103.06431
- S32. Hobby project issue on long headless runs. https://github.com/rearley/galactic-empire-reborn/issues/61
- S33. Isla, "Building a Better Battle", slides and attendee notes. http://web.cs.wpi.edu/~rich/courses/imgd4000-d10/lectures/halo3.pdf
