# Human movement norms (research notes for `docs/animation/report.html` and `harness/animq/norms.mjs`)

Gathered 2026-11-27 by web search. **V**: from a page or abstract that was opened and states the
number (PubMed abstracts read through Europe PMC). **D**: derived here from verified numbers.
**U**: commonly cited but no page stating it was opened. Not opened: Physiopedia, the Perry,
Winter, Whittle and Inman textbooks. Cohorts average 1.69 to 1.75 m tall.

Each heading's key (`gait-cycle`, `cadence-walk` ...) is what a band in `harness/animq/norms.mjs`
names as its source (`src`).

## gait-cycle

| Quantity | Value | Source |
| --- | --- | --- |
| Stance / swing | about 60% / 40% | V https://en.wikipedia.org/wiki/Gait_(human) |
| Stance by speed | 62.7% at 1.00 m/s, 60.7% at 1.32, 58.5% at 1.87 (SD about 2) | V Shemmell 2007 https://pmc.ncbi.nlm.nih.gov/articles/PMC1866234/ |
| Double support (both periods) | about 25% / 21% / 17% at those speeds | D (2 × stance − 100) |
| Stance falls 0.3% of the cycle per +0.1 m/s | 0.6 to 1.7 m/s | V Hebenstreit 2015 https://europepmc.org/article/MED/26256534 |
| Stance walk, run, sprint | 62%, 31%, 22% | V Mann & Hagy 1980 https://europepmc.org/article/MED/7416353 |
| Walk-to-run transition | preferred 2.06 m/s (energetically best 2.24); Froude number about 0.5 | V Hreljac 1993 https://europepmc.org/article/MED/8231761 , https://en.wikipedia.org/wiki/Transition_from_walking_to_running |

A walk never has both feet off the ground; a run always has.

## cadence-walk

| Quantity | Value | Source |
| --- | --- | --- |
| Speed, cadence, step length | 1.00 m/s: 101 steps/min, 0.59 m; 1.32: 118, 0.67 m; 1.87: 141, 0.79 m | V Shemmell 2007 (above) |
| A second table | 0.82 m/s: 83, 0.58 m; 1.32: 112, 0.70 m; 1.97: 136, 0.87 m | V Murakami & Otaka 2017 https://pmc.ncbi.nlm.nih.gov/articles/PMC5430280/ |
| Men at free speed | step 79 cm, 117 steps/min, 1.54 m/s | V (Murray 1964, via) https://ouhsc.edu/bserdac/dthompso/web/gait/KNMATICS/stride.htm |
| Preferred cadence in daily life | 2.0 Hz (120 steps/min), SD 0.13 | V MacDougall & Moore 2005 https://europepmc.org/article/MED/15890757 |
| Walk ratio (step length ÷ cadence) | 0.0063 ± 0.0007 m per step/min; band 0.0055 to 0.0070 across sources; breaks down below 1.0 m/s | V Murakami & Otaka; D |
| Step length ÷ height | 0.35 / 0.40 / 0.47 at slow, comfortable, fast | D |
| Comfortable speed | 1.27 to 1.46 m/s; maximum walking 1.75 to 2.53 | V Bohannon 1997 https://europepmc.org/article/MED/9143432 |

## cadence-run, running

