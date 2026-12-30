# What real engines measure

Targets for v2, taken from three recordings, one earlier measurement and
published figures. Everything marked *measured* came out of
`tools/v2_measure.py` (same routine for a recording and for a render, so the
two can be compared line by line). `python tools/v2_measure.py --selftest`
checks that routine on synthetic sounds.

**Read this first.** These are four cars, one recording each, made with
equipment nobody wrote down. They can show that a render is wrong by 15 dB.
They cannot show that it is right to 3 dB.

## 1. What the recordings cannot tell

| caveat | effect | what to do |
|---|---|---|
| automatic gain (phone, camera, broadcast) | levels between sections mean nothing; the F2004 sits at -17 dB from first second to last | compare the SHAPE inside a section, never load against lift or idle against full |
| phone / camera microphone and its low cut | below ~100-150 Hz the Aventador file falls 25-50 dB under its peak; a real V12 has more there | no target below 150 Hz from the Aventador; below 60 Hz from none of them |
| wind, tyres, audience, other cars | raises everything between the orders, above 2 kHz most of all | recorded tone-to-noise is a LOWER bound for the engine; recorded top end an UPPER bound |
| MP3 / video coding | nothing true above ~12-16 kHz (the 2JZ file stops at ~12 kHz) | ignore the top 1/3-octaves |
| unknown rpm | found by a comb search that needs the cylinder count and a plausible range; half or double the rpm fits some sections equally well | the order tables below are only as good as that guess; "comb" says how far it stood out |
| unknown place, room and state of tune | the 2JZ is a tuned car, very likely on a dyno or stand; the Aventador is passed or filmed from outside | broad ranges |

## 2. Measured from the recordings

Sections were chosen where one gear is held. rpm is the comb search's answer.

| | Aventador, pull | Aventador, next gear | F2004 onboard, pull | F2004 onboard, held | 2JZ single turbo, pulls 1-3 |
|---|---|---|---|---|---|
| seconds in the file | 0.2-3.0 | 4.0-9.5 | 5.9-8.6 | 8.95-10.0 | 8.5-11.3, 12.8-15, 15.8-18.3 |
| rpm found | ~7000-7600 (weak) | 5700-6040 | 17000-18200 | 16900-17050 | 3800-6100 |
| comb stands out by, dB | 6.6 | 14.7 | 17.5 | 16.7 | 16-18 |
| energy below 200 Hz | 0.1 % (low cut) | 0.1 % (low cut) | 1.8 % | 1.9 % | 6-14 % |
| energy below 500 Hz | 6 % | 2 % | 8 % | 6 % | 78-81 % |
| energy above 2 kHz | 10 % | 2 % | 12 % | 15 % | 0.6-2.2 % |
| energy above 5 kHz | 0.05 % | 0.07 % | 1.1 % | 1.0 % | 0.2-1.4 % |
| spectral centroid, Hz | 1050 | 730 | 1240 | 1150 | 385-465 |
| crest, dB | 11 | 10 | 10 | 9.5 | 11-11.5 |
| envelope wobble 20-120 Hz | 0.22 | 0.14 | 0.07 | 0.06 | 0.14-0.17 |
| tone to noise 60 Hz-8 kHz, dB | not separable | 7 | 10 | 10 | 5-8 |
| ... 2-8 kHz, dB | -11 | not separable | 4 | 7 | -18..-12 |

1/3 octaves, dB re the loudest band:

| Hz | 100 | 200 | 400 | 630 | 800 | 1000 | 1250 | 1600 | 2000 | 2500 | 3150 | 4000 | 5000 | 6300 | 8000 | 10000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Aventador, pull | -38 | -31 | -13 | -8 | 0 | -3 | -11 | -9 | -10 | -11 | -14 | -19 | -25 | -36 | -44 | -50 |
| Aventador, next gear | -33 | -35 | -20 | 0 | -17 | -16 | -10 | -16 | -19 | -20 | -21 | -25 | -28 | -38 | -47 | -50 |
| F2004, pull | -19 | -30 | -10 | -18 | 0 | -15 | -6 | -2 | -9 | -13 | -13 | -16 | -19 | -21 | -23 | -26 |
| 2JZ, pull 1 | -26 | -5 | -6 | -8 | -11 | -17 | -16 | -20 | -22 | -21 | -22 | -21 | -22 | -23 | -25 | -27 |
| 2JZ, pull 3 | -27 | -7 | -8 | -10 | -12 | -18 | -18 | -23 | -25 | -27 | -28 | -28 | -28 | -30 | -32 | -34 |

Orders (events per crank turn), dB re the strongest. The rpm moves inside each
analysis frame, so part of a strong order spills into its neighbours.

