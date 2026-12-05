# Glossary

One term = one concept. Use these terms verbatim in code, docs and commits.
New entries are proposed in batches and approved by the human at the milestone.
The Avoid column names the words never to use for a term; an empty cell avoids none.

Seeded from the product decisions in `docs/plans/0000-methodology.md`.

| Term | Definition | Avoid |
|---|---|---|
| World | One persistent simulated universe. Today, one world per player. | |
| Level of detail | Simulation fidelity of a region: level 0 (full fidelity around each player) to level 3 (history). | |
| Tile | One cell of the 3D grid. | |
| Chunk | A fixed block of tiles; the unit of sparse storage. | |
| Time unit | The unit of game time. | |
| Entity | A thing of a world that acts when it is due, at its own speed, under the same rules whatever its controller. Today, a character or a creature. | |
| Action | What an entity does when it is due. It takes effect at once, and its cost is the time the entity spends before it acts again. Today, move, wait, attack or warn. | |
| Action cost | The number of time units an action takes: the time its entity spends before it is due again. | |
| Scheduler | What orders entities, pending arrivals and the events of the bodies by the time they are due. Of two due at the same time, the one that became due first acts first. The events of the bodies at one time come before the turns and the arrivals due at that time. | |
| Controller | What drives an entity: a player connection or the simulation. It chooses among the offers of its entity, from that entity's perception and own state. One simulation controller drives every creature. The player is an entity with a controller, never a global. | |
| Catch-up | Lazy simulation of the time a world spent unloaded, run when the player returns. | |
| Quarantine | The state of a world whose simulation violated an invariant. Only that world stops. | |
| Character | The entity a player controls. | |
| Creature | An entity whose controller is the simulation. | monster |
| Speed | The divisor of an entity's base costs. Never perceived by another entity. | |
| Base cost | An action's cost at speed 1, before any factor of the body. | |
| Bump | A move into a tile another entity holds that is not an attack: the mover stays, pays the move, and both perceive it. | |
| Refusal | The rules turning down a move or an attack, judged on what the entity perceives. A refused move or attack is not an action: it costs nothing, changes nothing and advances no clock. | |
| Offer | An action the rules allow the awaited entity, with the cost it would pay. A controller chooses only among its offers; a wait is always one. | available action |
| Perception | What an entity learns of the world. For a character, the only channel from the world to its player. | |
| Perceived change | One change a character perceives, stamped with its time and ordered. A character perceives changes from its creation or arrival to its own death. | |
| Map | The fixed terrain of a world: floor and wall tiles. | |
| Terrain | What a tile of the map is: floor or wall. | |
| Adjacent | Two tiles are adjacent when one move joins them: one step in one of the eight directions, past no wall corner (action and time, rules 4 and 11). Entities are ignored. | |
| Snapshot | The whole state one character perceives. Sent when its controller connects, and when its controller starts to drive it. | |
| Awaited | The entity whose turn it is. Time stops until its controller chooses. | |
| Resume token | Identifies one controller of one world across connections. | |
| Identity | The permanent, never-reused id of an entity. It outlives the entity's embodiment (ADR 0001). | |
| Embodiment | The presence of an entity in a store, with its components. | |
| Store | The saved state of a world, without its seed, and the fields derivable from it. It holds the embodied entities with their components, and every other saved field. Today, one store per world. A rule reads it; only `apply` writes it. Its layout is never observable. | |
| Effect | One change a rule returns. Only `apply` writes effects: to the store and to the perceived changes. | |
| Rule | A function that returns effects, or a refusal. It reads the store and holds no world. An action rule also reads the perception of its actor and draws through the handle the world lends it (ADR 0008). | |
| Total lookup | A lookup by id that returns "embodied here" or "issued but not embodied here", never a bare absence. | |
| Combat | The system of attacks between entities. | |
| Attack | An action that strikes an adjacent entity: it hits or it misses. Offered to an entity with strike. A character's move into a tile held by a creature it perceives as hostile is an attack on that creature. | |
| Aimed attack | An attack that names a part of its target. It costs more time than a plain attack. When it hits, it lands on the named part. | called shot |
| Hit | An attack that lands on one part of the body of its target. It removes points from that part, never below zero, and opens a wound. | |
| Miss | An attack that does not hit. The attacker still pays the action cost. | |
| Damage | How many points a hit removes from the part it lands on. Today, 3. | |
| Health | The state of the body of an entity: the points of its parts and its blood. A character knows its own in numbers. It perceives another entity's only through signs: its condition, the state of each part, whether it bleeds. | hit points, HP |
| Body | What a hit lands on: the parts of an entity and its blood. A body is whole when its blood and every part are at their maximum. | |
| Body plan | The list of the parts of a body: for each part, its name, the functions it carries, its weight and its maximum of points. A species holds it; an entity receives its own copy when it is created. | anatomy |
| Part | One row of a body plan, with its current points in a body. Addressed by a stable id, never by its position in the plan. | limb, organ |
| Part state | A part as a kind, read from its points: unhurt, hurt or out of use. | |
| Function | What a body allows: live, walk, strike, see, think or retain. Parts carry it. Its value comes from the states of its carriers and from its combine. | |
| Combine | How the carriers of a function give its value: all of them, any of them, or a share each. | |
| Weight | The share of a part in the draw that decides where a plain hit lands. The weights of a plan add up to a fixed total. | |
| Wound | What a hit opens on the part it lands on. It bleeds for a time, then stops by itself. | injury |
| Blood | A reserve of an entity: a current and a maximum number. Bleeding lowers it; healing raises it first. At zero the entity dies. | |
| Bleeding | The blood an entity loses per 100 time units: one for each wound that bleeds, divided by its value of retain. | |
| Blood mark | What an entity that bleeds leaves on each tile it leaves. Not an entity: at most one per tile. | |
| Aim | The function whose carriers a creature names when it attacks. A parameter of its species; none is allowed. | |
| Healing | An entity regaining points: its blood first, then the points of its parts. Today, only by waiting. | regen |
| Healing time | The time units of waiting that give an entity one point. Set when the entity is created; a change of controller never changes it. | recovery time |
| Waiting time | The time units an entity has spent waiting since its last regained point. | |
| Rest | A repetition of the wait that the player orders and the web page carries out, until a danger or a whole body stops it. Not an action. | sleep |
| Condition | The sign of an entity's blood as a kind, never a number: unhurt, wounded, badly wounded or dying. Unhurt also needs a whole body. Derived, never stored. Provisional (body, rule 35). | |
| Disposition | What a character perceives of a creature's intention toward it: neutral, warning or hostile. Derived from the intention, never stored. | |
| Death | The end of an entity's embodiment for good: the entity leaves the world and leaves a corpse. Today, when the entity loses the function live or when its blood reaches zero. | |
| Corpse | What a death leaves on the tile where the entity died. Not an entity: it never acts and never blocks. It names the entity that died. | body, remains |
| Stranger | The new character a controller drives after the character it drove died: a new identity, a whole body, the speed of a character. It knows nothing of the past. | respawn |
| Arrival | The entry of a stranger into a world, at the end of the ellipsis that follows a death. Every character embodied then perceives it. It is the stranger's first perceived change. | spawn |
| Ellipsis | The time between a character's death and the moment its controller drives the next character. The world runs; that controller drives nothing and perceives nothing. | respawn timer, cooldown |
| Outcome | What an action did: today stepped, waited, bumped, hit, missed or warned. A hit names the part it lands on. A character perceives the outcome, never the action submitted. | |
| Species | A kind of entity. It holds the parameters that an entity receives when it is created; an individual can deviate later. The characters are one species. | |
| Regard | How an entity stands toward a species: indifferent, threat, prey or rival. Indifferent is the default. Today, only indifferent and threat act. | |
| Memory of a harm | What an entity keeps of an attack on it: the species of the attacker and the time. While it lasts, the entity regards that species as a threat. It fades after a duration that the species of its holder sets. | |
| Sense | A way an entity perceives the other entities. Today, sight within a reach, and contact. | |
| Own state | What an entity knows of itself, and the parameters that apply to it. The third input of its controller, with its perception and its offers (ADR 0007). | |
| Drive | A reason to act that can own a turn. A species ranks its drives, and the highest-ranked active drive owns the turn. Today, answer a threat, then roam. | |
| Intention | What a creature is set on from turn to turn: a drive, a target and the time it began. Against a threat, it is to warn or to attack. Its choice writes it. It lasts until one of its ends. | |
| Belief | Where a creature holds the target of its intention to be: a tile, and the time it last sensed the target there. A creature acts on its belief, never on the true position. | |
| Patience | The age, in time units, beyond which a belief ends its intention. | |
| Alert distance | The distance at which an entity starts to answer a threat. It has an enter value and an exit value. | |
| Critical distance | The distance at which an entity sets out to attack a threat. Never larger than the alert distance. Its exit value says how far the entity pursues. | |
| Warn | An action that tells a threat it stands too close to the warner. It has no other effect. Not a wait: it heals nothing. | display |
| Give-up time | The time a creature pursues a target without an attack on it before it gives up. | |
| Draw | One random value that a rule or a controller consumes. A function of the world seed, a purpose, a subject and an index (ADR 0006). | |
| Purpose | What a draw decides. A closed set: a new kind of decision gets a new purpose. | |
| Subject | What a draw belongs to. Today, an entity: the one whose rule or controller consumes the draw. | |