| Quantity | Value | Source |
| --- | --- | --- |
| Contact / flight time | 279 / 92 ms at 2.5 m/s; 250 / 111 at 3.06; 228 / 122 at 3.61 | V Patoz 2022 https://pmc.ncbi.nlm.nih.gov/articles/PMC9760857/ |
| Duty factor | 37.7%, 34.7%, 32.6% at those speeds (flight 25 to 35% of each step) | V; D |
| Cadence and stride | 162 / 171 / 183 steps/min and 1.86 / 2.46 / 2.96 m stride at 2.5 / 3.5 / 4.5 m/s | V Fukuchi 2017 https://pmc.ncbi.nlm.nih.gov/articles/PMC5426356/ |
| Strategy | to about 7 m/s speed comes mainly from stride length, above from frequency | V Dorn 2012 https://europepmc.org/article/MED/22573774 |
| Sprint (trained) | 10.0 m/s: 4.87 Hz (292 steps/min), step 2.14 m, contact 0.090 s (duty about 21%) | V Nagahara 2014 https://pmc.ncbi.nlm.nih.gov/articles/PMC4133722/ |
| Contact at top speed | 0.108 s | V Weyand 2010 https://europepmc.org/article/MED/20093666 |
| Top speed, team-sport athletes | 8.79 ± 0.46 m/s | V Clark 2025 https://pmc.ncbi.nlm.nih.gov/articles/PMC11994691/ |

## pelvis

| Quantity | Value | Source |
| --- | --- | --- |
| Centre of mass, vertical, walking | 2.7 cm at 0.7 m/s rising to 4.8 cm at 1.6 m/s | V Orendurff 2004 https://europepmc.org/article/MED/15685471 |
| Centre of mass, lateral, walking | 7.0 cm at 0.7 m/s falling to 3.9 cm at 1.6 m/s | V same |
| Trunk oscillation, walking and running | vertical 2.5 to 9.5 cm; lateral 2 to 6 cm | V Thorstensson 1984 https://europepmc.org/article/MED/6741583 |
| Centre of mass, vertical, running | 7.2 cm at 3.5 m/s, 7.8 cm at 4.9 m/s (elite) | V Tsai 2004 https://ojs.ub.uni-konstanz.de/cpa/article/view/1308/1229 |
| Pelvic rotation (transverse) | 3 to 14° in all; mean 9.5° (about ±4 to 5° each side) | V Lewis 2017 https://pmc.ncbi.nlm.nih.gov/articles/PMC5545133/ |
| Pelvic list (obliquity) | 6 to 11° in all; mean 7.4° | V same |
| Pelvic tilt | 2 to 5° in all | V same |

## trunk, turn-lean

| Quantity | Value | Source |
| --- | --- | --- |
| Forward lean | 6° walking, rising to about 13° in fast running | V Thorstensson 1984 (above) |
| Trunk at top sprint speed | about 14° forward of upright | D from Nagahara 2014 |
| Lean into a turn | atan(v²/(g·r)): 1.4 m/s on 2 m: 5.7°; 3 m/s on 5 m: 10.4°; 5 m/s on 10 m: 14.3°; 8 m/s on 10 m: 33° | D |
| A sharp walking corner | about 0.4 g of centripetal acceleration on a 50 cm radius | V Imai 2001 https://europepmc.org/article/MED/11204402 |
| People slow for tight curves | 0.96 m/s on a 1 m radius against 1.61 m/s straight | V Orendurff 2006 https://europepmc.org/article/MED/16311202 |

## knee (and hip, ankle)

| Quantity | Value | Source |
| --- | --- | --- |
| Knee, walking | 20° flexion in loading, 0° mid-stance, 40° at pre-swing, 60° peak in swing | V Brunnekreef 2005 https://pmc.ncbi.nlm.nih.gov/articles/PMC555760/ |
| Hip, walking | 25° flexion to 10° extension | V same |
| Ankle, walking | 10° dorsiflexion to 20° plantarflexion | V same |
| Running peaks | knee 93.5 / 108.7 / 119.1° at 2.5 / 3.5 / 4.5 m/s; hip flexion 44 / 53 / 61° | V Fukuchi 2017 (above) |
| Sprint thigh swing | range 98 to 105° | V Clark 2025 (above) |

## joint-velocity