| order | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5 | 5.5 | 6 | 7.5 | 9 | 10 | 12 | 15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Aventador, next gear | -42 | -32 | -37 | -34 | -31 | -26 | -29 | -30 | -18 | -20 | -26 | **0** | -21 | -24 | -26 | -11 | -26 |
| F2004, pull | -16 | -20 | -8 | -21 | **0** | -14 | -19 | -15 | -6 | -3 | -20 | -13 | -9 | -19 | -17 | -19 | -25 |
| 2JZ, pull 1 | -47 | -28 | -27 | -17 | -11 | **0** | -19 | -20 | -23 | -18 | -17 | -4 | -24 | -11 | -25 | -19 | -22 |
| 2JZ, pull 3 | -48 | -28 | -27 | -18 | -14 | **0** | -23 | -22 | -27 | -19 | -18 | -5 | -25 | -12 | -26 | -20 | -22 |
| F2007 onboard, 17.5-18.3 k rpm (*) | -22 | -33 | -25 | **0** | -20 | -15 | -15 | -11 | -15 | -19 | -9 | -13 | -24 | -24 | | | |

(*) from an earlier measurement of another onboard video, not repeated here;
its order 5.5 rides a fixed resonance near 1.6 kHz (housing or microphone).

What repeats across all of them:

