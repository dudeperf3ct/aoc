from pathlib import Path

import pytest

TEST_INPUT = """\
987654321111111
811111111111119
234234234234278
818181911112111
"""

EXPECTED_PART1 = 357

EXPECTED_PART2 = 3121910778619


def read_input_file(file_path: Path = Path("input")):
    with open(file_path, "r") as fp:
        data = fp.read()
    return data


def find_largest_joltage(batteries, num_valid) -> int: ...


def part1(contents: str, num_valid: int = 2) -> int:
    result = []
    bank = contents.splitlines()
    for b in bank:
        result.append(find_largest_joltage(b, num_valid))
    return sum(result)


def part2(contents: str, num_valid: int = 12) -> int:
    result = []
    bank = contents.splitlines()
    for b in bank:
        result.append(find_largest_joltage(b, num_valid))
    return sum(result)


@pytest.mark.parametrize(
    ("test_input", "expected"),
    ((TEST_INPUT, EXPECTED_PART1),),
)
def test_part1(test_input: str, expected: int) -> None:
    assert part1(test_input) == expected


@pytest.mark.parametrize(
    ("test_input", "expected"),
    ((TEST_INPUT, EXPECTED_PART2),),
)
def test_part2(test_input: str, expected: int) -> None:
    assert part2(test_input) == expected


if __name__ == "__main__":
    contents = read_input_file("input")

    answer = part1(contents)
    print(answer)
