# V2 — the engine voice, from a clean sheet (2026-12-30)

One request from Leo, in his words: rebuild V2 from scratch, take nothing from
earlier attempts, share only the car cfg, **and account for the sound that
travels through metal**.

## 0. What a listener must get

These are requirements, not design hints. They are what Leo said about engine
synthesisers that failed him.

1. **Weight.** A real engine is mostly body: the low orders, the half orders,
   the shake. A voice that lives above 500 Hz is thin and wrong.
2. **Metal.** One hears a *machine*: a casting that rings when it is struck
   once per combustion, tappets, a sheet-metal pipe that sings, a structure
   that carries the shake into the seat. Not gas pulses in empty space.
3. **Never** a steady hiss over the note ("vacuum cleaner"), a piercing top,
   an electronic chirp or whine nothing on the car would make, a small-motor
   buzz, or an organ (perfectly periodic, perfectly equal cylinders).
4. **Identity.** Cross-plane V8, flat-plane V8, flat-4 with unequal headers,
   five in line, V10, V12, rotary: known with closed eyes, from cfg alone.
5. **Life.** Load changes the timbre, not just the level. Lift, overrun,
   crackle, limiter, shift, start and idle are events, each with its cause.
6. Full load is louder than lift; idle is audible.

## 1. Law of the house

- **Input = one cfg entry.** Nothing per car in code: no `if key == "aven"`.
  A number the cfg lacks is derived from the cfg by an engineering rule with
  its reasoning in a comment (source, or "estimate, range a–b").
- cfg numbers that were *fitted* for the old synthesiser are not read (list in
  `base/src/cfg.rs`).
- Everything audible has a **cause on the car**. No oscillator bank "at the
  firing frequency", no EQ, no drawn pulse, no per-car gain.
- **Levels are physical** (units in `base/src/bus.rs`); balance between
  sources comes out of the physics, and only the output stage does playback.
- **One thing is not on the car: the street** it is heard in from behind (house
  fronts 9 and 12.5 m to the sides, 40 % built; stands for a formula car).
  Single echoes from geometry in `voice/src/scene.rs`, no reverb effect, no
  feedback.  Cabin and engine bay do not get it.
- **Nothing steps.** Whatever is recomputed slower than once a sample glides.
  Block-rate updates must leave no line in the spectrum at any multiple of
  the update rate.
- No allocation, no locks, no syscalls after `new()`. No denormals, no NaN,
  no matter what rpm / pedal / gear arrives (0 rpm, 1.2 × redline, steps).
- Everything takes `sr` (24–96 kHz). Work at 48 kHz.
- No external crates.
- Deterministic: same cfg + same drive = same samples.

## 2. The parts

    Drive (rpm, pedal, gear, speed) ──► ecu ──► boost ──► gas ──► metal ──► listener ──► out
                                         ▲        ▲        │
                                         └────────┴────────┘ last sample's gas

`base` (frozen) holds the cfg, the layout (`Rig`), the bus and small DSP tools.
Each other crate depends on `base` only, so each compiles and is tested alone;
`base::testkit::FakeEngine` stands in for the missing neighbours.