* **The leading order is the firing order or half of it** (V12: 6; six in
  line: 3; the V10 and V8 F1 cars with one tail pipe per bank: 2.5 and 2, one
  bank's firings). A microphone nearer one pipe hears that bank first.
* **The orders between are there**, mostly 15-35 dB down (the lowest ones to
  -48, microphone low cut included). Closest to the leader: F2004's 1.5 at -8.
* **The top falls**, by 10-28 dB from the peak to 2-4 kHz and by 17-50 dB to
  8-10 kHz.
* **Full load is mostly tone up to 2 kHz**; above, the road cars are mostly
  noise and the F2004 still mostly tone.
* **No broad plateau of noise in the Aventador**: it falls all the way. The 2JZ
  is nearly level from 2 to 8 kHz at -21..-28, and its pull 2 rises to -17 at
  8 kHz (cause not known; it is a turbo car).

## 3. Published figures

| what | figure | source |
|---|---|---|
| Aventador LP700-4, inside | idle 55 dB(A), full throttle 91 dB(A), 70 mph 76 dB(A) | Car and Driver test sheet, 2012 [1] |
| 911 GT3 Touring, inside at 70 mph | 79 dB(A) | Car and Driver, quoted by [2] |
| loud small car, roadside | 92.8 dB LAmax, "driven by emissions in the 80 Hz and 160 Hz 1/3 octave bands" (low orders of an open exhaust) | UK DfT roadside trial [3] |
| ordinary cars, same roadside | 81-85 dB LAmax, loudest at 1-1.25 kHz: that is tyres, not the engine | [3] |
| path into the cabin | below ~500 Hz engine noise in the cabin is mainly structure-borne | Honda R&D Technical Review 18-1 (2006) |
| the same, wider | structure-borne share matters up to 800 Hz; mounts still show at 920-2300 Hz on a diesel | Honda R&D Technical Review 14-2, 21-2 |
| first cabin mode | ~44 Hz in a minivan; a coupe's shorter cabin 65-100 Hz (c / 2L) | Roush; geometry |
| mount force to ear, P/F | target usually 55-60 dB re 20 uPa/N for road cars | industry practice; no citable source found |
| F1 trackside | ~115 dB at 25 m or more; peaks ~140 dB near the car | press estimate (Autosport); Dolder 2013 |

[1] https://s3.amazonaws.com/amv-prod-cad-assets/files/2012-lamborghini-aventador-lp700-4-road-test-review-car-and-driver2012-lamborghini-aventador-lp700-4-specs.pdf
[2] a syndicated copy on aol.com
[3] https://assets.publishing.service.gov.uk/media/6107ca0a8fa8f50432ab92b3/roadside-vehicle-noise-measurement-phase-2-final-report.pdf (Roadside Vehicle Noise Measurement, phase 2)

Levels the audit holds the renders to (from the table above, pass-by limits and
practice; the ranges are widened by what one steady point can differ from a
pass-by test):

| place | road car | V8 / V10 / V12 sports car | F1 |
|---|---|---|---|
| full load, 7.5 m | 70-78 dB(A) (audit: 66-80) | 80-95 (76-95) | 100-130 |
| cabin, full load | 72-80 (70-86, 95 % of the redline included) | 85-95 (76-95) | 108-140 at the hoop, 1.4 m from the mouths (115 dB at 25 m is 143 at 1 m) |
| cabin, idle | 38-50 (36-52) | 50-58 (42-60) | - |

No published narrow-band exhaust spectrum with rpm, distance and calibration
was found for any car in the fleet.

## 4. Targets

"Firm" = several sources agree or physics demands it. "Loose" = one recording
or an estimate. Section = full load, one gear, seen from behind unless noted.

| quantity | road car, 4-6 cyl | V10 / V12 road | F1 | standing |
|---|---|---|---|---|
| leading order | firing order or half of it | same | half (one pipe per bank) or firing | firm |
| 2nd multiple of the leading order | -3..-12 dB | -5..-15 | -3..-15 | loose |
| half orders between, even-firing engine | -15..-35 dB | -15..-40 | -6..-25 | loose |
| energy below 500 Hz | 60-95 % | 30-80 % (recorded 2-6 %, low cut and all) | 5-35 % | loose |
| energy above 2 kHz | 0.5-3 % | 1-10 % | 3-15 % | loose |
| 1/3 octave at 2-4 kHz re the loudest | -20..-28 dB | -10..-25 | -9..-16 | loose |
| 1/3 octave at 8-10 kHz | -25..-45 dB | -40..-60 | -20..-35 | loose (upper bound) |
| tone to noise 60 Hz-8 kHz | over 3.5 dB | over 5 | over 9.5 | firm as a lower bound (the recordings' own values, rpm guessed) |
| tone to noise 2-8 kHz | -21..+14 dB | -19..+14 | over 0 | loose |
| envelope wobble 20-120 Hz | 0.12-0.25 | 0.12-0.25 | 0.05-0.10 | loose |
| crest | 9-13 dB | 9-13 | 9-12 | loose |
| closed throttle against full load, same rpm | 8 dB(A) or more quieter | same | same | physics (cylinder pressure at valve opening 3-5 bar against under 1); no recording can show it |
| idle against full load | 25-40 dB(A) quieter | 30-40 (36 inside, [1]) | 15-30 | firm for the Aventador inside |
| cabin at full load | 72-80 dB(A) | 85-95 dB(A) | 110-125 at the roll hoop | firm for the Aventador (91) |
| lines at update rates (60, 94, 187.5, 375 ... Hz) | under 3 dB over the floor | same | same | firm: nothing on a car makes them |

## 5. The audit

`python tools/v2_audit.py aven,a3` puts cars through these targets (six cars in
about 20 s on six threads) and prints every miss with its number; `--all` the
passes too; `--real` runs the recordings through the same tests, `--selftest`
known signals.  It works on `probe.exe`: steady points (idle, a cruise, 35 / 65
/ 95 % of the redline at full load and closed throttle), all three places at
once, in pascal, with the crank's true angle, so orders are exact.

The recordings pass every test that applies to them (2026-12-30; six sections,
0 misses).  Not applied: the Aventador's energy shares (the microphone's low
cut moves all of them).

| test | how | the recordings say | limit (road / V / F1) |
|---|---|---|---|
| standing hiss | A-weighted 2-8 kHz power in 4 ms windows, its lowest tenth, times the share that is not tone, re the whole sound's dB(A) | 2JZ -16..-28, Aventador -20, F2004 -16..-17 | under -16 / -20 / -16 |
| narrow line above 1 kHz | ECMA-74 prominence ratio; band widened to one firing order | -1..+5 dB | under 9 (ECMA-74's own limit) |
| update-rate lines | median height of a rate's multiples over the floor | under 0.6 dB | under 3 |
| cycles differ | rms of a cycle less its neighbours' mean, re that mean, under 1.5 kHz | 0.28-0.65, a guessed rpm included: an upper bound | 0.03-0.7 / 0.03-0.6 / 0.02-0.5; idle 0.06-0.9 |
| timbre, load to lift | rms difference of the 1/3-octave shapes | no recording has both | over 3 dB (estimate) |
| told apart | rms distance of the car's mean order spectrum (24 half orders, full load at 60, 65 and 70 %) to the nearest other car's, against the spread of its own three around that mean | - | farther from the other car |

At 35 % of the redline the brightness targets are relaxed by 8 dB: every
recorded pull is in the upper half of its range.

What it cannot do: say that something sounds good.  All misses gone means only
that nothing measurable is left standing out.

## 6. Using the other tools

    python tools/v2_listen.py aven --png          render the drive, measure every part of it
    python tools/v2_measure.py a.wav --from 8 --to 11
    python tools/v2_measure.py real.wav render.wav --png both.png

With a log beside the render (`.csv`, written by the renderer) rpm is known and
orders are exact. Compare sections of like rpm and load only.