| Quantity | Value | Source |
| --- | --- | --- |
| Walking | knee about 300 to 350°/s, hip 120 to 190°/s (soft: derived from a stride-normalised children's set) | D https://pmc.ncbi.nlm.nih.gov/articles/PMC1808337/ |
| Sprint thigh | cycle average 409 to 483°/s; peak acceleration 8,400 to 11,000°/s² | V Clark 2025 |
| Sprint knee extension | about 1,030 to 1,176°/s peak | U |
| Punch, elbow extension | about 1,884°/s (1,260 to 2,360 in earlier studies) | V https://repositorio.comillas.edu/items/0a69562a-a4d7-4077-ad1e-d0173bcc87cc |
| Throw (elite pitchers) | elbow 4,595°/s | V Pappas 1985 https://europepmc.org/article/MED/4025673 |
| Head in locomotion | pitch under 140°/s | V Pozzo 1990 https://europepmc.org/article/MED/2257917 |

## arm-swing

| Quantity | Value | Source |
| --- | --- | --- |
| Amplitude | 50 to 53° at 1.43 m/s, 60 to 65° at 1.75 m/s (SD about 16; a wrist sensor) | V https://pmc.ncbi.nlm.nih.gov/articles/PMC4549059/ |
| Phase | each arm with the opposite leg, 1:1 above about 0.8 m/s | V https://en.wikipedia.org/wiki/Arm_swing_in_human_locomotion |
| Elbows | mostly straight walking, bent running | V Yegian 2019 https://europepmc.org/article/MED/31289110 |
| Elbow angles | 10 to 45° walking; about 90° held running | U |

## foot-plant

| Quantity | Value | Source |
| --- | --- | --- |
| Minimum toe clearance | 1.29 cm | V Winter 1992 https://europepmc.org/article/MED/1728048 |
| Foot at heel strike | 19° to the ground barefoot, 30° in running shoes | V Zhang 2013 https://pmc.ncbi.nlm.nih.gov/articles/PMC3907140/ |
| Toe-out | 7° | V (Murray, via the ouhsc page above) |
| Step width | 8 to 9 cm | V Hof 2007 https://europepmc.org/article/MED/16740390 |
| A planted foot does not slide | the 2 cm and 3 cm "forgiven" in the harness's bands are chosen | — |

## balance

| Quantity | Value | Source |
| --- | --- | --- |
| Extrapolated centre of mass | position + velocity × √(l/g) must stay inside the base of support | V Hof 2005 https://europepmc.org/article/MED/15519333 |
| Lateral margin at foot placement | 1.6 ± 0.7 cm | V Hof 2007 (above) |
| Quiet standing | the centre of pressure tracks the centre of mass; sway velocity about 9 mm/s | V Winter 1998 https://europepmc.org/article/MED/9744933 , https://pmc.ncbi.nlm.nih.gov/articles/PMC10170532/ |

## turning (and stopping)

| Quantity | Value | Source |
| --- | --- | --- |
| Walking U-turn, peak rate | 204 ± 31°/s under 30 | V Weston 2024 https://pmc.ncbi.nlm.nih.gov/articles/PMC10955671/ |
| 180° on the spot | 3 to 4 steps; 1.7 s fast to 3.0 s slow; peak head yaw 137 to 272°/s | V Khobkhun 2021 https://pmc.ncbi.nlm.nih.gov/articles/PMC8074235/ |
| Order | head, thorax, pelvis, feet; the head leads by about 200 ms and up to 25 to 30° | V same; https://europepmc.org/article/MED/12859351 ; https://europepmc.org/article/MED/11204402 |
| Stop from a walk | on this step or the next | V Hase & Stein 1998 https://europepmc.org/article/MED/9658047 |
| Stop from a sprint | average −4.4 m/s², peak −8.5; 1.5 s and 6.9 m from 7.35 m/s | V Harper 2022 https://pmc.ncbi.nlm.nih.gov/articles/PMC9474351/ |
| Gait initiation | 0.5 s of weight shift before the first toe-off; steady speed by the end of the first step | V Laudani 2020 https://pmc.ncbi.nlm.nih.gov/articles/PMC7862204/ ; Brenière & Do 1986 https://europepmc.org/article/MED/3818673 |

A game answers faster than a person does: these are the *shape* a body has when it turns and
stops (the head first, a lean, steps), not a budget for the controls. The controls' budget is
`response-budget` (in techniques.md): first visible change within 3 to 4 frames, 100 ms the
ceiling for "immediate", 200 ms sluggish (Mick West 2008, https://www.gamedeveloper.com/design/measuring-responsiveness-in-video-games).

## sit-to-stand, jump, punch

| Quantity | Value | Source |
| --- | --- | --- |
| Sit to stand / stand to sit | 1.91 s / 1.97 s | V Kerr 1997 https://europepmc.org/article/MED/11415728 |
| Trunk at lift-off | about 44° forward of upright | V Tully 2005 https://europepmc.org/article/MED/16274916 |
| Supine to standing | 2.6 to 3.7 s in young adults | V https://pmc.ncbi.nlm.nih.gov/articles/PMC7460168/ |
| Lift a box from the floor and back | 4.6 to 5.9 s | V https://europepmc.org/article/MED/34805121 |
| Countermovement jump | 39 cm; unweighting 0.29 s, braking 0.12 to 0.16 s, propulsion 0.26 s; landing 0.23 to 0.27 s | V Ferreira 2023 https://pmc.ncbi.nlm.nih.gov/articles/PMC10464753/ |
| Landing knee flexion | soft 117°, stiff 77° | V DeVita & Skelly 1992 https://europepmc.org/article/MED/1548984 |
| Simple reaction time | 213 to 231 ms | V Woods 2015 https://europepmc.org/article/MED/25859198 |

## min-jerk (smoothness)

| Quantity | Value | Source |
| --- | --- | --- |
| A reach | a roughly straight path with a bell-shaped speed profile (minimum jerk); peak ÷ mean speed 1.875, peak at half time | V Flash & Hogan 1985 https://pmc.ncbi.nlm.nih.gov/articles/PMC6565116/ ; D |
| Spectral arc length, healthy reach | about −1.6 | V Balasubramanian 2015 https://pmc.ncbi.nlm.nih.gov/articles/PMC4674971/ |
| Head motion in locomotion | 0.4 to 3.5 Hz, harmonics to 6 to 8 Hz | V Pozzo 1990 (above) |

## principles (animation)

| Quantity | Value | Source |
| --- | --- | --- |
| A natural walk | "on 12s": half a second a step, two steps a second | V Williams, *The Animator's Survival Kit* https://archive.org/details/taskav-01 |
| Frames a step at 24 fps | 4 a very fast run, 6 a run, 8 a slow run, 12 a brisk walk, 16 a stroll | V same |
| Weight | down just after contact, up just after the passing position | V same |
| Anticipation | "always in the opposite direction", "usually slower, less violent than the action"; the least is "a drawing or two" | V same |
| The twelve principles | squash and stretch, anticipation, staging, straight-ahead and pose-to-pose, follow-through and overlapping action, slow in and slow out, arcs, secondary action, timing, exaggeration, solid drawing, appeal | V https://en.wikipedia.org/wiki/Twelve_basic_principles_of_animation |
| Frame counts for drag, overshoot percentages | none found in an opened source | U |

## joint-limits

The limits in `harness/animq/measure.mjs` (`LIMITS`) are ordinary clinical ranges of motion,
rounded outward (knee 0 to 150° of flexion, elbow 0 to 150°, hip 30° of extension to 125° of
flexion, neck rotation about 80° each way, lumbar-thoracic flexion about 90° with the hips): **U**,
not verified against an opened source in this pass. They are set wide: only an impossible pose
fails.

## Where the evidence is thin

Walking joint velocities in degrees a second; the running centre of mass (measured 7 to 8 cm,
not the often-quoted 8 to 10); pelvic rotation (3 to 14° between labs); punch speeds (1,900°/s
for professionals, far less in other cohorts); quiet-standing sway amplitude; elbow angles;
animation frame counts for drag and overshoot.
