#!/usr/bin/env python3

import argparse
from array import array
from collections import Counter
import os
from pathlib import Path
import re
import sqlite3
import struct
import tempfile
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from bisect import bisect_left


OANC_URL = (
    "https://github.com/nancyide/anc-website/releases/download/"
    "datasets-2026-09-25/OANC-1.0.1-UTF8.zip"
)
MAGIC = b"ANGR"
FORMAT_VERSION = 1
MIN_NGRAM_COUNT = 2
UNKNOWN = "<unk>"
BOS = "<s>"
EOS = "</s>"
TOKEN_PATTERN = re.compile(
    r"[a-z]+(?:['’][a-z]+)*(?:-[a-z]+(?:['’][a-z]+)*)*|\d+"
)
BIGRAM_UPSERT = """
    INSERT INTO bigrams (history, word, count) VALUES (?, ?, ?)
    ON CONFLICT(history, word) DO UPDATE SET count = count + excluded.count
"""
TRIGRAM_UPSERT = """
    INSERT INTO trigrams (history1, history2, word, count) VALUES (?, ?, ?, ?)
    ON CONFLICT(history1, history2, word) DO UPDATE SET count = count + excluded.count
"""
BIGRAM_RECORD = struct.Struct(">III")
TRIGRAM_RECORD = struct.Struct(">IIII")


class TextOffsets:
    def __init__(self, raw_text: bytes) -> None:
        if raw_text.startswith((b"\xff\xfe", b"\xfe\xff")):
            self.text = raw_text.decode("utf-16")
            self.utf16_offsets = array("I", [0])
            units = 0
            for character in self.text:
                units += 2 if ord(character) > 0xFFFF else 1
                self.utf16_offsets.append(units)
        else:
            self.text = raw_text.decode("utf-8-sig")
            self.utf16_offsets = None

    def slice(self, start: int, end: int) -> str:
        if self.utf16_offsets is None:
            if start < 0 or end < start or end > len(self.text):
                raise ValueError(f"invalid text span {start}:{end}")
            return self.text[start:end]

        start_index = bisect_left(self.utf16_offsets, start)
        end_index = bisect_left(self.utf16_offsets, end)
        if (
            start_index >= len(self.utf16_offsets)
            or end_index >= len(self.utf16_offsets)
            or self.utf16_offsets[start_index] != start
            or self.utf16_offsets[end_index] != end
        ):
            raise ValueError(f"invalid UTF-16 text span {start}:{end}")
        return self.text[start_index:end_index]


def sentence_ranges(annotation: bytes, filename: str) -> list[tuple[int, int]]:
    try:
        root = ET.fromstring(annotation)
    except ET.ParseError as error:
        raise ValueError(f"invalid sentence annotation {filename}: {error}") from error

    ranges = []
    for element in root.iter():
        if element.tag.rsplit("}", 1)[-1] != "struct" or element.get("type") != "s":
            continue
        try:
            start = int(element.attrib["from"])
            end = int(element.attrib["to"])
        except (KeyError, ValueError) as error:
            raise ValueError(f"invalid sentence span in {filename}") from error
        if start < 0 or end < start:
            raise ValueError(f"invalid sentence span {start}:{end} in {filename}")
        if end > start:
            ranges.append((start, end))

    ranges.sort()
    return ranges


def iter_document_sentences(
    archive: zipfile.ZipFile, sentence_annotation: str, text_filename: str
):
    offsets = TextOffsets(archive.read(text_filename))
    ranges = sentence_ranges(archive.read(sentence_annotation), sentence_annotation)
    for start, end in ranges:
        try:
            sentence = offsets.slice(start, end)
        except ValueError as error:
            raise ValueError(f"{sentence_annotation}: {error}") from error
        tokens = [
            match.group().replace("’", "'")
            for match in TOKEN_PATTERN.finditer(sentence.lower())
        ]
        if tokens:
            yield tokens


def iter_corpus_sentences(archive: zipfile.ZipFile):
    names = set(archive.namelist())
    annotations = sorted(name for name in names if name.endswith("-s.xml"))
    if not annotations:
        raise ValueError("the archive contains no OANC sentence annotations (*-s.xml)")

    for annotation in annotations:
        text_filename = annotation[:-len("-s.xml")] + ".txt"
        if text_filename not in names:
            raise ValueError(f"missing primary text for sentence annotation {annotation}")
        yield from iter_document_sentences(archive, annotation, text_filename)


