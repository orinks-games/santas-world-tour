# Santa’s World Tour credits

The art in `src/art` and the story are original to this project. The drawing code uses
Hearken's SDL renderer and Overpass fonts. The engine is by Joshua Tubbs, MIT or
Apache 2.0. Its fonts use the SIL Open Font License. The interface tones come from
Hearken's synthesizer. They are synthetic.

## Southern route and Santa scenes

- Four original instrumental scores, composed for the new city stories and synthesized with the established `tools/season_score.py` instruments. New illustrations by the game team.
- `tools/southern_audio.py` arranges the credited `quay_winch`, `block`, `post_tap`, `chime`, `post_paper`, `post_glass`, `rink_glide`, `whistle`, `doorbell` and `bowl` effects into the seven new cues.
- Santa and Grandma use the owner’s established ElevenLabs voices. George narrates the fixed English story. Maia, Tui, Jack, June, Deniz and other regional characters use voices designed for this game alongside existing cast performances. These ElevenLabs recordings play offline. Pip uses Kokoro `bm_fable`.
- The owner’s unedited holiday station ident is included with the owner's permission for the game. All rights remain with the owner.
- The Rothera scene borrows the real station’s location. The characters and their Christmas dispatch are fictional. [British Antarctic Survey](https://www.bas.ac.uk/polar-operations/sites-and-facilities/facility/rothera/)

## Field recordings

Files in `sounds` are Ogg Vorbis. The following clips came from the public-domain
or CC0 **recording** section of the Freight Fate rail checkout at f2adcdf.
The original credits document mono conversion, normalisation and the cuts below.
The rail clips provide the electric whine and rolling texture. The combustion
sound uses a motorcycle recording and a synthesizer. No commercial library
clips are included.

| File stem | Source and author | Terms and treatment |
| --- | --- | --- |
| motor | [Droning train motor on halt](https://commons.wikimedia.org/wiki/File:Droning_train_motor_on_halt.ogg), stephan | Public domain, 2.4 second loop from 0.2 s, variable pitch |
| road | [Complete train ride, 4 minutes](https://commons.wikimedia.org/wiki/File:Complete_train_ride_4_minutes.ogg), stephan | Public domain, 12 second loop from 85 s |
| air | [Tram doors open and close](https://commons.wikimedia.org/wiki/File:Tram_doors_open_and_close_hiss_and_beeping.ogg), stephan | Public domain, door air from 2.9 s |
| street | [Trains through a railway station](https://commons.wikimedia.org/wiki/File:Trains_through_a_railwa.ogg), ezwa | Public domain, 30 second loop from 52 s |
| wind | [Killiney Hill Storm Floris](https://commons.wikimedia.org/wiki/File:Killiney_Hill_Storm_Floris_20250804_1537.ogg), Karlunun | [CC0](https://creativecommons.org/publicdomain/zero/1.0/), 14 second loop from 21 s |
| crank | [DMF31SBI DD13551 Katakami railway](https://commons.wikimedia.org/wiki/File:DMF31SBI_DD13551_katakami_railway.ogg), kazusan | Public domain. Diesel starter, 0.09–2.28 s of the rail cut at 2.8 s, pitched up |
| rails | [Rail Joint sound OER MSE](https://commons.wikimedia.org/wiki/File:Rail_Joint_sound_OER_MSE.ogg), Cassiopeia sweet | Public domain. First 2.98 s of the joint loop made from 3.35 s |
| express | [Freight train passes Phelan](https://commons.wikimedia.org/wiki/File:Freight_train_passes_Phelan,_startles_Canadian_geese.flac), Extemporalist | CC0. Seconds 6–13 of the pass at 72 s |
| tunein | [Static B](https://commons.wikimedia.org/wiki/File:Static_B.wav), Oreocooke | CC0. First 0.26 s of the squelch cut at 0.5 s |
| bell | [Striking a bell, 15 cm](https://commons.wikimedia.org/wiki/File:Striking_a_bell_15cm_large.ogg), stephan | Public domain, strike at 46.24 s. Cut at 4.078 s in the rail bell sequence, raised speed 1.5 times, faded and re-encoded |

`surf` uses HerbertBoland's [Branding_kort.wav](https://freesound.org/people/HerbertBoland/sounds/28135/)
via Karol J. Piczak's [ESC-10 subset](https://github.com/karolpiczak/ESC-50/blob/master/LICENSE),
clip 1-28135-A-11, **[CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)**.
The five-second excerpt was faded and converted to Ogg. This surf clip is part of ESC-10.

Two more wave recordings from that CC BY 3.0 subset are cut, filtered and
faded into `wake` and `pier`. The 37.1 second `coastline` overlaps all three
wave sources at varying rates and offsets. `aloft` similarly reshapes the
CC0 `wind` source into a 39.7 second bed. These are composed environments.

| File stem | Freesound original | ESC-10 excerpt |
| --- | --- | --- |
| wake | [20100803.surf.seagulls.wav](https://freesound.org/people/dobroide/sounds/102852/), dobroide, CC BY | [2-102852-A-11.wav](https://github.com/karolpiczak/ESC-50/blob/master/audio/2-102852-A-11.wav) |
| pier | [Waves in sea.wav](https://freesound.org/people/Ryding/sounds/125966/), Ryding, CC0 | [2-125966-A-11.wav](https://github.com/karolpiczak/ESC-50/blob/master/audio/2-125966-A-11.wav) |

### Motor and landmark recordings

The current layers use the recorder’s Freesound previews or the creator’s
file on Wikimedia Commons. `tools/vehicle_field.py` verifies those inputs
and cuts, filters, fades and converts them to Ogg. It also crossfades the
motor loop. The six older ESC-50 derivatives outside ESC-10 are retired.

| File stem | Recording and author | Licence and excerpt |
| --- | --- | --- |
| bike | [Motorbike Idling.wav](https://freesound.org/people/lmbubec/sounds/119455/) by lmbubec | CC0, 6.1–11.2 s |
| pull | [Renault 19 underhood acceleration](https://freesound.org/people/lovretta/sounds/141240/) by lovretta | CC0, 33.2–35.15 s |
| coast | [engine2_down.wav](https://freesound.org/people/ReadeOnly/sounds/186938/) by ReadeOnly | CC0, 0.18–3.62 s |
| peal | [St. Paul’s bell-ringing practice](https://commons.wikimedia.org/wiki/File:St._Paul%E2%80%99s_bell-ringing_practice.oga) by Tom Ackroyd | CC0, 28.9–35.8 s |
| jet | [06-airplane-landing-overhead-zaventem.wav](https://freesound.org/people/Bram/sounds/11687/) by Bram | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), 23.4–28.85 s |
| cicadas | [Cicadas in Greece](https://commons.wikimedia.org/wiki/File:Cicadas_in_Greece.ogg) by Channel R | Public domain, 9.2–14.4 s |

The motor mix also uses the credited diesel starter and railway beds and the
game’s synthesis. The packed Windows build keeps the CC BY plane and wave
recordings and the wave derivatives freely readable under `open-audio`.
The station and the game performances have their own permissions.

### Music and sound design

`tools/first_tour_score.py` composes seven stereo arrangements for the first
tour. Street swing, the Tasman lift, northern strings, the southern Christmas
night, the long Antarctic light, the parcel bench and the homeward reprise
each have two strains, a varied return and a continuous loop. The arrangements
use original synthesis and CC0 samples from Versilian Studios’ [VSCO 2 Community Edition](https://versilian-studios.com/vsco-community/) and [Versilian Community Sample Library](https://versilian-studios.com/vcsl/). The two sample banks, revisions and file hashes are listed in `tools/instrument_sources.json`. The player includes the rendered music.

The existing 17 city miniatures, two city street arrangements
for Vienna and London, title waltz and three ending pieces remain part of the
score. Short arrivals, departure accents and puzzle cues are separate from
these compositions.

`tools/score.py` contains the score and synthesizers written for this game.
`waltz` is the title and homecoming music, `crossing` the original flight sketch,
and `family` a short reunion motif. The gate hinge, ferry whistle and snow
texture are designed effects from the same script. None of these are field
recordings. The two-cylinder pulse in `src/audio/drive.rs` uses Hearken's FunDSP
integration. Music, effects, ambience and voices have separate Hearken buses.

The new variations in `tools/arrange.py` are original synthesized music.
`market`, `passage` and `north` develop the street and crossing themes.
`ascent`, `descent`, `arrival`, `carousel`, `find` and `parcel` are short
scene cues. `taxi`, `contact`, `slipstream` and the stylised whale call
`song` are designed effects from the same script.

### Travel sounds and street music

[The travel score script](tools/travel_score.py) creates fourteen Ogg clips.
The source names below refer to the exact credited files and licences in this register.
Resampling, mixing and fades take place locally.

| File stem | Content and treatment |
| --- | --- |
| strings, brass | Original synthesized string waltz for Vienna and brass quartet for London. |
| fiddle, lark, knock, mallet, trot | Original synthesized phrases, chirps and percussion. The lark and hooves are designed sounds. |
| coach | CC0 step_stone1 and step_stone2 with synthesized hoofbeats and harness jingles. A staged coach pass. |
| bus | Public-domain air with CC0 express and chime. A staged bus pass made from train sounds and two bell strikes. |
| doorbell, bowl | Shortened versions of stephan's public-domain bell. The bowl is pitched up. |
| rhythm | Faster excerpt from Cassiopeia sweet's public-domain rails. |
| whistle | Shortened version of the original synthesized ferry whistle. |
| wash | Shortened, faster excerpt from wake, the credited dobroide surf recording via ESC-10 under CC BY 3.0. |

## Other effects

The quiet snowfall bed is an original filtered-noise loop from `tools/score.py`.

These are [CC0](https://creativecommons.org/publicdomain/zero/1.0/) effects
from OpenGameArt via the cuts in the Waning checkout at 7bd3b26.
Their recording methods are unverified.

| File stem | Creator and source | Original name |
| --- | --- | --- |
| step_stone1, step_stone2 | [Fantozzi's Footsteps, qubodup](https://opengameart.org/content/fantozzis-footsteps-grasssand-stone) | Fantozzi-StoneL1, Fantozzi-StoneR1 |
| chest_open | [80 CC0 RPG SFX, rubberduck](https://opengameart.org/content/80-cc0-rpg-sfx) | lock_01, used as the latch |
| block, chime | [100 CC0 SFX, rubberduck](https://opengameart.org/content/100-cc0-sfx) | metal_03, bell_02 |
| spike_up | [RPG Sound Pack, artisticdude](https://opengameart.org/content/rpg-sound-pack) | battle/sword-unsheathe3, used for the runners |

## Conditions and geography

`rain.ogg` uses cori's public-domain [Rain against the window](https://commons.wikimedia.org/wiki/File:Rain_against_the_window.ogg).
The same Wikimedia collection above supplies the crossfaded 20 seconds from 39 s.

Live conditions are from [Open-Meteo](https://open-meteo.com/) under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The game groups WMO
codes into descriptions and rounds temperature and wind. The free endpoint is
for noncommercial use, including distribution with voluntary tips under the
[Open-Meteo terms](https://open-meteo.com/en/terms). Any commercial edition needs
a suitable plan or the live option removed. The seasonal model is fictional.
Live weather is opt-in. One request contains the coordinates of the 17 story
destinations. Open-Meteo sees the connection's IP address. The game never
requests the player's location. Fresh results are reused for three hours. A
failed request falls back to seasonal conditions, with at least half an hour
between attempts in a session.

City and waypoint coordinates are rounded. The six optional waypoints use the same distance and sunlight calculations as the cities. The plan uses destination conditions to simulate currents. No waypoint weather is requested. Distances use the haversine formula with
a mean Earth radius of 6,371.0088 km. Local offsets follow the December 2026
IANA time zones, including UTC minus seven in Vancouver. Sunrise and sunset
use the [NOAA fractional-year approximation](https://gml.noaa.gov/grad/solcalc/solareqns.PDF)
for 24 December, with no adjustment for buildings or mountains. Cruise times,
the delivery addresses and local stories are fictional.

## Voices

Pip uses Hearken's offline Kokoro integration with the British male Fable voice by default. Kokoro-82M v1.0
by hexgrad, ONNX export by onnx-community, and the voice styles are Apache 2.0.
The [CMU Pronouncing Dictionary](https://github.com/cmusphinx/cmudict) includes
its own permissive licence. No recorded or paid character performances are in
the repository. The 81 WAVs under `pip` are local Kokoro synthesis of the
game's English script using bm_fable at normal speed. They let the first
line play while the model loads. They contain no human performance.
See `pip/script.json` and `examples/pip_cache.rs` for the script and generator.

Grandma is the rooftop snowball thrower from Grandma’s Grudge in Wicket’s
games parlor. The Alaska brake light recalls Christmas Highway. Grandma’s
Parcel Desk and Channel 3000 at 87.7 FM come from Freight Fate. These
connections and the new story appear with the owner's permission in this game.

The Parcel Desk script lists the offline performances, including four versions of the short Istanbul and Nairobi update. Grandma's takes use
Mora, the same voice the owner uses in Wicket’s and Channel 3000. Pip and the
short spoken station ID use Kokoro Fable (bm_fable, 1.0). The seven effects under
`desk/fx-*` were made with `tools/master_desk.py` using synthesized sounds and
the bell, doorbell, chest_open and post_paper sources credited here.

The sung Channel 3000 holiday ident is the owner's pre-existing
station production, separate from Kokoro and the original station bells.
The current Windows editions include the full master inside the Hearken sound pack.
The owner has confirmed the game may include this recording. The recording remains the owner's.

The package preparation script verifies all 33 files against the pinned
[local-tts manifests](https://github.com/GarAlex/local-tts/tree/61efef0c129dff71c4ff93e0639ce290aeb674ca/assets).
The Q8 weights match onnx-community's model_quantized.onnx exactly.
[Q8 shards 1.0.0](https://www.npmjs.com/package/kokoro-q8-shards/v/1.0.0)
and [kokoro-js 1.2.1](https://www.npmjs.com/package/kokoro-js/v/1.2.1)
provide the model parts and styles. No code from those packages is run.
The tokenizer is the matching file from a
[GitHub mirror](https://github.com/doyouknowmarc/Kokoro-82M-v1.0-ONNX/tree/ec545604b6057fd235f068b6a73bf816e7021e9f).
The dictionary and its notice are from CMU. Apache and CMU licence texts travel
with the package.

## Runtime notices

The player archives include notices for [Hearken](https://github.com/orinks-games/hearken),
[local-tts](https://github.com/GarAlex/local-tts), Microsoft ONNX Runtime
1.22.0 (MIT), SDL2 (zlib), Overpass and the Rust dependencies. The speech
library [Prism](https://github.com/ethindp/prism/tree/v0.18.3) is unmodified
MPL 2.0 software. The linked source is available at that tag. See the
Prism notice in the player for third-party notices. The MSVC Windows archive includes its dependency and runtime notices. The historical MinGW build includes GNU and MinGW notices. See PACKAGING.md for the build details.
When a published Rust crate omits its repository license file, the packager
uses the pinned upstream text in `tools/notices` or the accompanying crate
from the same project. See `notices/crate-sources.txt` in the player.
The Ogg and Vorbis notices accompany their respective bindings.

### The travelling post

The 17 stereo `tune_*` pieces are original sixteen-bar miniatures written
for the second visits. `tools/season_score.py` contains both strains and
arrangements, using the project's mathematical instrument models and room
reflections. These are fictional household scenes. None is a recording of
a folk song or a claim to reproduce a particular community's musical tradition.

The `post_tap`, `post_glass`, `post_paper`, `post_cello`, `post_strum`,
`post_hum` and `post_choir` effects are designed synthesis, including the toy
vocal parts. No singer or speech model was sampled for them. The four longer
`post_*` environments combine synthetic textures with the credited CC0 recordings
above. All four use filtered wind. `post_hall` adds the station recording,
`post_works` uses motor and crank, `post_garden` adds designed bird calls and
`post_hearth` adds synthesized fire. The coastal desks use the existing
`coastline` mix. Runtime sequences also reuse credited clips from the ride
and stopovers.

### The last song

`home_maker`, `home_keeper` and `home_choir` are three original instrumental
answers to the gate waltz, synthesized locally with `tools/home_score.py`.
The humming, fiddle, flute and music box are synthesized. There are no
singers on these tracks. The game mixes them with separate effects,
including stephan's bell, Fantozzi's footsteps, Oreocooke's radio noise,
kazusan's starter and rubberduck's metal sound, credited above. The hinge,
whale, paper, motor hum and other designed cues retain their original
sources. The landing lamp and the workshop use the existing game sounds.
For `lesson`, the first 1.24 seconds of stephan's public-domain motor loop
fade into a slightly flat synthesized note made with the same instrument
model as the toy choir. This is a sound effect. The current review mixes use the replacement layers.

### City adventures

All new art, stories and music were made for this project. Greywater Quay
and the Wicket's characters appear by request from their creator. The two
places inside the chart are fictional. The chapter uses no dialogue,
recordings, artwork, software or save data from either game.

- `tools/city_score.py` creates the fourteen `reply_*.ogg` scores. The
  virtual instruments come from the project's existing score tools. June
  and the quay choir use wordless synthesized vowels. No singer was recorded.
- `quay_room` uses original wordless synthesis for the distant Brinehouse
  conversation. `quay_winch`, `city_purr`, `attic_step` and `rink_glide`
  are designed effects, also generated locally. No samples are embedded
  in these new clips.
- `src/audio/visit.rs` combines these effects with the public-domain bell,
  railway and starter sounds, attributed wave recordings, existing rooms,
  percussion, paper, hinge, whistle and CC0 game effects credited above.
  These are staged soundscapes. There is no live recording or microphone.
- The eighteen additional English Pip cues use the same offline Kokoro
  voice and rate as the earlier lines. The reader and braille carry the story.
