"""The model's `MarkShape::Lines` drawn exactly, for fit_marks.py: one open line of any number of points, its corners
mitred, its ends round, or square and half the width beyond the last point. The outline is one polygon; coverage.py
gives its area in each pixel. With `round_corners` the corners are round too. The model's `round` is both or neither;
round ends with mitred corners show how much of a difference is the mitre's."""

import numpy as np

from coverage import coverage


def outline(points, width, round_ends, round_corners=False):
    p = np.asarray(points, float)
    half = width / 2
    along = np.diff(p, axis=0)
    along /= np.hypot(along[:, 0], along[:, 1])[:, None]
    normal = np.stack([-along[:, 1], along[:, 0]], 1)

    def side(sign):
        line = [p[0] + sign * half * normal[0]]
        for i in range(1, len(p) - 1):
            turn = along[i - 1][0] * along[i][1] - along[i - 1][1] * along[i][0]
            if round_corners and turn * sign < 0:  # the outer side
                a, b = sign * normal[i - 1], sign * normal[i]
                line += [p[i] + half * v / np.hypot(*v) for v in (a + (b - a) * k / 24 for k in range(25))]
                continue
            middle = normal[i - 1] + normal[i]
            line.append(p[i] + sign * half * middle * 2 / (middle @ middle))
        line.append(p[-1] + sign * half * normal[-1])
        return line

    def cap(centre, direction, start):
        """From the line's one side round the end to the other."""
        if not round_ends:
            return [centre + half * (direction + start), centre + half * (direction - start)]
        angle = np.linspace(0, np.pi, 33)[1:-1]
        return [centre + half * (np.cos(a) * start + np.sin(a) * direction) for a in angle]

    return np.array(side(1) + cap(p[-1], along[-1], normal[-1]) + side(-1)[::-1] + cap(p[0], -along[0], -normal[0]))


def drawn(points, width, round_ends, shape, round_corners=False):
    """The covered part of each pixel of `shape` (height, width)."""
    return np.clip(coverage(outline(points, width, round_ends, round_corners), shape[1], shape[0]), 0, 1)
