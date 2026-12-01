# /// script
# dependencies = [
#   "ray",
# ]
# ///

import time
from itertools import chain
from pathlib import Path

import pytest
import ray

TEST_INPUT = """\
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124
"""

EXPECTED_PART1 = 1227775554

EXPECTED_PART2 = 4174379265


def read_input_file(file_path: Path = Path("input")):
    with open(file_path, "r") as fp:
        data = fp.read()
    return data


@ray.remote
def find_invalid_ids(start: int, end: int) -> list[int]:
    invalid_ids = []
    for n in range(start, end + 1):
        num = str(n)
        if len(num) % 2 != 0:
            continue
        else:
            if num[: len(num) // 2] == num[len(num) // 2 :]:
                invalid_ids.append(int(num))
    return invalid_ids


def part1(contents: str) -> int:
    ranges = contents.strip().split(",")
    object_refs = []
    BATCH_SIZE = 100
    for r in ranges:
        start, end = map(int, r.strip().split("-"))
        object_refs.append(find_invalid_ids.remote(start, end))
    process_results = []
    while object_refs:
        ready_object_refs, object_refs = ray.wait(
            object_refs, num_returns=min(BATCH_SIZE, len(object_refs))
        )
        results = ray.get(ready_object_refs)
        process_results.extend(chain.from_iterable(results))
    return sum(process_results)


def is_repeated(s: str) -> bool:
    return s in (s + s)[1:-1]


@ray.remote
def find_invalid_ids_twice_or_more(start, end) -> list[int | None]:
    invalid_ids = []
    for n in range(start, end + 1):
        if is_repeated(str(n)):
            invalid_ids.append(n)
    return invalid_ids


def part2(contents: str) -> int:
    ranges = contents.strip().split(",")
    object_refs = []
    BATCH_SIZE = 100
    for r in ranges:
        start, end = map(int, r.strip().split("-"))
        object_refs.append(find_invalid_ids_twice_or_more.remote(start, end))
    process_results = []
    while object_refs:
        ready_object_refs, object_refs = ray.wait(
            object_refs, num_returns=min(BATCH_SIZE, len(object_refs))
        )
        results = ray.get(ready_object_refs)
        process_results.extend(chain.from_iterable(results))
    return sum(process_results)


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

    start = time.perf_counter()
    ray.init()
    answer = part1(contents)
    print(answer)
    print(f"Time taken: {time.perf_counter() - start:.4f} sec")

    start = time.perf_counter()
    answer = part2(contents)
    print(answer)
    print(f"Time taken: {time.perf_counter() - start:.4f} sec")
    ray.shutdown()