### gas — cylinders, valves, ducts
Each cylinder is integrated per sample: volume from the slider-crank (a rotary
chamber from its own geometry: 1080° of shaft per cycle, folded so that events
come at the cfg's angles), mass and energy balance, Wiebe heat release with
cycle-to-cycle and cylinder-to-cylinder scatter, Woschni-type wall loss,
compressible flow through real valve curtain areas (cam from `cam_profile`,
`valvetrain`, `valves_per_cyl`, `valve_lift`, VVT). The ports are the ends of
travelling-wave ducts. Exhaust: primaries (length, equality, `header_unequal_m`,
`header_type`), collector, turbine as a nozzle, catalyst / particulate filter,
bank joining or crossover, resonator, silencer by `muffler_type`, volume and
`exhaust_openness`, flap, tail pipe, megaphone, mouth radiation. Intake:
valves, runner, plenum or individual throttles, plate, airbox or pod, mouth.
A lift switch is per cylinder, in or out, latched on the base circle, and acts
only on the side that has two lobes; phaser ranges are per side.  Lines carry
VOLUME, not mass, across temperature steps (`gas/src/warmth.rs`): sound is too
fast for the wall to follow it.  The chambers of a reflective silencer also ring
sideways (`gas/src/shell.rs`: cross modes, solved with the two tubes' mouths);
a packed box does not, the wool takes it within one crossing.
Finite-amplitude steepening, temperature-dependent speed of sound, wall losses,
flow noise that belongs to the flow (so it breathes with the pulses). Unburnt
fuel can light in the hot exhaust: that is what a crackle is.
Writes `bus.gas`.

### metal — what goes through solid material
Forces, computed from cylinder pressure, crank kinematics and cfg masses:
combustion force on head and mains; piston side thrust and slap; reciprocating
and rotating inertia forces and couples for the actual crank and bank layout;
torque reaction; valve seating; injector, high-pressure pump, chain / belt /
gears; accessory drive; gear mesh by ratio and speed; starter. Structures:
block + head (material, size), covers and sump (thin, rattly), intake manifold
and airbox shell, header and exhaust-pipe walls (material, gauge, diameter:
struck by the acoustic pressure inside, and by thermal/flow excitation),
silencer shell, brackets and heat shields. They ring (modal), they radiate
(size against wavelength), and they push on the body through mounts, strut and
hangers. Writes `bus.metal`.

### boost — ecu and machines
The ecu turns pedal and rpm into commands: plate, idle air, spark, lambda,
overrun cut and re-entry, limiter, shift cut, warm-up, crackle calibration
where the car has one, anti-lag, cam phasing and lift switch, exhaust flap,
cylinder-specific cycles. Machines: turbo(s) as rotor + compressor + turbine +
wastegate + blow-off / surge, sequential and twin-scroll and e-turbo variants,
Roots and centrifugal blowers, MGU. They sound because blades pass, valves
vent, a compressor stalls. Writes `bus.ecu`, `bus.boost`.

### voice — ear, playback, door
Ramps of the drive, the crank (with the small speed ripple torque gives it),
the listener (chase / cabin / engine bay), the loudness of playback, the C ABI,
the Python door, the offline renderer, the measuring tools.
In the cabin, structure-borne sound (mount / strut / hanger force → body panels
→ air) and airborne sound (through firewall, floor, glass) are separate paths.
Outside one stands 3 m from the middle of the tail, 45 degrees to the side of it, never
straight behind it: that is the quiet cone of the pipes' hot jet.  Playback makes up for
listening quieter than life by one curve out of a standard (`voice/src/tone.rs`).  Both
are the same for every car, and nothing behind the engine knows which car it is: what a
car lacks is put right in the car (`REFERENCE.md`, 4e).
The engine bay of a road car is a space (`voice/src/bay.rs`): block, header and
manifold walls sound into a box with modes, absorption and six openings, and are
heard through those; the cabin's bulkhead stands in the same field.

Round the car stands a place (`voice/src/place.rs`, `v2_set_place`): open road,
street (default), road tunnel, underground car park.  Early returns from the walls'
geometry, then a 16-line feedback network with Sabine and air absorption.  The
direct sound and the playback curve are the same in all four.
`v2_scope` gives the last 720 deg of cylinder 0 for a page that draws the engine.

### The player's own exhaust
cfg `exhaust_design` (`base/src/design.rs` reads and checks it, `gas/src/design.rs`
builds it, `metal/src/exhaust.rs` its walls).  Absent: the car's own, to the bit.
Ignored where there is no tail pipe (stub exhausts).  Playback stays calibrated on
the car as built, so louder is louder until the ceiling takes over.

## 3. Budget
One core of the desktop (i9-13900K), V12, 48 kHz, release build:
gas ≤ 12 %, metal ≤ 6 %, boost + ecu ≤ 2 %, voice ≤ 3 % of real time.
Missed since 2026-12-31: gas takes 14-15 % on a V12, V10 or big V8 (second-order
steepening, mouth and box-rim losses, volume-true pipes).
