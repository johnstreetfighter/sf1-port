### Short Verdict: Is a 12-Frame Focused / 17-Frame Unfocused CPU Human-Like?

**No — especially not in a zero-lag engine, and especially not at 17 frames unfocused.**

* **12 frames (200 ms) focused (single expected event):** Pure laboratory visual simple reaction time (SRT) averages **213 ms (~12.8 frames)** across adults aged 18–65 after stripping out computer hardware lag ([Woods et al., 2015](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00131/full)), and elite esports players / top ~1% testers can hit **~150–190 ms (~9–11.5 frames)** on a single unmistakable flash ([Kosinski](http://www.cognaction.org/cogs105/readings/clemson.rt.pdf); [Human Benchmark](https://humanbenchmark.com/tests/reactiontime/statistics)). However, once you include even minimal controller/input polling, 1–3 frames of animation recognition (distinguishing a move's early frames from neutral posture), and real-world game/display latency (**3.1–4.0 frames** even on optimal *Street Fighter 6* hardware; [Fubarduck / Noodalls](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)), a **12-frame** reaction in an engine with no added lag corresponds to **~8–9 frames (133–150 ms)** of human biological + recognition time—**superhuman** for visual fighting-game play, and right at or past the biological ceiling even if measured purely from photons leaving the screen.
* **17 frames (283 ms) unfocused ("anything else"):** **Decisively superhuman.** Shifting from a single expected event to a multi-option choice reaction adds roughly **+100 to +260 ms (+6 to +15+ frames)** in controlled studies ([Deary, Liewald & Nissan, 2011](https://pubmed.ncbi.nlm.nih.gov/21287123/); [Woods et al., 2015](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00193/full)). In *Street Fighter 6*, Director Takayuki Nakayama confirmed that **26 frames (433 ms)** for Drive Impact was tuned as *"the borderline number of frames a human can react to on sight"* where even top players fail if caught off-guard ([Denfaminicogamer, 2024](https://news.denfaminicogamer.jp/interview/240629z)). An AI reacting to *any* unexpected event in **17 frames** beats the world's best human players by roughly **7–13+ frames**.

---

### 1. Measured Human Reaction Times (Scientific Literature & Esports)

At 60 Hz, **1 frame = 16.67 ms**.

* **Simple Visual Reaction Time (SRT — one stimulus, one response):**
  * Classic literature baselines for college-age adults sit at **~190 ms (~11.4 frames)** for visual stimuli vs. **~160 ms (~9.6 frames)** for auditory stimuli ([Kosinski](http://www.cognaction.org/cogs105/readings/clemson.rt.pdf); [Wikipedia — Mental chronometry](https://en.wikipedia.org/wiki/Mental_chronometry)).
  * In a large community cohort ($N = 1,469$, ages 18–65), **Woods et al. (2015)** measured a raw mean visual SRT of **231 ms (~13.9 frames)** and a hardware-lag-corrected mean of **213 ms (~12.8 frames)**, slowing by **0.55 ms/year** with age. Subtracting motor initiation time yielded an average **Stimulus Detection Time (SDT) of 131 ms (~7.9 frames)** before finger movement even completes ([Frontiers in Human Neuroscience, 2015](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00131/full)).
  * **Human Benchmark** (tens of millions of browser tests on consumer hardware, which inflate scores by **~10–50 ms** of display/input/browser lag) reports a global **median of ~273 ms (~16.4 frames)** and **mean of ~284 ms (~17.0 frames)**, noting that true lab-isolated SRT is closer to 200–250 ms ([Human Benchmark](https://humanbenchmark.com/tests/reactiontime); [Human Benchmark Statistics](https://humanbenchmark.com/tests/reactiontime/statistics)).
* **Choice Visual Reaction Time (CRT — multiple stimuli/responses):**
  * On the standardized **Deary–Liewald 4-Choice RT task**, healthy young adults typically average **~200–250 ms (~12–15 frames)** on SRT versus **~350–450 ms (~21–27 frames)** on 4-choice CRT ([Deary, Liewald & Nissan, 2011](https://pubmed.ncbi.nlm.nih.gov/21287123/)).
  * In **Woods et al. (2015)** ($N = 1,466$, ages 18–65, visual feature-conjunction CRT task), mean CRT was **476 ms (~28.6 frames)** in the youngest group (ages 18–24) and **595 ms (~35.7 frames)** in ages 59–65, slowing by **2.80 ms/year**. Isolating Central Processing Time ($\text{CPT} = \text{CRT} - \text{SRT}$) yielded a mean cognitive overhead of **319.1 ms (~19.1 frames)** ([Frontiers in Human Neuroscience, 2015](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00193/full)).
* **Elite Gamers & Esports Players:**
  * A meta-analysis across 89 experimental conditions by **Dye, Green & Bavelier (2009)** found action video game players responded **11% faster** than non-gamers across speeded choice-RT tasks with no loss in accuracy ($\text{accuracy ratio} = 0.99$, $R^2 = 0.92$) ([PMC2871325](https://pmc.ncbi.nlm.nih.gov/articles/PMC2871325/)).
  * **Luu et al. (2021)** found collegiate esports players averaged **269.28 ± 27.02 ms** on composite visual/auditory/tactile RT vs. **305.96 ms** for non-competitive controls ($p < 0.05$), with no statistically significant difference from college football athletes (276.96 ms) ([Ohio Journal of Science, 2021](https://ohiojournalofscience.org/article/ojs_id/7677/)).
  * **Bickmann et al. (2021)** tested 18 pro esports players, 21 amateurs, and 36 traditional athletes on the Vienna Test System and found **no significant overall difference** in simple visual, acoustic, or choice RT between pros, amateurs, and athletes ([DSHS Köln / IJER, 2021](https://fis.dshs-koeln.de/en/publications/comparison-of-reaction-time-between-esports-players-of-different-/); [IGI Global](https://www.igi-global.com/viewtitle.aspx?titleid=274054)).
  * Electrophysiological evidence (**PMC10393144**) found professional *Counter-Strike* players showed **20–70 ms earlier P300 ERP latencies** (faster stimulus evaluation) than novices ([PMC10393144](https://pmc.ncbi.nlm.nih.gov/articles/PMC10393144/)), while a 2024 three-level meta-analysis (**PMC11316462**) concluded esports expertise separates most reliably in **spatial cognition and selective attention** rather than raw reflex alone ([PMC11316462](https://pmc.ncbi.nlm.nih.gov/articles/PMC11316462/)).
  * **Ziv, Lidor & Levin (2022)** also showed that gamer-vs.-non-gamer RT differences can be inflated by expectancy bias if participants fill out gaming questionnaires before testing ([PMC9042951](https://pmc.ncbi.nlm.nih.gov/articles/PMC9042951/)).
  * **Unconfirmed:** Controlled, peer-reviewed laboratory SRT/CRT measurements specifically sampling top competitive *fighting-game* players (as opposed to FPS/MOBA/general action gamers) were not found in the indexed literature.

---

### 2. Fighting-Game-Specific Reaction Windows & Benchmarks

Fighting-game reaction windows are measured in **in-game frames** (which already include the game's engine + display + controller latency for the human player):

* **General "Reactable" Threshold:** Infil's Fighting Game Glossary summarizes FGC consensus: moves under **~15 frames (250 ms)** are effectively unreactable, developers typically give moves intended to be reactable **20–25+ frames**, and reliably reacting to **~20-frame (333 ms)** moves in a real match is considered very strong ([Infil — Unreactable](https://glossary.infil.net/?t=Unreactable); [Infil — Reactable](https://glossary.infil.net/?t=Reactable); [Infil — Reaction](https://glossary.infil.net/?t=Reaction)).
* **Overheads & Reactable Lows:**
  * In *Street Fighter 6*, Ryu's grounded overhead (*Collarbone Breaker*) has **20 frames (333 ms)** of startup ([Capcom Official SF6 Frame Data — Ryu](https://www.streetfighter.com/6/character/ryu/frame)). Even world-class players regularly get hit by 20f+ overheads during matches when watching for lows, throws, or shimmies ([Infil — Reaction](https://glossary.infil.net/?t=Reaction)).
  * In *Tekken 8*, Bryan's classic reactable "Snake Edge" low (`df+3`) is **~29 frames** (community threshold places ≤22f as unreactable, 23–25f as borderline/focused-only, and 26f+ as reliably reactable offline) ([TekkenDocs — Bryan df+3](https://tekkendocs.com/t8/bryan/df3)).
* **Drive Impact (SF6) & Capcom Developer Statement:**
  * Official frame data lists Drive Impact at **26 frames (433 ms) startup**, active frames 26–27, −3 on block, with 2-hit armor on frames 1–27 ([Capcom Official SF6 Frame Data — Ryu](https://www.streetfighter.com/6/character/ryu/frame)).
  * In a June 2024 Denfaminicogamer interview, *SF6* Director **Takayuki Nakayama** explicitly stated that **26 frames** was chosen through repeated internal testing as *"the borderline number of frames a human can react to on sight"* (`人間が「見てから反応できるギリギリのフレーム数」`)—targeting a threshold where *"even the most skilled player won't be able to counter it if they make a mistake / slip up"* ([Denfaminicogamer, 2024](https://news.denfaminicogamer.jp/interview/240629z)).
* **Jumps (Anti-Airs):** Standard forward jumps take roughly **40–45 frames (~667–750 ms)** total; because anti-airing requires seeing the jump early enough to input an attack (often a motion input) before the jump-in connects, even world-class players miss anti-airs regularly when overloaded ([Infil — Unreactable](https://glossary.infil.net/?t=Unreactable)).
* **Fireballs:** SF6 Ryu's Hadoken has **12–16f startup** and **47 total frames** ([Capcom Official SF6 Frame Data — Ryu](https://www.streetfighter.com/6/character/ryu/frame)). Reacting to a fireball at close range is impossible; jumping or countering it at mid-to-long range relies on recognizing startup + projectile travel time within the 47-frame recovery window.
* **Sweeps & Whiff Punishing:** SF6 Ryu's Crouching Heavy Kick sweep is **9f startup, 3f active (9–11), 23f recovery = 34 total frames (567 ms)** ([Capcom Official SF6 Frame Data — Ryu](https://www.streetfighter.com/6/character/ryu/frame)). Whiff punishing works by reacting to the move's *total* animation + recovery frames—not its startup—combined with spacing traps and anticipation so the player only watches one cue ([Infil — Whiff Punish](https://glossary.infil.net/?t=Whiff%20Punish)).
* **Single-Hit Confirms & *FOOTSIES* Minigames:**
  * Confirming whether a single poke hit or was blocked (a primed binary go/no-go reaction, often assisted by watching the opponent's health bar or listening for hit vs. block audio) is widely treated in the FGC as humanly viable down to **~15–17 frames (250–283 ms)** at the highest level—such as 16-frame cancel windows in *Street Fighter* ([Infil — Hit Confirm](https://glossary.infil.net/?t=Hit%20Confirm)).
  * HiFight's minimalist fighting game ***FOOTSIES*** includes dedicated **Hit Confirm**, **Whiff Punish**, and **Parry** training minigames built around 4f–5f normals to drill tight reaction windows ([HiFight — FOOTSIES](https://hifight.github.io/footsies/)).
  * **Unconfirmed:** Public, systematically tabulated score distributions from *FOOTSIES* reaction minigames or peer-reviewed frame-counted tournament clip datasets (e.g., exact reaction-frame averages for top pros like Punk or Daigo across matches) were not confirmed from primary sources; widely cited tournament examples (such as 16f single-hit confirms) are community analyses rather than controlled measurements.

---

### 3. Input, Display, and Polling Latency (Zero-Lag Engine vs. Real Hardware)

When a human reacts to an event in a real fighting game, total **glass-to-glass** system latency sits in series with biological reaction time:

* **Game Engine + Render + Display (End-to-End SF6 Measurements by Nigel Woodall / @noodalls):**
  * **PC (240 Hz, V-Sync ON, IDR ON):** **52 ms** (~3.1f) top-of-screen; **54 ms** (~3.2f) bottom-of-screen ([Fubarduck / Noodalls, 2025](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)).
  * **PC (120 Hz, V-Sync ON, IDR ON):** **52 ms** (~3.1f) top-of-screen; **60 ms** (~3.6f) bottom-of-screen ([Fubarduck / Noodalls, 2025](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)).
  * **PS5 (Optimal: 120 Hz + VRR + "Apply to Unsupported Titles" + IDR ON):** **57.0–57.4 ms** (~3.4f) top-of-screen; **66 ms** (65.51 ms, ~3.9f) bottom-of-screen ([Digital Foundry, 2023](https://www.digitalfoundry.net/articles/digitalfoundry-2023-street-fighter-6-a-generational-divide-between-ps4-and-ps5-with-xbox-series-s-in-the-middle); [Fubarduck / Noodalls, 2025](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)).
  * **PS5 (Default settings, IDR OFF):** **99.3 ms** (~6.0f); **PS5 (IDR ON, no VRR):** **62.3 ms** (~3.7f) ([Digital Foundry, 2023](https://www.digitalfoundry.net/articles/digitalfoundry-2023-street-fighter-6-a-generational-divide-between-ps4-and-ps5-with-xbox-series-s-in-the-middle)).
  * **Older / Non-Optimal Hardware:** *SF6* on Switch 2 (120 Hz): **72–80 ms** (~4.3–4.8f); *SF6* on PS4 Pro (60 Hz, IDR OFF): **102–114 ms** (~6.1–6.8f) ([Fubarduck / Noodalls, 2025](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)). For historical context, *SFV* measured **79.9 ms** (~4.8f) on PS5 ([Digital Foundry, 2023](https://www.digitalfoundry.net/articles/digitalfoundry-2023-street-fighter-6-a-generational-divide-between-ps4-and-ps5-with-xbox-series-s-in-the-middle); [Core-A Gaming](https://www.youtube.com/watch?v=ap369ES-6Xw)).
* **Monitor Latency & Scanout:**
  * Fast OLED/gaming monitors measure roughly **2–4 ms** at 240 Hz, **4–8 ms** at 120 Hz, and **9–14+ ms** at 60 Hz ([RTINGS](https://www.rtings.com/monitor/tests/inputs/input-lag)). Top-to-bottom panel scanout adds **~3–4 ms** at 240 Hz, **~6–8 ms** at 120 Hz, and **~8–16 ms** at 60 Hz for action near the lower half of the screen ([Fubarduck, 2025](https://fubarduck.substack.com/p/street-fighter-6-exploring-platform)).
* **Controller PCB & USB Polling:**
  * Low-latency fightstick/leverless firmware (**GP2040-CE**, 1000 Hz USB polling) averages **0.76 ms** in XInput and **0.91 ms** on PS5 ([GP2040-CE](https://gp2040-ce.info/)).
  * A stock **Sony DualSense** wired at default 250 Hz USB polling averages **11.27 ms** button latency (range 6.29–17.09 ms); over Bluetooth (~800 Hz) **5.96 ms**; and overclocked wired (1000 Hz) **3.93 ms** ([Gamepadla, 2026](https://gamepadla.com/sony-dualsense.html)).

**What a "12-frame zero-lag AI" translates to for a human:**
1. **Sim-to-sim (engine frame 0 of opponent move → response taking effect in engine):** A human's total turnaround equals $\text{RT}_{\text{bio}} + \text{recognition/execution} + L_{\text{glass-to-glass}}$ (because the human waits for render + display lag to *see* frame 0, then waits for controller + input-buffer lag for the engine to *read* their press). On an optimal *SF6* setup (**3.1–4.0 frames** of system lag), matching a **12-frame** zero-lag AI requires a human biological + recognition reaction of **~8–9 frames (133–150 ms)**—faster than human visual-motor capability.
2. **Screen-to-engine (photons leaving monitor → input taking effect in engine):** Excluding the display lag of the enemy's animation leaves only controller + OS/engine input-polling delay (**~0.5–1.5 frames**, ~8–25 ms on wired 1000 Hz–250 Hz gear). Even under this stricter clock, a 12-frame total leaves **~10.5–11.5 frames (~175–192 ms)** for human biology + visual discrimination + button actuation—only reachable by elite players on a single, unmistakable visual cue with a 1-button response, and still unrealistically fast for moves whose first 2–3 frames are ambiguous.

---

### 4. Focused (Expected) vs. Unfocused (Unexpected / Choice Reaction)

* **Hick–Hyman Law:** Choice reaction time grows logarithmically with the number of equally likely alternatives ($n$): $\text{RT} = a + b \log_2(n + 1)$, where $a$ is baseline simple RT and $b$ is information-processing time per bit (historically ~150–250 ms/bit in untrained tasks, reduced by practice and stimulus–response compatibility) ([Wikipedia — Hick's law](https://en.wikipedia.org/wiki/Hick%27s_law)).
* **Posner Spatial Cueing Effect:** Pre-focusing attention on an expected location (**valid cue**) speeds RT relative to a neutral baseline (**benefit**), whereas an unexpected event (**invalid cue**) incurs an attentional disengagement and reorienting **cost** that slows RT by tens of milliseconds ([Wikipedia — Posner cueing task](https://en.wikipedia.org/wiki/Posner_cueing_task)).
* **Empirical SRT-to-CRT Penalty:**
  * Moving from SRT to 4-choice CRT adds roughly **+140–200 ms (+8–12 frames)** in young adults ([Deary, Liewald & Nissan, 2011](https://pubmed.ncbi.nlm.nih.gov/21287123/)).
  * Moving from hardware-corrected SRT (**213 ms**) to a visual feature-conjunction CRT (**476 ms** for ages 18–24) adds **~260 ms (~15.5 frames)**, with central processing time averaging **319.1 ms** across all ages ([Woods et al., 2015 SRT](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00131/full); [Woods et al., 2015 CRT](https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00193/full)).
* **The Fighting-Game "Mental Stack":** Popularized by Kayin ([Kayinworks, 2012](https://kayin.moe/reactions/)) and defined in Infil's Glossary ([Infil — Mental Stack](https://glossary.infil.net/?t=Mental%20Stack)), watching multiple threats simultaneously (footsies, jumps, overheads, Drive Impact, dashes) turns a simple reaction into a multi-choice/invalid-cue reaction, typically adding **+6 to +15+ frames (+100–250+ ms)** and explaining why even top players miss 20f overheads, 26f Drive Impacts, and 45f jumps.

---

### Conclusion: Recommended Human-Representative Reaction Delays (60 Hz Frames)

The table below gives synthesized ranges (marked **estimated** where synthesized across lab RT + hardware + FGC benchmarks, since no single lab study directly measures fighting-game skill tiers on identical tasks).

* **Primary clock ("Screen → Engine"):** Measured from **the recognizable visual cue appearing on screen to the input taking effect in the engine** ($\text{RT}_{\text{bio}} + \text{animation recognition (~1–3f)} + \text{controller/input read (~1f)}$).
* **Zero-lag AI equivalent ("Sim → Sim"):** If the AI reads game state directly on frame 0 with no render/display lag, add **~2–3 frames** (modern 120–240 Hz optimal hardware) to match what a human on real hardware can do against the same move startup.

| Player Tier / Benchmark | Focused: Screen → Engine (1 expected cue, 1-button response) | Unfocused: Screen → Engine (unexpected / multi-option choice) | Zero-Lag AI Equivalent (Sim → Sim vs. optimal 120–240 Hz human) | Practical Fighting-Game Capability |
| :--- | :--- | :--- | :--- | :--- |
| **(a) Average player** *(estimated)* | **17–21 f** (283–350 ms) | **28–36+ f** (467–600+ ms) | **19–24 f** focused / **30–39+ f** unfocused | Reacts to jumps (~40–45f) if watching; often hit by 26f DI and 20f overheads unless heavily anticipating. |
| **(b) Strong / tournament player** *(estimated)* | **15–17 f** (250–283 ms) | **24–29 f** (400–483 ms) | **17–20 f** focused / **26–32 f** unfocused | Consistently counters 26f DI & jumps when primed; hits ~17f single-hit confirms; still caught by 20f overheads & unexpected DI. |
| **(c) Very best human players** *(estimated)* | **13–15 f** (217–250 ms) | **21–25 f** (350–417 ms) | **15–18 f** focused / **23–28 f** unfocused | Razor's-edge 15–16f single-hit confirms & occasional 20f overhead blocks when focused; still misses 20–26f moves when mental stack is taxed. |
| **Fan remake's "fair" CPU** *(given)* | **12 f** (200 ms) *(sim-to-sim)* | **17 f** (283 ms) *(sim-to-sim)* | **12 f** focused / **17 f** unfocused | **Superhuman:** 3–6f faster than elite humans when focused (sim-to-sim) and **6–11f faster** when unfocused; reacts to unreactable mixups humans must guess on. |

**Bottom line for tuning a fair top-tier human-like CPU (zero-lag engine):** Setting the strongest human-realistic CPU to **~15–17 frames (250–283 ms) focused** on its single watched threat and **~24–28 frames (400–467 ms) unfocused** on anything else (plus realistic motion-input execution time where applicable) closely mirrors the very best human fighting-game players on real hardware—whereas **12f / 17f** is measurably superhuman.

---

### Sources

1. Woods, D. L., Wyma, J. M., Yund, E. W., Herron, T. J., & Reed, B. (2015). *Factors influencing the latency of simple reaction time.* Frontiers in Human Neuroscience, 9, 131. https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00131/full
2. Woods, D. L., Wyma, J. M., Yund, E. W., Herron, T. J., & Reed, B. (2015). *Age-related slowing of response selection and production in a visual choice reaction time task.* Frontiers in Human Neuroscience, 9, 193. https://www.frontiersin.org/journals/human-neuroscience/articles/10.3389/fnhum.2015.00193/full
3. Kosinski, R. J. *A Literature Review on Reaction Time.* Clemson University. http://www.cognaction.org/cogs105/readings/clemson.rt.pdf
4. Human Benchmark. *Reaction Time Test & Statistics.* https://humanbenchmark.com/tests/reactiontime and https://humanbenchmark.com/tests/reactiontime/statistics
5. Deary, I. J., Liewald, D., & Nissan, J. (2011). *A free, easy-to-use, computer-based simple and four-choice reaction time programme: The Deary-Liewald reaction time task.* Behavior Research Methods. https://pubmed.ncbi.nlm.nih.gov/21287123/
6. Dye, M. W. G., Green, C. S., & Bavelier, D. (2009). *Increasing Speed of Processing With Action Video Games.* Current Directions in Psychological Science, 18(6), 321–326. https://pmc.ncbi.nlm.nih.gov/articles/PMC2871325/
7. Luu, A. et al. (2021). *Reaction Times for Esport Competitors and Traditional Physical Athletes are Faster than Noncompetitive Peers.* The Ohio Journal of Science. https://ohiojournalofscience.org/article/ojs_id/7677/
8. Bickmann, P. et al. (2021). *Comparison of Reaction Time Between eSports Players of Different Genres and Sportsmen.* International Journal of eSports Research. https://fis.dshs-koeln.de/en/publications/comparison-of-reaction-time-between-esports-players-of-different-/ and https://www.igi-global.com/viewtitle.aspx?titleid=274054
9. Ziv, G., Lidor, R., & Levin, O. (2022). *Reaction time and working memory in gamers and non-gamers.* Scientific Reports, 12, 6798. https://pmc.ncbi.nlm.nih.gov/articles/PMC9042951/
10. Electrophysiological ERP biomarkers in professional Counter-Strike players (PLOS ONE). https://pmc.ncbi.nlm.nih.gov/articles/PMC10393144/
11. Three-level meta-analysis on cognitive expertise in esports (PeerJ). https://pmc.ncbi.nlm.nih.gov/articles/PMC11316462/
12. Wikipedia — *Mental chronometry*: https://en.wikipedia.org/wiki/Mental_chronometry
13. Wikipedia — *Hick's law*: https://en.wikipedia.org/wiki/Hick%27s_law
14. Wikipedia — *Posner cueing task*: https://en.wikipedia.org/wiki/Posner_cueing_task
15. Capcom Official *Street Fighter 6* Frame Data (Ryu & Common Moves — Collarbone Breaker, Hadoken, Crouching Heavy Kick, Drive Impact): https://www.streetfighter.com/6/character/ryu/frame
16. Denfaminicogamer (June 29, 2024). Interview with *Street Fighter 6* Director Takayuki Nakayama & Producer Shuhei Matsumoto on Drive Impact's 26-frame reactability tuning: https://news.denfaminicogamer.jp/interview/240629z
17. Infil — *The Fighting Game Glossary*: [Reactable](https://glossary.infil.net/?t=Reactable), [Unreactable](https://glossary.infil.net/?t=Unreactable), [Reaction](https://glossary.infil.net/?t=Reaction), [Mental Stack](https://glossary.infil.net/?t=Mental%20Stack), [Hit Confirm](https://glossary.infil.net/?t=Hit%20Confirm), [Whiff Punish](https://glossary.infil.net/?t=Whiff%20Punish), [Drive Impact](https://glossary.infil.net/?t=Drive%20Impact)
18. Kayin (Aug 25, 2012). *Reaction Speeds in Gaming.* https://kayin.moe/reactions/
19. HiFight — *FOOTSIES* (Hit Confirm & Whiff Punish minigames): https://hifight.github.io/footsies/
20. TekkenDocs — *Tekken 8* Bryan `df+3` ("Snake Edge") frame data: https://tekkendocs.com/t8/bryan/df3
21. Ryan Harvey / Fubarduck (June 23, 2025), citing Nigel Woodall (@noodalls) 1,000-sample latency tests. *Street Fighter 6: Exploring platform latency.* https://fubarduck.substack.com/p/street-fighter-6-exploring-platform
22. Digital Foundry (June 13, 2023), citing Nigel Woodall (@noodalls). *Street Fighter 6: a generational divide between PS4 and PS5/Series X - with Series S in the middle.* https://www.digitalfoundry.net/articles/digitalfoundry-2023-street-fighter-6-a-generational-divide-between-ps4-and-ps5-with-xbox-series-s-in-the-middle
23. Core-A Gaming. *Analysis: The Effect of Input Lag* (Street Fighter input lag analysis). https://www.youtube.com/watch?v=ap369ES-6Xw
24. RTINGS. *Our Monitor Input Tests: Input Lag.* https://www.rtings.com/monitor/tests/inputs/input-lag
25. GP2040-CE Official Documentation (RP2040 fightstick 1000 Hz input latency benchmarks). https://gp2040-ce.info/
26. Gamepadla (2026). *Sony DualSense: Latency, Stick Tests, Specs.* https://gamepadla.com/sony-dualsense.html
