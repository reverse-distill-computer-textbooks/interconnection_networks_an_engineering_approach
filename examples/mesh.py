"""Dimension-ordered XY routes for a rectangular on-chip mesh."""
from collections import deque


def xy(src, dst):
    x, y = src
    a, b = dst
    path = [src]
    while x != a:
        x += 1 if x < a else -1
        path.append((x, y))
    while y != b:
        y += 1 if y < b else -1
        path.append((x, y))
    return path


def distances(w, h, src):
    result = {src: 0}
    todo = deque([src])
    while todo:
        x, y = todo.popleft()
        for u, v in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= u < w and 0 <= v < h and (u, v) not in result:
                result[u, v] = result[x, y] + 1
                todo.append((u, v))
    return result


def main():
    cases = 0
    for w in range(1, 6):
        for h in range(1, 6):
            for x in range(w):
                for y in range(h):
                    src = (x, y)
                    for dst, steps in distances(w, h, src).items():
                        path = xy(src, dst)
                        assert (path[0], path[-1], len(path) - 1) == (src, dst, steps)
                        seen_y = False
                        for (a, b), (c, d) in zip(path, path[1:]):
                            assert 0 <= c < w and 0 <= d < h
                            assert abs(a - c) + abs(b - d) == 1
                            assert not (seen_y and a != c)
                            seen_y |= b != d
                        cases += 1
    print(f"mesh fixtures={cases} example_hops={len(xy((4, 1), (1, 3))) - 1}")


if __name__ == "__main__":
    main()
