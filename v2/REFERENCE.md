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

## 4a. Fours: published figures that owe nothing to our recordings

Sections 2 and 4 rest for road cars on ONE recording, a tuned 2JZ six behind a
big single turbo.  It says nothing about a four.  These do.  S = sourced, D =
derived from a source, N = looked for and not found.

| what | 2000 | 3000 | 4500 | 6000 rpm | per 1000 rpm | standing |
|---|---|---|---|---|---|---|
| tail pipe, 0.5 m at 45 deg, full load, dB(A) | 87 | 92 | 99.5 | 107 | 5 | S [A]; a ceiling for a mass-market car, not a measurement |
| intake mouth, 0.1 m, full load, dB(A) | 95 | 100 | 107.5 | 115 | 5 | S [A], ceiling; a measured four reached about 120 at the inlet by 5000 [B] |
| cabin, full load, dB(A) | 60 / 64 | 65 / 68 | 72.5 / 73 | 80 / - | 5 / 3.75 | S [A] ceiling / [B] measured, second gear |
| cabin at closed throttle | 10 under | 10 | 10 | 10 | | S [A] |
| engine at 1 m, full load, dB(A), bore 81 mm | 74 | 83 | 92 | 98 | 50 log N | S, Ricardo's regression (metal/examples/levels.rs, DOT-HS-805-832); 50 log N also [E] |
| exhaust and intake, any petrol engine | | | | | 45 log N (= 5.4) | S [E] |
| free second-order force of an in-line four, 0.45 kg pistons, stroke 77 mm, N | 880 | 1990 | 4470 | 7940 | n^2 | D: 4 m r w^2 r/l; balance shafts take some 90 %, a boxer has none |
| cycles: COV of peak pressure, % | 6.8 | 6.6 | 7.2 | 7.6 | | S [F], NA 1.6 four, 10 bar; 8-10 at 3 bar |
| cycles: COV of IMEP, % | 0.75 at 12 bar, 1.64 at 18 bar | | | | | S [G], a production turbo engine, abstract only |

| what | figure | standing |
|---|---|---|
| tail pipe by order, 0.5 m, dB lin | order 2 under 120 / 100 / 115 at low / middle / high speed, every other order under 105 / 95 / 105: the rest lies 5-15 dB below order 2 | S [A], ceilings |
| pass-by at 7.5 m, dB(A) | exhaust 69, engine 69, tyres 68, intake 63, gearbox 60, together 74 | S [A], a car that meets 74 |
| any order in the cabin | at least 3 dB under the total [A]; order 2 mostly over 5 under, equal to it only at the 3200-3750 rpm boom [B] | S |
| order 2 in the cabin, 2000 to 6000 rpm | rises some 40 dB (torque rod or conventional mounts), read off the plot | S [D]; one car, weighting not stated |
| what the cabin hears | the intake is a main source; orders 3, 3.25 .. 5, 6 all visible | S [B] |
| body, fore and aft against up and down | P/F 6.7 dB lower over 30-300 Hz, 10 over 30-170 | S [D], fig. 9 |
| mounts of a transverse four | 156 + 105 + 168 N/mm under 169 kg: 8.0 Hz; roll 12.5-13.4 Hz | S [H] |
| full throttle inside, dB(A) (a mean of peaks) | Golf R 74-76, Civic Type R 88, Civic Si 83, Civic 78 | S [C], quoted by dealers and a forum |
| idle inside, dB(A) | Golf R 39, Type R 43, Civic 38 | S [C] |
| measured tail-pipe order spectra or 1/3 octaves with an absolute scale; FEV's scatter band; Anderton's or Challen's constant for petrol at 1 m; cylinder-to-cylinder IMEP spread; homologation figures of the fleet's cars | - | N |

[A] Harrison, Vehicle Refinement (2004), ch. 1: https://booksite.elsevier.com/samplechapters/9780750661294/9780768015058.PDF
[B] Wu et al., SpringerPlus 5:1366 (2016): https://d-nb.info/1113932120/34
[C] Car and Driver by way of https://compare.doralvw.com/comparison/253746 and https://compare.vwofnpr.com/comparison/298163
[D] Honda R&D Technical Review 17-2 (2005) p. 90: https://global.honda/en/technical-review/PDF/017-2/017-2_90e.pdf
[E] EPA NTID 300.13 (1971), app. C.3: https://nepis.epa.gov/Exe/ZyPURL.cgi?Dockey=91019HP7.TXT
[F] MECCA 01/2018, fig. 1: https://ojs.cvut.cz/ojs/index.php/MECCA/article/view/6841/6026
[G] https://www.sciencedirect.com/science/article/pii/S0016236126026529 (abstract)
[H] https://www.extrica.com/article/24549

