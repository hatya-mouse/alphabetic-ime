# OANC n-gram model

Run the generator from the repository root:

```sh
python3 scripts/ngram-gen/generate.py
```

It downloads the official OANC XML archive, reads its sentence annotations
directly from the ZIP without extracting the corpus, and writes
`data/generated/oanc_ngrams.bin`. The temporary archive and SQLite count
database are removed automatically on success or failure. The default word
frequency cutoff is 2; lower-frequency words are grouped under `<unk>`.

The binary format stores a UTF-8 vocabulary, continuation counts, then sorted
bigram and trigram count records. `rankers::NGramRanker` applies interpolated
Kneser-Ney smoothing with an absolute discount of 0.75. Singleton n-gram
records are omitted to keep the runtime model compact, except records whose
target is `<unk>`; lower-order backoff covers pruned trigrams.
The source archive is published by the [Open American National Corpus](https://anc.org/data/oanc/download/),
which describes OANC as unrestricted for use and redistribution, including
commercial development.