def download_archive(destination: Path, url: str) -> None:
    print(f"Downloading OANC from {url}", flush=True)
    with urllib.request.urlopen(url, timeout=60) as response, destination.open("wb") as output:
        total_size = int(response.headers.get("Content-Length", "0"))
        downloaded = 0
        while chunk := response.read(1024 * 1024):
            output.write(chunk)
            downloaded += len(chunk)
            if downloaded // (32 * 1024 * 1024) != (downloaded - len(chunk)) // (
                32 * 1024 * 1024
            ):
                if total_size:
                    print(
                        f"Downloaded {downloaded / total_size:.0%} "
                        f"({downloaded // (1024 * 1024)} MiB)",
                        flush=True,
                    )
                else:
                    print(f"Downloaded {downloaded // (1024 * 1024)} MiB", flush=True)


def create_database(path: Path) -> sqlite3.Connection:
    connection = sqlite3.connect(path)
    connection.execute("PRAGMA journal_mode = OFF")
    connection.execute("PRAGMA synchronous = OFF")
    connection.execute("PRAGMA temp_store = FILE")
    connection.execute("PRAGMA cache_size = -65536")
    connection.execute(
        "CREATE TABLE bigrams (history INTEGER, word INTEGER, count INTEGER, "
        "PRIMARY KEY (history, word)) WITHOUT ROWID"
    )
    connection.execute(
        "CREATE TABLE trigrams (history1 INTEGER, history2 INTEGER, word INTEGER, "
        "count INTEGER, PRIMARY KEY (history1, history2, word)) WITHOUT ROWID"
    )
    return connection


def flush_counts(
    connection: sqlite3.Connection,
    bigram_counts: Counter,
    trigram_counts: Counter,
) -> None:
    if not bigram_counts and not trigram_counts:
        return
    with connection:
        connection.executemany(
            BIGRAM_UPSERT,
            ((history, word, count) for (history, word), count in bigram_counts.items()),
        )
        connection.executemany(
            TRIGRAM_UPSERT,
            (
                (history1, history2, word, count)
                for (history1, history2, word), count in trigram_counts.items()
            ),
        )
    bigram_counts.clear()
    trigram_counts.clear()


def count_ngrams(
    archive: zipfile.ZipFile,
    connection: sqlite3.Connection,
    word_ids: dict[str, int],
    unknown_id: int,
    bos_id: int,
    eos_id: int,
) -> int:
    bigram_counts: Counter = Counter()
    trigram_counts: Counter = Counter()
    token_count = 0
    sentence_count = 0

    for tokens in iter_corpus_sentences(archive):
        ids = [word_ids.get(token, unknown_id) for token in tokens]
        sequence = [bos_id, bos_id, *ids, eos_id]
        for index in range(1, len(sequence)):
            bigram_counts[(sequence[index - 1], sequence[index])] += 1
        for index in range(2, len(sequence)):
            trigram_counts[
                (sequence[index - 2], sequence[index - 1], sequence[index])
            ] += 1

        token_count += len(tokens)
        sentence_count += 1
        if (
            len(bigram_counts) + len(trigram_counts) >= 100_000
            or sentence_count % 100_000 == 0
        ):
            flush_counts(connection, bigram_counts, trigram_counts)
        if sentence_count % 100_000 == 0:
            print(f"Counted {sentence_count:,} sentences", flush=True)

    flush_counts(connection, bigram_counts, trigram_counts)
    if sentence_count == 0:
        raise ValueError("no word-bearing sentences were found in the OANC archive")
    print(
        f"Counted {token_count:,} tokens in {sentence_count:,} sentences",
        flush=True,
    )
    return token_count


