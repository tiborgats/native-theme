"""CSS shadow layers as the model states them (the specification of 0.8.3, §4), for the fit scripts beside this folder.

A layer is the part's box grown by `spread`, moved down by `down`, blurred by a Gaussian with
sigma = blur / 2, drawn at alpha `alpha`. The blur is separable, so the blurred shape is a sum over
its rows: the error function across, each row with its half width, times the error function down.
The rows between the corners are one slab, a corner has 4 rows a pixel; every pixel is averaged over
its area."""

import numpy as np
from scipy.special import ndtr

SUB = 4


def ramp(t, sigma):
    """The integral of the Gaussian's distribution function."""
    z = t / sigma
    return sigma * (z * ndtr(z) + np.exp(-np.minimum(z * z / 2, 700.0)) / np.sqrt(2 * np.pi))


def blurred(box, radius, blur, width, height):
    """Coverage of each pixel by the rounded box (x0, y0, x1, y1), blurred; plain where blur is 0."""
    x0, y0, x1, y1 = box
    if x1 <= x0 or y1 <= y0:
        return np.zeros((height, width))
    radius = max(0.0, min(radius, (x1 - x0) / 2, (y1 - y0) / 2))
    sigma = max(blur / 2.0, 1e-3)
    count = max(1, int(np.ceil(radius * SUB))) if radius > 0 else 0
    cuts = radius * np.arange(count + 1) / max(count, 1)
    middle = (cuts[:-1] + cuts[1:]) / 2
    inset = radius - np.sqrt(np.maximum(radius ** 2 - (radius - middle) ** 2, 0))
    top = np.concatenate([y0 + cuts[:-1], [y0 + radius], y1 - cuts[1:]])
    bottom = np.concatenate([y0 + cuts[1:], [y1 - radius], y1 - cuts[:-1]])
    inset = np.concatenate([inset, [0.0], inset])
    xs = np.arange(width + 1)[None, :]
    across = np.diff(ramp(xs - (x0 + inset)[:, None], sigma) - ramp(xs - (x1 - inset)[:, None], sigma), axis=1)
    ys = np.arange(height + 1)[:, None]
    down = np.diff(ramp(ys - top[None, :], sigma) - ramp(ys - bottom[None, :], sigma), axis=0)
    return np.clip(down @ across, 0, 1)


def layers_alpha(box, radius, layers, width, height):
    """Alpha of the layers (alpha, blur, spread, down) over each other, the box itself not cut out."""
    clear = np.ones((height, width))
    for alpha, blur, spread, down in layers:
        grown = (box[0] - spread, box[1] - spread + down, box[2] + spread, box[3] + spread + down)
        r = max(radius + spread, 0.0) if radius > 0 else 0.0
        clear *= 1 - alpha * blurred(grown, r, blur, width, height)
    return 1 - clear
