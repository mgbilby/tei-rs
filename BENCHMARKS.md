# Benchmarks

Timings of the `tei-rs` command-line tool against the reference validators:
[Jing](https://relaxng.org/jclark/jing.html) for RELAX NG, and for the
Schematron rules TEI schemas embed, the pipeline TEI itself uses (the rules
compiled to XSLT by [SchXslt](https://github.com/schxslt/schxslt) and run on
[Saxon-HE](https://www.saxonica.com/)).

## Results

Measured with [hyperfine](https://github.com/sharkdp/hyperfine) by
`scripts/bench-table.sh`, which also writes the tables and their figures
here: mean ± standard deviation of the timed runs, after 1 warm-up run. Each
table says when, on what and at which commit it was measured. Every tool is
timed as command-line runs (process start, schema compile, parse, validate);
the Java tools' times include JVM start-up.

One representative sample from each project, in alphabetical order by
project. Every document is validated against TEI P5 `tei_all`, except the
two papyri.info rows, which use the project's own papyri.info schema. Many of
the documents are invalid against `tei_all`, some with thousands of errors
(Geste, Tolstoy Digital, Schnitzler); every tool reports every error.

### RELAX NG

tei-rs with `--no-schematron` against Jing, which checks RELAX NG (and IDs)
only.

<!-- bench:relaxng -->
_Commit `054ff84`, 2026-12-20: hyperfine 1.19.0, 5 runs after 1 warm-up run,
on Intel(R) Core(TM) i5-8500B CPU @ 3.00GHz, Ubuntu 26.04.1 LTS._

| Project | Document | Size | Jing | tei-rs | Speed-up |
|---|---|---|---|---|---|
| 84000 | *The King of Samādhis Sūtra* (Toh 127) | 2.5 MB | 791.6 ± 20.1 ms | 81.5 ± 0.7 ms | 9.7× |
| Akademieprotokolle (ÖAW) | Minutes of a general assembly, A_0005 | 1009 KB | 438.8 ± 8.9 ms | 62.5 ± 0.4 ms | 7.0× |
| Arthur Schnitzler | *Schnitzler-Briefe*: index of works | 2.0 MB | 961.0 ± 26.3 ms | 86.1 ± 0.3 ms | 11.2× |
| Auden Musulin Papers | Stella Musulin, typescript memoir *The Years in Austria* | 325 KB | 388.6 ± 6.6 ms | 51.3 ± 0.9 ms | 7.6× |
| Beta maṣāḥǝft | Synaxarion manuscript ESam019 | 2.2 MB | 426.4 ± 9.9 ms | 70.8 ± 0.1 ms | 6.0× |
| Bodleian medieval manuscripts | Places authority file | 1.6 MB | 441.6 ± 6.3 ms | 70.2 ± 1.1 ms | 6.3× |
| Bullinger Digital | Thomas Erastus, letter of 23 July 1568 | 1.5 MB | 391.0 ± 7.8 ms | 80.5 ± 0.9 ms | 4.9× |
| CBETA | Taishō T1796, Yixing's commentary on the *Mahāvairocana Sūtra* | 2.9 MB | 814.1 ± 8.7 ms | 78.0 ± 0.7 ms | 10.4× |
| CLiGS textbox | Gutiérrez, *Juan Moreira* | 626 KB | 316.8 ± 5.0 ms | 47.6 ± 0.7 ms | 6.7× |
| conha19 | Calcagno, *En busca del eslabón* | 520 KB | 317.7 ± 5.1 ms | 46.5 ± 0.1 ms | 6.8× |
| Coptic Scriptorium | John IV of Constantinople, *On Penitence and Abstinence* 1 | 532 KB | 338.8 ± 3.1 ms | 58.5 ± 0.9 ms | 5.8× |
| correspSearch (CMIF) | Georg Forster's correspondence | 1.1 MB | 831.4 ± 30.9 ms | 54.1 ± 0.3 ms | 15.4× |
| CroALa | Marulić, *De institutione bene vivendi* | 1.8 MB | 313.9 ± 5.5 ms | 52.6 ± 0.6 ms | 6.0× |
| CSEL (Open Greek and Latin) | Augustine, *De baptismo* | 770 KB | 313.4 ± 6.2 ms | 54.9 ± 1.2 ms | 5.7× |
| DARIAH-ERIC lexical resources | Concordance entry *vera* (Grettis saga) | 2.4 MB | 457.8 ± 8.3 ms | 95.4 ± 1.1 ms | 4.8× |
| Deutsches Lyrik Korpus (DLK) | Lohenstein, *Venus* | 263 KB | 263.6 ± 3.1 ms | 45.4 ± 0.7 ms | 5.8× |
| Deutsches Textarchiv (DTA) | Kant, *Kritik der reinen Vernunft* (1781) | 2.0 MB | 377.5 ± 10.6 ms | 76.8 ± 0.9 ms | 4.9× |
| DHARMA | *Kakawin Sutasoma*, critical edition | 914 KB | 320.8 ± 3.1 ms | 54.4 ± 1.0 ms | 5.9× |
| Digital Mitford | Mitford, *Rienzi* | 582 KB | 338.2 ± 8.6 ms | 54.9 ± 0.7 ms | 6.2× |
| DISCO | Prosopography of the sonnets' authors | 1.5 MB | 1372.0 ± 16.6 ms | 86.3 ± 1.1 ms | 15.9× |
| DraCor | GerDraCor: Goethe, *Faust II* | 630 KB | 361.4 ± 2.2 ms | 54.4 ± 1.3 ms | 6.6× |
| ELTeC | Brontë, *Wuthering Heights* (1847) | 896 KB | 323.8 ± 6.1 ms | 48.5 ± 0.5 ms | 6.7× |
| ENCPOS (École des chartes) | Opening session of the École des chartes, 5 May 1847 | 123 KB | 316.3 ± 6.2 ms | 43.3 ± 0.9 ms | 7.3× |
| Faust-Edition | Faust II, manuscript 2 H, textual transcript | 1.2 MB | 620.6 ± 19.5 ms | 71.9 ± 0.7 ms | 8.6× |
| Fihrist | Manchester, Persian MS 10 | 486 KB | 421.0 ± 4.5 ms | 50.8 ± 0.7 ms | 8.3× |
| First1KGreek | tlg0527.tlg001 | 589 KB | 355.4 ± 7.0 ms | 50.7 ± 0.5 ms | 7.0× |
| Frankenstein Variorum | Collation spine C08 | 2.0 MB | 1265.3 ± 31.4 ms | 72.6 ± 0.3 ms | 17.4× |
| FreeDict | Afrikaans–German dictionary | 1.3 MB | 345.2 ± 8.5 ms | 72.2 ± 0.2 ms | 4.8× |
| FRUS | 1981–1988, vol. XVI, South America | 1.2 MB | 436.4 ± 7.7 ms | 54.8 ± 0.2 ms | 8.0× |
| Genji monogatari (nakamura196) | Kuronet transcription of *Kiritsubo* | 1.7 MB | 659.0 ± 11.9 ms | 85.5 ± 0.4 ms | 7.7× |
| Geste | *Floovant* (Guessard, 1858) | 2.9 MB | 2338.2 ± 52.9 ms | 171.5 ± 0.8 ms | 13.6× |
| Handrit.is | AM 377 fol. | 1.7 MB | 385.0 ± 5.1 ms | 72.4 ± 0.8 ms | 5.3× |
| Homer Multitext | Venetus A, Iliad 1 transcription | 85 KB | 259.2 ± 2.1 ms | 44.4 ± 0.5 ms | 5.8× |
| I.Sicily | ISic000001 | 15 KB | 320.0 ± 3.4 ms | 43.6 ± 0.8 ms | 7.3× |
| Inscriptions of Israel/Palestine | jord0001 | 80 KB | 332.4 ± 4.5 ms | 44.5 ± 0.6 ms | 7.5× |
| IOSPE | Introduction to the Byzantine inscriptions | 730 KB | 291.4 ± 1.5 ms | 49.3 ± 0.2 ms | 5.9× |
| Legal Kraus | *Karl Kraus contra …*, vol. 2 | 1.9 MB | 607.6 ± 6.1 ms | 73.8 ± 0.9 ms | 8.2× |
| MiMoText roman18 | Rousseau, *Julie ou la Nouvelle Héloïse* | 2.1 MB | 330.1 ± 3.0 ms | 62.0 ± 1.1 ms | 5.3× |
| OBVIL Critique | Sainte-Beuve, *Nouveaux lundis*, vol. 8 | 976 KB | 313.4 ± 4.3 ms | 49.1 ± 0.7 ms | 6.4× |
| OpenArabicPE | *al-Manār*, vol. 29, no. 6 | 417 KB | 342.0 ± 2.0 ms | 49.7 ± 0.9 ms | 6.9× |
| papyri.info | 10 DDbDP/DCLP documents | 54 KB | 333.4 ± 3.8 ms | 67.6 ± 1.5 ms | 4.9× |
| papyri.info | one DDbDP document | 8 KB | 295.8 ± 5.1 ms | 42.5 ± 1.2 ms | 7.0× |
| ParlaMint | UK Commons, 2017-09-07 (annotated) | 74 KB | 416.0 ± 5.6 ms | 45.4 ± 0.2 ms | 9.2× |
| Patristic Text Archive | De fide et lege naturae | 68 KB | 305.2 ± 6.0 ms | 43.5 ± 0.8 ms | 7.0× |
| Patrologia Latina | Hilary of Poitiers, *Vita operaque* | 2.8 MB | 392.6 ± 7.0 ms | 81.7 ± 0.6 ms | 4.8× |
| Perseus | Caesar, *De bello Gallico* | 676 KB | 347.6 ± 6.9 ms | 49.7 ± 0.7 ms | 7.0× |
| Persian Digital Library | ʿUrfī, *Dīvān* | 1.8 MB | 439.3 ± 11.4 ms | 66.4 ± 0.9 ms | 6.6× |
| SARIT | *Aṣṭāṅgahṛdayasaṃhitā* | 2.9 MB | 421.9 ± 11.7 ms | 93.9 ± 0.6 ms | 4.5× |
| Syriaca.org | Nestorius, *The Book of Heraclides* | 1.7 MB | 316.6 ± 6.4 ms | 57.0 ± 0.4 ms | 5.6× |
| TCP | EEBO-TCP A01185 | 198 KB | 303.8 ± 6.8 ms | 45.2 ± 0.8 ms | 6.7× |
| Tolstoy Digital | *War and Peace*, variants to volume 1 | 2.2 MB | 991.7 ± 28.3 ms | 76.9 ± 0.3 ms | 12.9× |
| U.S. Epigraphy | Princeton University Art Museum 3603-I56 | 27 KB | 314.6 ± 6.6 ms | 43.7 ± 0.9 ms | 7.2× |
| VICAV | Dictionary of Baghdad Arabic | 2.4 MB | 493.6 ± 20.3 ms | 87.3 ± 1.2 ms | 5.7× |
| **Median** | | | 361.4 ms | 54.9 ms | 6.7× |

tei-rs is faster than Jing on every sample: 4.5–17.4×, 6.7× at the median. The
largest speed-ups are for Frankenstein Variorum, DISCO and correspSearch
(CMIF); the smallest for FreeDict, DARIAH-ERIC lexical resources and SARIT.
tei-rs's timings vary less from run to run: σ of at most 1.5 ms, against
Jing's 1.5–53 ms.
<!-- /bench:relaxng -->

On small documents most of the gap is JVM start-up; on large ones the
validator caches derivatives per content model (see
[`src/relaxng/PROVENANCE.md`](src/relaxng/PROVENANCE.md)), so repeated element
types cost a lookup rather than a fresh derivation.

### RELAX NG and Schematron

tei-rs with its default settings, which check the Schematron rules embedded
in the schema after RELAX NG, against TEI's reference pipeline: Jing, then
the same rules compiled to XSLT by SchXslt 1.10.1 and run on Saxon-HE 12.5.
The reference's rules are compiled once per schema before timing starts, so
its timings leave that step out; tei-rs's include compiling them. Both
report the same Schematron messages (`tests/schematron_agreement.rs`).
`tei_all` embeds 47 Schematron tests and the papyri.info schema 80, all
evaluated by tei-rs.

<!-- bench:schematron -->
_Commit `054ff84`, 2026-12-20: hyperfine 1.19.0, 5 runs after 1 warm-up run,
on Intel(R) Core(TM) i5-8500B CPU @ 3.00GHz, Ubuntu 26.04.1 LTS._

| Project | Document | Size | Jing + SchXslt | tei-rs | Speed-up |
|---|---|---|---|---|---|
| 84000 | *The King of Samādhis Sūtra* (Toh 127) | 2.5 MB | 2110.9 ± 43.4 ms | 98.6 ± 0.7 ms | 21.4× |
| Akademieprotokolle (ÖAW) | Minutes of a general assembly, A_0005 | 1009 KB | 1962.1 ± 28.6 ms | 88.4 ± 1.3 ms | 22.2× |
| Arthur Schnitzler | *Schnitzler-Briefe*: index of works | 2.0 MB | 2562.1 ± 29.9 ms | 101.4 ± 0.7 ms | 25.3× |
| Auden Musulin Papers | Stella Musulin, typescript memoir *The Years in Austria* | 325 KB | 1453.0 ± 14.2 ms | 60.7 ± 0.7 ms | 23.9× |
| Beta maṣāḥǝft | Synaxarion manuscript ESam019 | 2.2 MB | 1623.1 ± 28.9 ms | 82.2 ± 0.2 ms | 19.8× |
| Bodleian medieval manuscripts | Places authority file | 1.6 MB | 1796.2 ± 19.3 ms | 84.7 ± 0.8 ms | 21.2× |
| Bullinger Digital | Thomas Erastus, letter of 23 July 1568 | 1.5 MB | 1537.9 ± 20.8 ms | 88.9 ± 0.4 ms | 17.3× |
| CBETA | Taishō T1796, Yixing's commentary on the *Mahāvairocana Sūtra* | 2.9 MB | 2212.2 ± 20.7 ms | 97.0 ± 0.5 ms | 22.8× |
| CLiGS textbox | Gutiérrez, *Juan Moreira* | 626 KB | 1310.2 ± 19.1 ms | 54.9 ± 0.7 ms | 23.9× |
| conha19 | Calcagno, *En busca del eslabón* | 520 KB | 1310.7 ± 16.9 ms | 54.1 ± 0.6 ms | 24.2× |
| Coptic Scriptorium | John IV of Constantinople, *On Penitence and Abstinence* 1 | 532 KB | 1491.5 ± 20.6 ms | 69.0 ± 0.9 ms | 21.6× |
| correspSearch (CMIF) | Georg Forster's correspondence | 1.1 MB | 1917.5 ± 13.1 ms | 65.8 ± 0.8 ms | 29.2× |
| CroALa | Marulić, *De institutione bene vivendi* | 1.8 MB | 1366.1 ± 14.0 ms | 62.0 ± 0.7 ms | 22.0× |
| CSEL (Open Greek and Latin) | Augustine, *De baptismo* | 770 KB | 1403.9 ± 10.9 ms | 65.7 ± 1.0 ms | 21.4× |
| DARIAH-ERIC lexical resources | Concordance entry *vera* (Grettis saga) | 2.4 MB | 1963.8 ± 10.0 ms | 117.4 ± 0.5 ms | 16.7× |
| Deutsches Lyrik Korpus (DLK) | Lohenstein, *Venus* | 263 KB | 1257.3 ± 11.7 ms | 54.8 ± 0.7 ms | 22.9× |
| Deutsches Textarchiv (DTA) | Kant, *Kritik der reinen Vernunft* (1781) | 2.0 MB | 1621.8 ± 16.2 ms | 92.5 ± 0.3 ms | 17.5× |
| DHARMA | *Kakawin Sutasoma*, critical edition | 914 KB | 1472.5 ± 17.9 ms | 63.9 ± 0.6 ms | 23.0× |
| Digital Mitford | Mitford, *Rienzi* | 582 KB | 1392.2 ± 16.2 ms | 65.3 ± 1.0 ms | 21.3× |
| DISCO | Prosopography of the sonnets' authors | 1.5 MB | 2530.6 ± 36.0 ms | 100.2 ± 0.6 ms | 25.2× |
| DraCor | GerDraCor: Goethe, *Faust II* | 630 KB | 1495.9 ± 8.1 ms | 65.8 ± 0.5 ms | 22.7× |
| ELTeC | Brontë, *Wuthering Heights* (1847) | 896 KB | 1332.1 ± 9.4 ms | 56.9 ± 0.7 ms | 23.4× |
| ENCPOS (École des chartes) | Opening session of the École des chartes, 5 May 1847 | 123 KB | 1279.8 ± 11.2 ms | 51.2 ± 0.7 ms | 25.0× |
| Faust-Edition | Faust II, manuscript 2 H, textual transcript | 1.2 MB | 1861.4 ± 27.0 ms | 103.4 ± 1.3 ms | 18.0× |
| Fihrist | Manchester, Persian MS 10 | 486 KB | 1507.8 ± 10.5 ms | 60.8 ± 2.2 ms | 24.8× |
| First1KGreek | tlg0527.tlg001 | 589 KB | 1465.4 ± 22.2 ms | 59.2 ± 0.9 ms | 24.8× |
| Frankenstein Variorum | Collation spine C08 | 2.0 MB | 2608.6 ± 48.7 ms | 86.4 ± 0.7 ms | 30.2× |
| FreeDict | Afrikaans–German dictionary | 1.3 MB | 1615.5 ± 19.8 ms | 85.3 ± 1.4 ms | 18.9× |
| FRUS | 1981–1988, vol. XVI, South America | 1.2 MB | 1539.1 ± 6.1 ms | 63.0 ± 0.6 ms | 24.4× |
| Genji monogatari (nakamura196) | Kuronet transcription of *Kiritsubo* | 1.7 MB | 2743.5 ± 30.4 ms | 102.9 ± 0.2 ms | 26.7× |
| Geste | *Floovant* (Guessard, 1858) | 2.9 MB | 3760.2 ± 46.5 ms | 191.2 ± 1.1 ms | 19.7× |
| Handrit.is | AM 377 fol. | 1.7 MB | 1610.4 ± 14.2 ms | 85.7 ± 1.1 ms | 18.8× |
| Homer Multitext | Venetus A, Iliad 1 transcription | 85 KB | 1225.8 ± 2.4 ms | 52.0 ± 0.7 ms | 23.6× |
| I.Sicily | ISic000001 | 15 KB | 1288.2 ± 11.2 ms | 51.3 ± 0.2 ms | 25.1× |
| Inscriptions of Israel/Palestine | jord0001 | 80 KB | 1331.1 ± 9.1 ms | 54.3 ± 0.6 ms | 24.5× |
| IOSPE | Introduction to the Byzantine inscriptions | 730 KB | 1458.2 ± 0.6 ms | 60.0 ± 1.5 ms | 24.3× |
| Legal Kraus | *Karl Kraus contra …*, vol. 2 | 1.9 MB | 1778.4 ± 15.5 ms | 86.8 ± 1.1 ms | 20.5× |
| MiMoText roman18 | Rousseau, *Julie ou la Nouvelle Héloïse* | 2.1 MB | 1401.4 ± 18.8 ms | 70.3 ± 0.7 ms | 19.9× |
| OBVIL Critique | Sainte-Beuve, *Nouveaux lundis*, vol. 8 | 976 KB | 1317.4 ± 7.0 ms | 57.5 ± 1.0 ms | 22.9× |
| OpenArabicPE | *al-Manār*, vol. 29, no. 6 | 417 KB | 1348.3 ± 9.7 ms | 58.2 ± 1.1 ms | 23.2× |
| papyri.info | 10 DDbDP/DCLP documents | 54 KB | 1557.6 ± 17.5 ms | 85.5 ± 5.4 ms | 18.2× |
| papyri.info | one DDbDP document | 8 KB | 1396.3 ± 14.5 ms | 52.8 ± 0.3 ms | 26.5× |
| ParlaMint | UK Commons, 2017-09-07 (annotated) | 74 KB | 1421.2 ± 12.6 ms | 52.9 ± 0.7 ms | 26.9× |
| Patristic Text Archive | De fide et lege naturae | 68 KB | 1277.6 ± 9.4 ms | 51.6 ± 1.0 ms | 24.8× |
| Patrologia Latina | Hilary of Poitiers, *Vita operaque* | 2.8 MB | 1819.2 ± 24.1 ms | 103.1 ± 0.6 ms | 17.7× |
| Perseus | Caesar, *De bello Gallico* | 676 KB | 1484.7 ± 7.5 ms | 58.7 ± 0.4 ms | 25.3× |
| Persian Digital Library | ʿUrfī, *Dīvān* | 1.8 MB | 1630.3 ± 16.3 ms | 77.0 ± 1.0 ms | 21.2× |
| SARIT | *Aṣṭāṅgahṛdayasaṃhitā* | 2.9 MB | 2079.5 ± 29.9 ms | 118.4 ± 1.2 ms | 17.6× |
| Syriaca.org | Nestorius, *The Book of Heraclides* | 1.7 MB | 1379.1 ± 8.5 ms | 68.4 ± 1.5 ms | 20.2× |
| TCP | EEBO-TCP A01185 | 198 KB | 1284.3 ± 6.8 ms | 54.3 ± 0.4 ms | 23.6× |
| Tolstoy Digital | *War and Peace*, variants to volume 1 | 2.2 MB | 2330.5 ± 38.3 ms | 88.1 ± 1.0 ms | 26.5× |
| U.S. Epigraphy | Princeton University Art Museum 3603-I56 | 27 KB | 1277.3 ± 13.3 ms | 51.4 ± 0.6 ms | 24.9× |
| VICAV | Dictionary of Baghdad Arabic | 2.4 MB | 1878.1 ± 23.6 ms | 107.1 ± 1.2 ms | 17.5× |
| **Median** | | | 1495.9 ms | 65.8 ms | 22.9× |

With Schematron, tei-rs is faster than the reference pipeline on every sample:
16.7–30.2×, 22.9× at the median. Checking the rules adds a median of 11 ms to
tei-rs (most for Faust-Edition: 32 ms), against a median of 1.1 s for the
reference's second JVM and XSLT run.
<!-- /bench:schematron -->

`TEI_BENCH_SCHEMATRON=1 cargo bench` times validation with the rules
in-process.

## Reproducing

The sample documents are listed, with links to their pinned upstream
versions, in [`tests/tei/SAMPLES.md`](tests/tei/SAMPLES.md). Download them
first (about 84 MB, SHA-256 verified):

```sh
scripts/fetch-samples.sh
```

Then:

```sh
cargo bench                              # every sample against tei_all, 5 runs each
TEI_BENCH_SCHEMAS=declared cargo bench   # each document against its own schema from schemas/
TEI_BENCH_RUNS=10 cargo bench -- sarit   # more runs, only paths containing "sarit"
```

`cargo bench` measures validation inside one process (schema compiled once,
parse and validate timed per document). The table above compares the tools
as command-line runs with hyperfine (Linux: `sudo apt install hyperfine
default-jre-headless`; macOS: `brew install hyperfine openjdk`), and
`scripts/bench-table.sh` produces both tables in one go and writes them,
with the figures quoted around them, into this file and the README (it
downloads Saxon-HE and SchXslt from Maven Central on first use, checks their
SHA-256 and caches them). Review the change with `git diff`, then commit it:

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/TEIC/TEI ../TEI
git -C ../TEI sparse-checkout set P5/Utilities/lib
export JING_JAR=$(cd ../TEI/P5/Utilities/lib && pwd)/jing.jar

scripts/bench-table.sh               # 5 runs per tool and document, after 1 warm-up run
scripts/bench-table.sh 10 SARIT      # 10 runs, only rows mentioning "SARIT"; prints, writes nothing
SCHEMATRON=0 scripts/bench-table.sh  # the RELAX NG table only
BENCH_MACHINE="a dedicated 2018 Mac Intel machine running Ubuntu 26" scripts/bench-table.sh
XMLLINT=1 scripts/bench-table.sh     # add a column for libxml2's xmllint
```

For a single document:

```sh
TA=tests/tei/schemas/tei_all-2.7.0.rng
# -i: documents that are invalid against tei_all exit with status 1
hyperfine -N -i --warmup 1 --runs 5 \
  --command-name Jing   "java -jar $JING_JAR $TA tests/tei/bench/sarit/astangahrdayasamhita.xml" \
  --command-name tei-rs "target/release/tei-rs validate --no-schematron --schema $TA tests/tei/bench/sarit/astangahrdayasamhita.xml"
```

`scripts/bench-vs-jing.sh 3` prints a best-of-3 comparison for every sample,
not just one per project.
