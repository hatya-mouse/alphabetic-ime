import importlib.util
from pathlib import Path
import struct
import tempfile
import unittest
import zipfile


GENERATOR_PATH = Path(__file__).with_name("generate.py")
SPEC = importlib.util.spec_from_file_location("ngram_generator", GENERATOR_PATH)
generator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(generator)


def make_archive(path: Path, text: str, spans: list[tuple[int, int]]) -> None:
    sentence_markup = "".join(
        f'<struct type="s" from="{start}" to="{end}"/>'
        for start, end in spans
    )
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("sample.txt", text)
        archive.writestr("sample-s.xml", f"<cesAna>{sentence_markup}</cesAna>")


class GeneratorTests(unittest.TestCase):
    def test_reads_sentence_boundaries_and_skips_empty_annotations(self) -> None:
        text = "Hello world. Next sentence."
        spans = [(0, 12), (12, 12), (13, len(text))]
        with tempfile.TemporaryDirectory() as directory:
            archive_path = Path(directory) / "fixture.zip"
            make_archive(archive_path, text, spans)
            with zipfile.ZipFile(archive_path) as archive:
                self.assertEqual(
                    list(generator.iter_corpus_sentences(archive)),
                    [["hello", "world"], ["next", "sentence"]],
                )

    def test_converts_utf16_annotation_offsets(self) -> None:
        text = "Hello world. Next sentence."
        raw_text = b"\xff\xfe" + text.encode("utf-16-le")
        offsets = generator.TextOffsets(raw_text)

        self.assertEqual(offsets.slice(0, 12), "Hello world.")
        self.assertEqual(offsets.slice(13, len(text)), "Next sentence.")

    def test_generates_model_and_cleans_temporary_files(self) -> None:
        sentences = ["I like tea.", "I like tea.", "I like zorb 2."]
        text = " ".join(sentences)
        spans = []
        cursor = 0
        for sentence in sentences:
            spans.append((cursor, cursor + len(sentence)))
            cursor += len(sentence) + 1

        with tempfile.TemporaryDirectory() as directory:
            directory = Path(directory)
            corpus = directory / "fixture.zip"
            model_path = directory / "oanc_ngrams.bin"
            temporary_root = directory / "temporary"
            temporary_root.mkdir()
            make_archive(corpus, text, spans)

            old_tempdir = tempfile.tempdir
            tempfile.tempdir = str(temporary_root)
            try:
                generator.generate_model(corpus.as_uri(), model_path, 2)
            finally:
                tempfile.tempdir = old_tempdir

            self.assertEqual(list(temporary_root.iterdir()), [])
            data = model_path.read_bytes()
            magic, version, vocabulary_count, bigram_count, trigram_count = (
                struct.unpack_from(">4sHIII", data)
            )
            self.assertEqual((magic, version), (b"ANGR", 1))

            offset = 18
            vocabulary = []
            for _ in range(vocabulary_count):
                length = struct.unpack_from(">H", data, offset)[0]
                offset += 2
                vocabulary.append(data[offset : offset + length].decode("utf-8"))
                offset += length
            self.assertEqual(vocabulary[:3], ["<unk>", "<s>", "</s>"])

            continuation_counts = struct.unpack_from(
                f">{vocabulary_count}I", data, offset
            )
            self.assertGreater(continuation_counts[0], 0)
            offset += vocabulary_count * 4
            offset += bigram_count * 12 + trigram_count * 16
            self.assertEqual(offset, len(data))


if __name__ == "__main__":
    unittest.main()
