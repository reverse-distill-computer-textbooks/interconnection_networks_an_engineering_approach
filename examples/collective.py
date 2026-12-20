"""Synchronous hypercube all-reduce with independent group-sum checks."""


def all_reduce(values):
    if not values or len(values) & (len(values) - 1):
        raise ValueError("participant count must be a power of two")
    values = list(values)
    stages = []
    bit = 1
    while bit < len(values):
        values = [x + values[i ^ bit] for i, x in enumerate(values)]
        stages.append(values)
        bit *= 2
    return stages


def main():
    cases = rounds = 0
    for k in range(6):
        n = 1 << k
        for salt in range(41):
            xs = [(i * i + 7 * salt * i + salt) % 31 - 15 for i in range(n)]
            for level, row in enumerate(all_reduce(xs), 1):
                width = 1 << level
                assert len(row) == n
                for i, total in enumerate(row):
                    lo = i // width * width
                    assert total == sum(xs[lo:lo+width])
                rounds += 1
            cases += 1
    for bad in ([], [0] * 3, [0] * 6):
        try:
            all_reduce(bad)
        except ValueError:
            pass
        else:
            raise AssertionError("accepted an invalid size")
    result = all_reduce([3, -1, 8, 2])[-1][0]
    print(f"collective fixtures={cases} phases={rounds} example_total={result}")


if __name__ == "__main__":
    main()