def write_model(
    connection: sqlite3.Connection,
    vocabulary: list[str],
    output: Path,
) -> None:
    unknown_id = vocabulary.index(UNKNOWN)
    bigram_count = connection.execute(
        "SELECT COUNT(*) FROM bigrams WHERE count >= ? OR word = ?",
        (MIN_NGRAM_COUNT, unknown_id),
    ).fetchone()[0]
    trigram_count = connection.execute(
        "SELECT COUNT(*) FROM trigrams WHERE count >= ? OR word = ?",
        (MIN_NGRAM_COUNT, unknown_id),
    ).fetchone()[0]
    if max(len(vocabulary), bigram_count, trigram_count) > 0xFFFFFFFF:
        raise ValueError("ngram model exceeds the binary format's record limit")

    descriptor, temporary_name = tempfile.mkstemp(
        prefix=f".{output.name}.", suffix=".tmp", dir=output.parent
    )
    try:
        with os.fdopen(descriptor, "wb") as model:
            model.write(
                struct.pack(
                    ">4sHIII",
                    MAGIC,
                    FORMAT_VERSION,
                    len(vocabulary),
                    bigram_count,
                    trigram_count,
                )
            )
            for word in vocabulary:
                encoded = word.encode("utf-8")
                if len(encoded) > 0xFFFF:
                    raise ValueError(f"vocabulary item is too long: {word!r}")
                model.write(struct.pack(">H", len(encoded)))
                model.write(encoded)

            continuation_counts = [0] * len(vocabulary)
            for word_id, count in connection.execute(
                "SELECT word, COUNT(*) FROM bigrams "
                "WHERE count >= ? OR word = ? GROUP BY word",
                (MIN_NGRAM_COUNT, unknown_id),
            ):
                continuation_counts[word_id] = count
            for count in continuation_counts:
                model.write(struct.pack(">I", count))

            buffer = bytearray()
            for history, word, count in connection.execute(
                "SELECT history, word, count FROM bigrams "
                "WHERE count >= ? OR word = ? ORDER BY history, word",
                (MIN_NGRAM_COUNT, unknown_id),
            ):
                if count > 0xFFFFFFFF:
                    raise ValueError("bigram count exceeds the binary format's limit")
                buffer.extend(BIGRAM_RECORD.pack(history, word, count))
                if len(buffer) >= 1024 * 1024:
                    model.write(buffer)
                    buffer.clear()
            model.write(buffer)

            buffer.clear()
            for history1, history2, word, count in connection.execute(
                "SELECT history1, history2, word, count "
                "FROM trigrams WHERE count >= ? OR word = ? "
                "ORDER BY history1, history2, word",
                (MIN_NGRAM_COUNT, unknown_id),
            ):
                if count > 0xFFFFFFFF:
                    raise ValueError("trigram count exceeds the binary format's limit")
                buffer.extend(TRIGRAM_RECORD.pack(history1, history2, word, count))
                if len(buffer) >= 1024 * 1024:
                    model.write(buffer)
                    buffer.clear()
            model.write(buffer)

            model.flush()
            os.fsync(model.fileno())
        os.chmod(temporary_name, 0o644)
        os.replace(temporary_name, output)
    finally:
        if os.path.exists(temporary_name):
            os.unlink(temporary_name)

    print(
        f"Wrote {output} ({output.stat().st_size / (1024 * 1024):.1f} MiB; "
        f"{bigram_count:,} bigrams; {trigram_count:,} trigrams)",
        flush=True,
    )


def generate_model(url: str, output: Path, min_word_count: int) -> None:
    if min_word_count < 1:
        raise ValueError("--min-word-count must be at least 1")
    output.parent.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="oanc-ngram-gen-") as temporary_directory:
        temporary_path = Path(temporary_directory)
        archive_path = temporary_path / "oanc.zip"
        database_path = temporary_path / "counts.sqlite3"
        download_archive(archive_path, url)

        with zipfile.ZipFile(archive_path) as archive:
            word_frequencies: Counter = Counter()
            sentence_count = 0
            for tokens in iter_corpus_sentences(archive):
                word_frequencies.update(tokens)
                sentence_count += 1
                if sentence_count % 100_000 == 0:
                    print(f"Read {sentence_count:,} sentences", flush=True)
            if not word_frequencies:
                raise ValueError("no word-bearing sentences were found in the OANC archive")

            retained_words = sorted(
                word
                for word, count in word_frequencies.items()
                if count >= min_word_count and word not in {UNKNOWN, BOS, EOS}
            )
            vocabulary = [UNKNOWN, BOS, EOS, *retained_words]
            word_ids = {word: index for index, word in enumerate(vocabulary)}
            unknown_id = word_ids[UNKNOWN]
            bos_id = word_ids[BOS]
            eos_id = word_ids[EOS]
            print(
                f"Vocabulary: {len(vocabulary):,} entries "
                f"(minimum word count {min_word_count})",
                flush=True,
            )

            connection = create_database(database_path)
            try:
                count_ngrams(
                    archive,
                    connection,
                    word_ids,
                    unknown_id,
                    bos_id,
                    eos_id,
                )
                write_model(connection, vocabulary, output)
            finally:
                connection.close()


def main() -> None:
    parser = argparse.ArgumentParser(
        description=(
            "Download OANC, build an interpolated Kneser-Ney ngram model, "
            "and remove all temporary corpus files."
        )
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parents[2]
        / "data"
        / "generated"
        / "oanc_ngrams.bin",
        help="output model path (default: data/generated/oanc_ngrams.bin)",
    )
    parser.add_argument(
        "--min-word-count",
        type=int,
        default=2,
        help="map words below this corpus frequency to <unk> (default: 2)",
    )
    parser.add_argument("--url", default=OANC_URL, help=argparse.SUPPRESS)
    arguments = parser.parse_args()

    try:
        generate_model(arguments.url, arguments.output.resolve(), arguments.min_word_count)
    except (OSError, sqlite3.Error, ValueError, zipfile.BadZipFile) as error:
        parser.exit(1, f"ngram generation failed: {error}\n")


if __name__ == "__main__":
    main()