The audit gives every four the rows "4: ..." for them (`FOURS` in
tools/v2_audit.py; the room round each figure is an estimate: a sports car may
stand 6 dB over a family car's ceiling at the tail pipe, 8 in the cabin).
Cycles and cylinders: `cargo run --release -p v2-voice --example spread -- ek9
2000,6000`.  P/F: `--example pf`.

What follows for the older targets: for a four, "energy above 2 kHz" and "half
orders between" in section 4 have no source of their own.  Order 2 leading, the
other orders 5-15 dB below it and 5 dB per 1000 rpm have.

## 4b. Sports cars at a meter: how loud, and how much louder with speed

Found 2027-01 when the high-revving cars without a flap turned out no louder at
8000 rpm than at 3000.  The track's meter stands about 50 ft from a full-throttle
climb (Laguna Seca).  All of it is what owners and teams read off and wrote down: S,
weak.

| car | figure | at 6 m behind, full load (D) |
|---|---|---|
| 993, stock; Boxster S, stock | 86 dB [1] | 97 |
| 991 GT3, stock | 99-103, flaps kept shut 92 [2] | 110-114, 103 |
| 458 Challenge | 102 open, 92-94 with its track silencers [3] | 113, 103-105 |
| F355 Challenge | 108 open, 89 with silencers [3] | 119, 100 |
| NSX, stock, standing, no load, 10 ft behind | 84 dB(A) at 5000, 93 at 7000 rpm [4] | 97 loaded |

D: 8 dB for the distance, 3 for standing behind the pipes rather than beside them.

What follows for the model: an exhaust gains about 45 log N (4a), 20 dB from 3000 to
8000 rpm, and near the redline it stands 10-25 dB over the engine's own noise.  Check
with a steady run at 35, 50, 65, 80 and 95 % of the redline, the exhaust alone against
the metal alone.  In 15 to 25 cars it did not: an older voice's label "absorptive" had
been read as two boxes full of wool.  What a rule may assume instead: a car for the
road without a flap has a chambered main silencer, unless a turbine stands before it
and has done much of the work already, and one with its engine in the back or the
middle has room for that one box only.

Against the law's own test (ISO 362, 7.5 m, limit 74-77 dB(A); `tools/v2_passby.py`)
ordinary cars stand at 70 to 81: 330i 70, Golf VR6 72, A3 74, Golf R 75, EK9 76,
Impreza 77, RS3 78, FK8 80, NSX 81.  Turbo cars stood 3 to 8 dB higher until they had
silencers of full size (4e).  Still wrong: cars with a flap are heard with it open, where
many shut it for the test: GT3 99, R8 4.2 96, F355 93.

[1] rennlist.com/forums/racing-and-drivers-education-forum/169731, [2] rennlist.com/
forums/991-gt3-gt3rs-and-911r/1144309, [3] ferrarichat.com/forum/posts/147961376,
[4] nsxprime.com/threads/stock-exhaust-sound-dba-of-91-nsx.56303.

## 4c. Headers: how equal, by car

An even-firing engine has no half orders of its own: whatever stands between its
firing orders comes from pipes of unequal length (and from the two banks' share of
them).  The rule by redline left V12s of 7000-7500 rpm with about 10 cm between
neighbours, and the half orders within 2-5 dB of everything else, which is the harsh
buzz those cars had.  What makers and parts drawings say is now in `_HEADERS` of
`engine_sim/presets.py`, car by car.  But not every half order is wrong: a recorded
F2004 has 1.5 and 4.5 at -8 and -6 re order 2.5 (section 2), so its pipes are not
equal to the millimetre either.  Check: the share of the sound in orders that an
even engine does not have, full load, mean over 50-97 % of the redline.  D: the V12s
now stand at -12 to -18 dB (they were at -2 to -10), the V10s at -9 to -15.  Still
high, and nothing found in print that would explain or excuse it: NSX -7, E36 M3 -6.
The 911s (993 -9, 2.7 RS -7) have unequal pipes on record.

## 4d. Whole cars at full load: the body of the sound, and inside a closed car

Nineteen videos, measured in the page that plays them (nothing saved): spectra of
8192 samples, 20 a second; engine speed by a comb search as in section 2, only
frames in which the comb stands 8 dB out of what lies between its teeth, from 3000
rpm to the redline, the louder two thirds.  Level of the octave round the firing
frequency times 2^x, dB(A) re the whole.  x = -1 is the octave under the note: half
the firing order, one bank's firings.

| from outside | -4 | -3.5 | -3 | -2.5 | -2 | -1.5 | **-1** | -0.5 | 0 | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LFA | -36 | -32 | -27 | -23 | -18 | -11 | **-9** | -4 | -3 | -5 | -7 | -8 | -9 | -12 | -15 | -19 | -25 | -32 | -43 |
| FXX K | -78 | -67 | -53 | -44 | -34 | -13 | **-11** | -5 | -4 | -4 | -5 | -8 | -9 | -12 | -14 | -19 | -26 | -36 | -50 |
| Enzo | -55 | -45 | -37 | -28 | -22 | -13 | **-10** | -7 | -6 | -4 | -4 | -6 | -8 | -10 | -12 | -18 | -23 | -29 | -37 |
| LaFerrari (1) | -48 | -36 | -30 | -23 | -14 | -9 | **-8** | -5 | -4 | -5 | -5 | -8 | -10 | -12 | -15 | -19 | -23 | -28 | -37 |
| Murcielago | -65 | -55 | -36 | -26 | -21 | -12 | **-10** | -5 | -4 | -5 | -6 | -7 | -9 | -11 | -14 | -17 | -22 | -29 | -40 |
| Aventador | -63 | -52 | -41 | -28 | -19 | -14 | **-12** | -7 | -5 | -4 | -4 | -6 | -8 | -10 | -14 | -20 | -27 | -36 | -50 |
| Zonda R | -79 | -67 | -55 | -41 | -32 | -20 | **-17** | -6 | -4 | -5 | -5 | -6 | -7 | -9 | -12 | -16 | -22 | -29 | -38 |
| Carrera GT | -55 | -46 | -35 | -28 | -21 | -12 | **-10** | -5 | -3 | -5 | -5 | -7 | -10 | -14 | -19 | -23 | -28 | -35 | -42 |
| Huracan Performante | -66 | -57 | -48 | -39 | -28 | -8 | **-7** | -7 | -7 | -6 | -5 | -6 | -7 | -10 | -14 | -17 | -22 | -28 | -36 |
| 458 | -47 | -33 | -27 | -23 | -20 | -13 | **-11** | -8 | -6 | -5 | -4 | -6 | -7 | -9 | -11 | -13 | -15 | -16 | -18 |
| 992 GT3 (2) | -64 | -56 | -50 | -39 | -32 | -12 | **-11** | -7 | -6 | -8 | -9 | -7 | -6 | -7 | -8 | -9 | -11 | -16 | -25 |
| **inside** | | | | | | | | | | | | | | | | | | | |
| LFA | -32 | -28 | -24 | -21 | -17 | -9 | **-7** | -5 | -3 | -3 | -6 | -11 | -16 | -20 | -23 | -29 | -37 | -45 | -52 |
| LFA, another (3) | -31 | -27 | -23 | -18 | -16 | -10 | **-8** | -4 | -3 | -5 | -6 | -9 | -15 | -20 | -26 | -31 | -36 | -41 | -47 |
| FXX K | -53 | -46 | -33 | -28 | -24 | -11 | **-10** | -6 | -4 | -3 | -4 | -8 | -13 | -17 | -20 | -27 | -37 | -44 | -54 |
| Murcielago (4) | -31 | -25 | -17 | -13 | -10 | -5 | **-4** | -5 | -6 | -8 | -9 | -10 | -13 | -16 | -20 | -27 | -32 | -44 | -50 |
| M3 E92 | -32 | -27 | -24 | -21 | -16 | -11 | **-9** | -6 | -5 | -5 | -5 | -6 | -9 | -12 | -16 | -20 | -25 | -31 | -39 |

(1) a titanium exhaust on it.  (2) a full Akrapovic system, on a dynamometer.
(3) binaural, in the driver's ears; not in the target.  (4) a Tubi exhaust on it.

Orders from outside, dB re the whole:

| | 1 | 1.5 | 2 | 2.5 | 3 | 4 | 4.5 | 5 | 6 | 7.5 | 8 | 9 | 10 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LFA | -18 | -15 | -15 | -10 | -17 | -20 | -21 | **-5** | -20 | -22 | -25 | -25 | -16 | -30 |
| Carrera GT | -17 | -18 | -8 | -11 | -17 | -18 | -18 | **-5** | -22 | -17 | -23 | -22 | -13 | -29 |
| Huracan | -26 | -20 | -21 | -4 | -18 | -17 | -19 | **-7** | -23 | -14 | -23 | -24 | -15 | -27 |
| FXX K | -19 | -24 | -17 | -25 | -14 | -26 | -26 | -21 | **-3** | -25 | -25 | -15 | -24 | -8 |
| Enzo | -21 | -20 | -14 | -16 | -8 | -12 | -22 | -15 | **-7** | -19 | -13 | -11 | -18 | -14 |
| LaFerrari | -14 | -15 | -17 | -16 | -8 | -19 | -22 | -22 | **-5** | -26 | -25 | -16 | -26 | -10 |
| Murcielago | -24 | -15 | -15 | -16 | -9 | -15 | -18 | -19 | **-5** | -21 | -22 | -16 | -20 | -13 |
| Aventador | -30 | -25 | -14 | -22 | -9 | -14 | -22 | -19 | **-5** | -20 | -20 | -12 | -20 | -10 |
| Zonda R | -40 | -30 | -27 | -27 | -16 | -26 | -25 | -24 | **-5** | -23 | -26 | -15 | -25 | -9 |
| 458 | -16 | -15 | -6 | -13 | -19 | **-8** | -21 | -23 | -15 | -22 | -11 | -23 | -17 | -18 |
| 992 GT3 | -25 | -8 | -23 | -22 | **-3** | -23 | -17 | -27 | -15 | -18 | -29 | -16 | -28 | -20 |

What they say:

* **The octave under the note is there**, 7 to 12 dB under the whole (Zonda R: 17).
  The model had it at 15 to 27.  Two banks that fire evenly and in turn cancel each
  other in it where they meet, or in the air if each has a tail pipe of its own, and
  ours met after ways alike to 4 %.  No maker says how unlike they are.  One pair of
  figures does for all cars: one bank's way 6 cm longer, and where both share a
  silencer one bank's pipe with 1.3 times the area and the other's with 0.7 (`_BANKS`
  in the presets, `uneven` in v2/gas/src/sizes.rs) [D].  By length alone the odd
  multiples above the note, 7.5 of a V10 and 9 of a V12, come out 4 to 13 dB too strong
  against the next even one.
* **Every half order is there**, 15 to 25 dB under the note.  A plenum drawn as one
  volume makes none of them; it is half a metre long, and each cylinder draws from
  another place in it (`gallery` in v2/gas/src/intake.rs).  Not in an F1 car: there
  crank speed would meet the note of that length and be as loud as the engine's own,
  and the two recorded on board (section 2) have order 1 at -20 and -33.
* **Inside a closed car the top goes**: 5 dB less than in a game's cockpit an octave
  and a half above the note, 7 two and a half above it.  Under x = -2 only the lines
  count: 4 to 9 dB more lies between them, and that is the road and the wind.
* From outside they agree with section 2's cars and with the games' within 2 dB from
  two octaves under the note to two above.  An E92 M3 filmed from outside has -14 -7 -9
  -7 -7 -8 -14 -20 in the octaves from 63 Hz up, and the GT3 is within 3 dB of that.

The octave under the note, recorded | ours as physics has it | ours with the loudness of
the web page, 80 % (from outside, full load, 40 to 95 % of the redline):

| LFA | FXX K | Enzo | LaFerrari | Murcielago | Aventador | Zonda R | Carrera GT | Huracan | 458 | GT3 |
|---|---|---|---|---|---|---|---|---|---|---|
| -9 -18 -14 | -11 -11 -9 | -10 -14 -11 | -8 -12 -10 | -10 -13 -10 | -12 -15 -13 | -17 -13 -10 | -10 -14 -11 | -7 -10 -7 | -11 -19 -15 | -11 -10 -5 |

The LFA's stays short: in the recorded one orders 2, 3 and 3.5 stand at -15 to -17 as
well, ours has them at -24 to -27, and a header uneven enough to make them makes too
much of them elsewhere (`_HEADERS` in the presets).

What they cannot say: what the camera's gain and its microphone did; levels; how
far off the car was; anything above 10 kHz.  Most are several sections, some several
cars, of one film.

Films (youtube.com/watch?v=): LFA aI-ionZEtZo (both), i_ExwXF-mDY (3), bpv7N8smafY (a
low cut in it, not used); FXX K 1z0MGc5LQso, inside GfqiHK-4RW0; Enzo 0VRl3rNdB1I;
LaFerrari sPoB8S2PWc0; Murcielago dJ7ftIpP3OM, inside WD3tTPLemeE; Aventador rqEEgeRq3kk;
Zonda R QNUjNME19dc; Carrera GT rHiIFeBi6GU; Huracan nA8hGwd9dU4; 458 4B3nGVJWmPg; 992 GT3
uZh4TtqR8M8; M3 E92 inside v44ad7oBtpg, outside 6cYxvnJ2Gd4; R8 V10 X6akmRLRN4s and Integra
Type R DC2 Jc4i8is-NlE (looked at, no target taken).

## 4e. One setting for every car

Until January 2027 a desk behind the engine weighed each car's octaves towards a balance
that was liked, by up to 8 dB each, and four cars had targets of their own.  It covered
up for faults that all cars shared.  Those are put right where they were, by one figure
each, the same for all 134 cars, and the desk is gone: nothing behind the engine knows
any more which car it is.

* **Where one stands.**  The ear stood 3 m all but straight behind the tail, the one place
  where an exhaust has no top: the gas there is hot and moving, what set out along the axis is
  bent off it, and from 2 kHz on it is 5 to 10 dB quieter within 30 degrees than at 45.
  Now 3 m from the middle of the tail, 45 degrees to the side, 1.5 m up; 45 +- 10 is the
  angle an exhaust is measured at (ISO 5130).  `CORNER_DEG` in v2/voice/src/scene.rs.
  How a tail pipe beams through its own jet is the table `JET` there, out of three
  solutions of the wave equation (`tools/v2_jet.py --table`); a pipe that blows next to
  nothing beams as Levine and Schwinger (1948) have it.  The car's tail and the road
  (v2/voice/src/tail.rs) are solved for the same place (`tools/v2_tail.py`).
* **How big a silencer is.**  8 to 11 x the displacement, no more than 35 l, and no less
  behind a turbine, where it was 0.7 of that (`silencer_volume` in v2/gas/src/sizes.rs).
* **What a flow does in a perforated tube.**  Its friction is 0.0304 + 0.15 x the open
  share of its wall [1], three to four times a smooth tube's, and what costs pressure
  makes noise.  A packed silencer of 28 mm, blown with cold air, was measured at 52, 63
  and 71 dB(A) [2]: ours is within 2 of that, and was 8 to 10 under (`PERFORATED` in
  v2/gas/src/exhaust.rs).
* **How unlike two banks are.**  See 4d.  Seventeen cars had a length of their own there,
  5 to 25 cm; with 6 for all no octave of theirs moves by more than 3 dB.
* **A turbo from outside.**  Through the housing 3e-5 W per kW (published 1e-5 to 8e-5),
  its blade tones 16 x that (1 to 16), a road car's airbox 18 dB (18 to 25), a
  recirculating valve through its body 15 dB (15 to 30).  These stand at the loud end on
  purpose [D]: a turbo is there to be heard, and behind a silencer of full size it hardly
  is.  v2/boost/src/machine.
* **Listening quieter than life.**  At the corner of a sports car it is some 105 dB, at a
  desk 75, and there the ear hears 12 dB less at 50 Hz beside the same 1 kHz, 6 less at
  200 and 5 less at 12 kHz.  The difference of the two contours of ISO 226:2003 is one
  curve for every car and place (v2/voice/src/tone.rs); the page sets it to 80 %.

Against the recordings of 4d, half octaves round the note as there, dB:

| ours less recorded | -4 | -3.5 | -3 | -2.5 | -2 | -1.5 | -1 | -0.5 | 0 | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| outside, 11 cars, as physics | -10 | -12 | -14 | -11 | -13 | -2 | -3 | -2 | -2 | 0 | 1 | 1 | 2 | 1 | 0 | -1 | -2 | -4 | -4 |
| at 80 % | -1 | -3 | -6 | -5 | -8 | 1 | 0 | 0 | -2 | -1 | 0 | 0 | 1 | 0 | -1 | -2 | -2 | -2 | 0 |
| the older voice, 8 cars | 16 | 14 | 16 | 14 | 11 | 1 | -3 | 0 | -1 | -4 | -4 | -1 | 2 | 4 | 4 | 4 | 4 | 3 | 3 |
| **inside**, 3 cars, as physics | -18 | -19 | -8 | -3 | -3 | -2 | -2 | 2 | 1 | -1 | 0 | 1 | 1 | -2 | -3 | -5 | -6 | -9 | -14 |
| at 80 % | -9 | -10 | -1 | 2 | 1 | 0 | 0 | 2 | 1 | -2 | -1 | -1 | 0 | -4 | -5 | -7 | -8 | -8 | -12 |

From the note to four octaves above it, dB rms as physics (in brackets the older voice,
where it has the car):

| LFA | FXX K | Enzo | LaFerrari | Murcielago | Aventador | Zonda R | Carrera GT | Huracan | 458 | GT3 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1.8 (5.4) | 2.8 | 1.9 (4.4) | 3.6 (4.2) | 1.1 (2.7) | 1.4 (5.5) | 1.7 | 5.2 | 2.6 (3.5) | 1.8 (3.1) | 4.1 (2.2) |

v2/voice/tests/recordings.rs holds the cars to this.

Eight cars on a dynamometer or standing (films below), full load near the redline.  Level
in the six octaves from 250 Hz to 8 kHz, dB(A) re the whole: first in the engine's lines,
then between them:

| | recorded | ours, as physics |
|---|---|---|
| Murcielago | -37 -7 -4 -9 -13 -23, -35 -20 -14 -11 -11 -15 | -16 -5 -5 -6 -12 -21, -33 -22 -20 -17 -18 -25 |
| 458 | -24 -9 -6 -9 -15 -25, -32 -18 -9 -9 -11 -20 | -19 -7 -5 -6 -10 -18, -38 -22 -20 -17 -17 -22 |
| Aventador | -17 -10 -6 -9 -14 -24, -23 -15 -10 -10 -9 -17 | -15 -3 -6 -8 -13 -23, -37 -20 -23 -19 -21 -30 |
| EK9 | -12 -21 -8 -7 -7 -14, -27 -23 -16 -12 -9 -9 | -14 -17 -2 -12 -9 -32, -35 -26 -10 -16 -13 -29 |
| Golf R | -21 -16 -10 -9 -14 -19, -24 -18 -6 -5 -8 -11 | -13 -15 -5 -18 -23 -38, -28 -18 -4 -10 -16 -29 |
| Impreza STI | -16 -6 -9 -12 -21 -26, -20 -10 -7 -6 -13 -16 | -7 -7 -6 -13 -21 -38, -27 -18 -10 -11 -17 -28 |
| RS3 | -17 -8 -8 -15 -21 -32, -19 -9 -5 -8 -12 -23 | -6 -10 -5 -19 -29 -41, -25 -14 -7 -13 -20 -32 |
| R35 | -16 -7 -7 -13 -17 -28, -23 -11 -7 -9 -10 -17 | -11 -10 -2 -20 -30 -47, -27 -19 -11 -20 -25 -38 |

What lies between the lines there is for the most part no hiss of the car but the room:
its echo of a speed that has just gone by.  So only the lines are compared.

Still wrong: the note itself of a GT3 and a Carrera GT is some 9 dB too weak.  Of the four
turbo cars all but the Impreza are 4 to 13 dB duller than their films at 2 and 4 kHz
(neither the silencer nor the back pressure: what the gas in the turbine's passages
weighs).  In quiet road cars near the redline the rush of the gas is as loud as the lines
(Golf R at 6120 rpm, at 80 %: lines -4, rush -2 dB re the whole).  Inside a closed car the
top goes too early, by 5 dB at three octaves and a half above the note.

[1] COMSOL Conference 2015, comsol.com/paper/friction-factor-for-perforated-pipes-27583.
[2] Obata and Hirata, J. Acoust. Soc. Japan 34 (1978), no. 9,
jstage.jst.go.jp/article/jasj/34/9/34_KJ00001454613.

Films (youtube.com/watch?v=): LP640 KiLm7kJLbgE lvue0V0E1Hk mAts6OlFjYM; 458 fBZIEhsDRWk;
Aventador KgOA6axfxM8; EK9 wospTiCV5hQ; Golf R OUjedcjyzoI g0x6ui5gCHE; STI bHx8H9i12Sk
b6gBZjfJ2wU; RS3 bdHf8fAQkRo; R35 mWKp2nUQ49g; LFA IuDn3vE93cA XPPI9ZC2mX0 (looked at).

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
