# Fonts

The type of the settings and first-run windows (docs/design.md, Settings and Identity), each under the SIL Open
Font License 1.1 with its own copyright line:

- Eczar SemiBold, for headings and tabs, by the Eczar Project Authors (`OFL-Eczar.txt`).
- Alegreya Sans Regular, Medium and Bold, for text, by the Alegreya Sans Project Authors
  (`OFL-AlegreyaSans.txt`).
- Noto Sans Runic Regular, for the rune echo beside a heading, by the Noto Project Authors
  (`OFL-NotoSansRunic.txt`).

Alegreya Sans and Noto Sans Runic are unchanged from Google Fonts' repository: Regular and Medium at commit
`3fc01a2455a31f5da6614954e8fb8203c1704114`, as skald-overlay carries them, and Bold from the same commit,
`ofl/alegreyasans/`; Noto Sans Runic at commit `7380f7cebbf2250460c23fd301b51bcbab162edf`, `ofl/notosansrunic/`.

Eczar is published only as a variable font, and GPUI chooses a weight among a family's fonts, not along a
variable font's axis. `Eczar-SemiBold.ttf` is therefore the instance at weight 600 of `Eczar[wght].ttf` (SHA-256
`b52af3a3b457f9b2278612b73c97eaf28270ffc91c99e4c90471cc15bb8748c6`) from Google Fonts' repository at commit
`7380f7cebbf2250460c23fd301b51bcbab162edf`, `ofl/eczar/`, made with fontTools 4.55.3:

```sh
fonttools varLib.instancer 'Eczar[wght].ttf' wght=600 --update-name-table -o Eczar-SemiBold.ttf
```

Eczar's licence reserves no font name, so the instance keeps it.

| File | SHA-256 |
|---|---|
| `Eczar-SemiBold.ttf` | `f55533ef39bcf0bc808676de357a0023410b4dae686b1a89a925d6e4cece89a4` |
| `AlegreyaSans-Regular.ttf` | `8fab634196007afca839f1e5a6fb300976daff55d8528b590ef032f01b14ea10` |
| `AlegreyaSans-Medium.ttf` | `4b89fe7804fd1485ec2757795a53ffdb66e1206dd56f844c2d72b3c944815b43` |
| `AlegreyaSans-Bold.ttf` | `a3055a1893759bdbd7504bb22abc583769e7974c49353176eac0b03792c9fb8e` |
| `NotoSansRunic-Regular.ttf` | `615b6c1166a8c51816dc1536784acbf486547e3bed03dbfdd70910e10066793b` |
| `OFL-Eczar.txt` | `003e3a0675b0b5d38cb6a188039d33a8d747a84effec32e7f8aa6e25cf6d3e2d` |
| `OFL-AlegreyaSans.txt` | `0677891e6a143f297350d260ad766ad33bfc18ed5fa4f213acf648d6b597ec1a` |
| `OFL-NotoSansRunic.txt` | `b0fbcb9eaf0f5f415358bfefa5999ee75e18cde4a275b78285b2140a9e381865` |

Numbers are set in Alegreya Sans's lining, tabular figures (`lnum`, `tnum`); its default figures are old-style.
