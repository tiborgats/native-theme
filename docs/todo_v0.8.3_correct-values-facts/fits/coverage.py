"""Exact area coverage of a closed polygon on a grid of pixels, for the fit scripts beside this folder."""

import numpy as np


def coverage(points, width, height):
    """The covered part (0 to 1) of each pixel [y, x] by the polygon `points` (x, y in pixels)."""
    acc = np.zeros((height, width + 1))
    polygon = np.asarray(points, float)
    for (x0, y0), (x1, y1) in zip(polygon, np.roll(polygon, -1, 0)):
        if y0 == y1:
            continue
        sign = 1.0
        if y0 > y1:
            x0, y0, x1, y1, sign = x1, y1, x0, y0, -1.0
        slope = (x1 - x0) / (y1 - y0)
        y, end = max(y0, 0.0), min(y1, height)
        while y < end - 1e-12:
            row = int(y + 1e-12)
            to = min(row + 1, end)
            a, b = x0 + (y - y0) * slope, x0 + (to - y0) * slope
            low, high = min(a, b), max(a, b)
            part = (to - y) * sign
            y = to
            if high <= 0:
                acc[row, 0] += part
            elif low < width:
                first = int(max(low, 0))
                last = int(min(max(high, 0), width - 1))
                edges = np.arange(first, last + 2, dtype=float)
                if high - low < 1e-12:
                    right = np.clip(edges - low, 0, None)
                else:
                    right = np.where(edges <= low, 0, np.where(edges >= high, edges - (low + high) / 2,
                                     np.clip(edges - low, 0, None) ** 2 / (2 * (high - low))))
                for k, v in enumerate(np.diff(np.concatenate([[0], np.diff(right), [1.0]]))):
                    acc[row, first + k] += part * v
    return np.abs(np.cumsum(acc, 1)[:, :width])


def bezier(p0, p1, p2, p3, steps=60):
    t = np.linspace(0, 1, steps + 1)[:, None]
    p0, p1, p2, p3 = (np.array(p, float) for p in (p0, p1, p2, p3))
    return (1 - t) ** 3 * p0 + 3 * (1 - t) ** 2 * t * p1 + 3 * (1 - t) * t * t * p2 + t ** 3 * p3
