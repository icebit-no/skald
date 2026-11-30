# M3 measurements

What M3 measured on Thomas's own recordings, and what Skald kept (D-73). The test set is the nynorsk one (D-72):
the 60 sentences of `research/test-set/sentences-nn.txt`, each read with a USB microphone 15–25 cm away, the Mac's
built-in microphone at about 50 cm, and the built-in microphone at about 1 m (D-71), 180 takes and 16.3 minutes in
all, transcribed to nynorsk with no prompt. Measured on 2026-11-30 with `skald bench` on an M4 Pro; the recordings
stay on Thomas's Mac. Two reports go deeper: [beam-search.md](beam-search.md) (greedy against beam 5 through
whisper.cpp) and [bokfink-bench.md](bokfink-bench.md) (NB-Whisper against Bokfink).

## Spacing errors

None. No configuration and no model split a compound or joined two words in a way the bench counts, at any
distance; a check of every take outside the bench's scoring found none either. The spacing errors that prompted
D-16 came from diktafon (greedy whisper-server, no VAD, no silence cut); they do not show in Skald on these takes.
What goes wrong at 1 m is words misheard in muffled audio. Close up, most word errors are spelling the model chose
rather than words misheard: dates written as numerals, forms such as «utsatt» for «utsett», and now and then a
bokmål form in a nynorsk text. These cost every configuration alike. Numbers and dates written short are what
Thomas wants (D-76), so for him the rates here are higher than what he meets.

## Settings, one at a time and together

NB-Whisper Large, greedy, word error rate per microphone (1893 words, 631 per microphone):

| Configuration | USB | Built-in | 1 m | All |
|---|---:|---:|---:|---:|
| Silence cut, 500 ms margin (Skald until D-73) | 9.2 % | 7.6 % | 23.9 % | 13.6 % |
| Silence not cut | 8.7 % | 7.6 % | 22.2 % | 12.8 % |
| Silence cut, 1000 ms margin (Skald from D-73) | 8.7 % | 7.6 % | 22.2 % | 12.8 % |
| Silence cut, 1500 ms margin | 8.7 % | 7.6 % | 21.9 % | 12.7 % |
| 500 ms, 80 Hz high-pass | 9.5 % | 7.3 % | 22.3 % | 13.0 % |
| 500 ms, level normalisation | 9.2 % | 8.7 % | 21.7 % | 13.2 % |
| 500 ms, RNNoise | 9.5 % | 9.2 % | 30.0 % | 16.2 % |
| Not cut, high-pass | 9.2 % | 7.6 % | 22.2 % | 13.0 % |
| Not cut, normalisation | 8.7 % | 8.6 % | 22.3 % | 13.2 % |
| Not cut, high-pass and normalisation | 9.2 % | 8.4 % | 21.2 % | 12.9 % |
| 500 ms, high-pass and normalisation | 9.5 % | 8.2 % | 21.2 % | 13.0 % |

- **The margin around the speech.** Keeping more of the audio around the speech helped on every microphone: with
  the silence not cut, 27 takes had fewer word errors and 16 more, with no more inserted words. A 1000 ms margin
  gives exactly what not cutting gives on these takes, whose silence before and after is mostly shorter than a
  second, and still cuts a long pause before or after the speech, where Whisper is most likely to write something
  that was not said. The margins were measured by changing the margin in skald-engine and running the bench, whose
  `trim` cuts with Skald's own margin.
- **High-pass and normalisation** move the rate by less than a point, and not the same way on every microphone:
  normalisation helps at 1 m and costs at the desk. Together, on top of the uncut take, they do not beat the
  uncut take alone. Left out.
- **RNNoise** makes it worse everywhere, at 1 m by six points. Left out.

## Beam search

From [beam-search.md](beam-search.md): through whisper.cpp, which writes the same text as transcribe.cpp greedily
on 173 to 174 of the 180 takes, beam 5 takes the rate from 13.7 % to 12.6 % with the silence cut at 500 ms, nearly
all at 1 m, and from 12.8 % to 12.6 % (4 words) with the silence not cut. The longer margin gets almost all of
what beam search would, at no cost, so beam search is not built into transcribe.cpp (D-73).

## Bokfink

From [bokfink-bench.md](bokfink-bench.md): Bokfink Q8_0 makes fewer word errors than NB-Whisper on every
microphone (11.5 % against 13.6 % in all, 20.3 % against 23.9 % at 1 m), much of the difference in how numbers are
written, and is four to five times faster at a quarter of the size. Both ran without vocabulary; Skald does not
yet give Bokfink the words in Kenningar. NB-Whisper stays the default until both are measured with it.
