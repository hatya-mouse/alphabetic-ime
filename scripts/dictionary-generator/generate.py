from __future__ import annotations

import argparse
import re
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

AffixKind = Literal["PFX", "SFX"]
FlagMode = Literal["short", "long", "num"]

@dataclass(frozen=True)
class AffixRule:
    strip: str
    add: str
    condition: str

@dataclass(frozen=True)
class AffixGroup:
    cross: bool
    rules: list[AffixRule]

@dataclass(frozen=True)
class AffixConfig:
    encoding: str
    flag_mode: FlagMode
    rules: dict[tuple[AffixKind, str], AffixGroup]

@dataclass(frozen=True)
class DictionaryEntry:
    word: str
    flags: list[str]

def parse_flags(value: str, mode: FlagMode) -> list[str]:
    if not value:
        return []

    if mode == "num":
        return value.split(",")

    if mode == "long":
        if len(value) % 2 != 0:
            raise ValueError(f"Invalid long flags: {value!r}")

        return [
            value[i:i + 2]
            for i in range(0, len(value), 2)
        ]

    return list(value)

def parse_aff(path: Path) -> AffixConfig:
    lines = path.read_text(encoding="utf-8").splitlines()

    encoding = "UTF-8"
    flag_mode: FlagMode = "short"

    rules: dict[tuple[AffixKind, str], AffixGroup] = {}

    i = 0

    while i < len(lines):
        line = lines[i].strip()

        if not line or line.startswith("#"):
            i += 1
            continue

        parts = line.split()

        if parts[0] == "SET":
            encoding = parts[1]

        elif parts[0] == "FLAG":
            mode = parts[1]

            if mode not in ("short", "long", "num"):
                raise ValueError(f"Unsupported FLAG mode: {mode}")

            flag_mode = mode  # type: ignore[assignment]

        elif parts[0] in ("PFX", "SFX"):
            kind: AffixKind = parts[0]  # type: ignore[assignment]
            flag = parts[1]
            cross = parts[2] == "Y"
            count = int(parts[3])

            group_rules: list[AffixRule] = []

            for _ in range(count):
                i += 1

                rule_parts = lines[i].strip().split()

                if len(rule_parts) < 5:
                    raise ValueError(
                        f"Invalid affix rule at line {i + 1}: {lines[i]}"
                    )

                if rule_parts[0] != kind or rule_parts[1] != flag:
                    raise ValueError(
                        f"Unexpected affix rule at line {i + 1}"
                    )

                group_rules.append(
                    AffixRule(
                        strip=rule_parts[2],
                        add=rule_parts[3].split("/")[0],
                        condition=rule_parts[4],
                    )
                )

            rules[(kind, flag)] = AffixGroup(
                cross=cross,
                rules=group_rules,
            )

        i += 1

    return AffixConfig(
        encoding=encoding,
        flag_mode=flag_mode,
        rules=rules,
    )

def parse_dic(path: Path, config: AffixConfig) -> list[DictionaryEntry]:
    lines = path.read_text(encoding=config.encoding).splitlines()

    entries: list[DictionaryEntry] = []

    for line in lines[1:]:
        line = line.strip()

        if not line or line.startswith("#"):
            continue

        word, separator, flags = line.partition("/")

        entries.append(
            DictionaryEntry(
                word=word,
                flags=parse_flags(flags, config.flag_mode)
                if separator else [],
            )
        )

    return entries

def apply_rule(
    word: str,
    rule: AffixRule,
    kind: AffixKind,
) -> str | None:
    strip = "" if rule.strip == "0" else rule.strip
    add = "" if rule.add == "0" else rule.add

    pattern = (
        f"^(?:{rule.condition})"
        if kind == "PFX"
        else f"(?:{rule.condition})$"
    )

    if re.search(pattern, word) is None:
        return None

    if kind == "PFX":
        if strip and not word.startswith(strip):
            return None

        base = word[len(strip):]
        return add + base

    if strip and not word.endswith(strip):
        return None

    base = word[:-len(strip)] if strip else word
    return base + add

def generate(
    entries: list[DictionaryEntry],
    config: AffixConfig,
) -> set[str]:
    words: set[str] = set()

    for entry in entries:
        word = entry.word
        words.add(word)

        prefixes: list[AffixGroup] = []
        suffixes: list[AffixGroup] = []

        for flag in entry.flags:
            prefix = config.rules.get(("PFX", flag))
            suffix = config.rules.get(("SFX", flag))

            if prefix is not None:
                prefixes.append(prefix)

            if suffix is not None:
                suffixes.append(suffix)

        for group in prefixes:
            for rule in group.rules:
                result = apply_rule(word, rule, "PFX")

                if result is not None:
                    words.add(result)

        for group in suffixes:
            for rule in group.rules:
                result = apply_rule(word, rule, "SFX")

                if result is not None:
                    words.add(result)

        for prefix in prefixes:
            if not prefix.cross:
                continue

            for suffix in suffixes:
                if not suffix.cross:
                    continue

                for prefix_rule in prefix.rules:
                    intermediate = apply_rule(
                        word, prefix_rule, "PFX"
                    )

                    if intermediate is None:
                        continue

                    for suffix_rule in suffix.rules:
                        result = apply_rule(
                            intermediate, suffix_rule, "SFX"
                        )

                        if result is not None:
                            words.add(result)

    return words

def main() -> None:
    parser = argparse.ArgumentParser(
        description="Generate expanded words from a Hunspell dictionary."
    )

    parser.add_argument("dic", type=Path)
    parser.add_argument("aff", type=Path)
    parser.add_argument("output", type=Path)

    args = parser.parse_args()

    config = parse_aff(args.aff)
    entries = parse_dic(args.dic, config)

    words = generate(entries, config)

    args.output.parent.mkdir(parents=True, exist_ok=True)

    args.output.write_text(
        "\n".join(sorted(words)) + "\n",
        encoding="utf-8",
    )

    print(f"Generated {len(words):,} words")

if __name__ == "__main__":
    main()
