"""Check finished matplotlib charts without changing their data."""

from dataclasses import dataclass
from itertools import combinations

import numpy as np
from matplotlib import colors
from matplotlib.collections import PathCollection
from matplotlib.container import BarContainer
from matplotlib.markers import MarkerStyle

from ._contrast import contrast, distances


@dataclass(frozen=True)
class Limits:
    text: float = 12
    stroke: float = 1.5
    marker: float = 6
    text_ratio: float = 4.5
    graphics_ratio: float = 3
    distance: float = 0.04


@dataclass(frozen=True)
class Finding:
    rule: str
    artist: str
    message: str


def _hex(value, background=None, alpha=None):
    rgba = colors.to_rgba(value, alpha)
    if rgba[3] == 1:
        return colors.to_hex(rgba)
    if background is None:
        return None
    return colors.to_hex(
        np.array(rgba[:3]) * rgba[3]
        + np.array(colors.to_rgb(background)) * (1 - rgba[3])
    )


def _series(ax):
    for line in ax.lines:
        if line.get_visible() and len(line.get_xdata()):
            yield "line", line
    for bar in ax.containers:
        if isinstance(bar, BarContainer) and any(p.get_visible() for p in bar):
            yield "bar", bar
    for dots in ax.collections:
        if isinstance(dots, PathCollection) and dots.get_visible():
            yield "scatter", dots


def _style(kind, item):
    if kind == "line":
        return str(item.get_marker()), item.get_linestyle()
    if kind == "bar":
        return tuple(sorted({p.get_hatch() or "" for p in item}))
    return tuple(p.vertices.tobytes() for p in item.get_paths())


def _colours(kind, item):
    if kind == "line":
        return [colors.to_rgba(item.get_color(), item.get_alpha())]
    if kind == "bar":
        return [p.get_facecolor() for p in item if p.get_visible()]
    return (
        item.get_facecolors() if len(item.get_facecolors()) else item.get_edgecolors()
    )


def _labels(ax, background):
    for label in [
        ax.title,
        ax.xaxis.label,
        ax.yaxis.label,
        *ax.get_xticklabels(),
        *ax.get_yticklabels(),
        *ax.texts,
    ]:
        if label.get_visible() and label.get_text():
            yield label, background
    legend = ax.get_legend()
    if legend:
        surface = (
            _hex(legend.get_frame().get_facecolor(), background)
            if legend.get_frame_on()
            else background
        )
        for label in [legend.get_title(), *legend.get_texts()]:
            if label.get_visible() and label.get_text():
                yield label, surface


def _grid(ax):
    return [g for g in ax.get_xgridlines() + ax.get_ygridlines() if g.get_visible()]


def _axes(fig):
    fig.canvas.draw()
    for i, ax in enumerate(fig.axes, 1):
        if ax.get_visible() and ax.get_label() != "<colorbar>":
            yield f"axes {i}", ax, _hex(ax.get_facecolor(), _hex(fig.get_facecolor()))


def check(fig, *, description=None, limits=Limits()):
    """Return actionable findings. Size limits are in points at export size."""
    report = []

    def issue(rule, name, message):
        report.append(Finding(rule, name, message))

    def ratio(name, colour, surface, minimum):
        if surface is None:
            return
        score = contrast(_hex(colour, surface), surface)
        if score < minimum:
            issue("contrast", name, f"{score:.3f} to 1 is below {minimum} to 1")

    if not (description or getattr(fig, "zacess_description", "")).strip():
        issue("description", "figure", "Supply a text alternative with the figure")
    for prefix, ax, bg in _axes(fig):
        if bg is None:
            issue("background", prefix, "Unknown surface. Contrast was not checked")
        for key, value in [
            ("title", ax.get_title()),
            ("x label", ax.get_xlabel()),
            ("y label", ax.get_ylabel()),
        ]:
            if not value.strip():
                issue("label", prefix, "Add a " + key)
        for label, surface in _labels(ax, bg):
            name = prefix + " " + label.get_text()
            if label.get_fontsize() < limits.text:
                issue("text", name, f"Raise text to {limits.text} pt")
            ratio(
                name,
                colors.to_rgba(label.get_color(), label.get_alpha()),
                surface,
                limits.text_ratio,
            )
        for g in _grid(ax):
            ratio(
                prefix + " grid",
                colors.to_rgba(g.get_color(), g.get_alpha()),
                bg,
                limits.graphics_ratio,
            )
        entries = []
        for index, (kind, item) in enumerate(_series(ax), 1):
            name = f"{prefix} {kind} {index}"
            if kind == "line":
                if (
                    item.get_linestyle() != "None"
                    and item.get_linewidth() < limits.stroke
                ):
                    issue("line", name, f"Raise stroke to {limits.stroke} pt")
                if (
                    item.get_marker() not in ("", None, "None", " ")
                    and item.get_markersize() < limits.marker
                ):
                    issue("marker", name, "Enlarge the markers")
            if kind == "scatter" and np.any(item.get_sizes() < limits.marker**2):
                issue("marker", name, "Enlarge the points")
            colours = set(map(tuple, _colours(kind, item)))
            for colour in colours:
                ratio(name, colour, bg, limits.graphics_ratio)
            entries.append((kind, name, item, _style(kind, item), colours))
        direct = {t.get_text() for t in ax.texts if t.get_visible()}
        for (kind, a, x, first, one), (other, b, y, second, two) in combinations(
            entries, 2
        ):
            if kind != other:
                continue
            pair = f"{a} and {b}"
            if first == second and not {x.get_label(), y.get_label()}.issubset(direct):
                issue(
                    "colour-alone", pair, "Add different shapes, hatches or line styles"
                )
            if bg and len(one) == len(two) == 1:
                for simulation, d in distances(
                    _hex(next(iter(one)), bg), _hex(next(iter(two)), bg)
                ):
                    if d < limits.distance:
                        issue(
                            "vision",
                            pair,
                            f"{simulation} distance {d:.4f} is below {limits.distance}",
                        )
    return report


_PALETTE = (
    "#003f88",
    "#993300",
    "#006040",
    "#712588",
    "#222222",
    "#ffde54",
    "#91d7ff",
    "#ffadbd",
    "#a8f7bb",
    "#fff",
    "#000",
)
_MARKERS = ("o", "s", "^", "D", "v", "P", "X", "*")


def _pick(bg, minimum, prior=(), distance=0.04):
    if not bg:
        return None
    for c in _PALETTE:
        if contrast(c, bg) >= minimum and all(
            min(d for _, d in distances(c, p)) >= distance for p in prior
        ):
            return c
    return None


def fix(fig, *, description=None, limits=Limits()):
    """Apply conservative changes in place and return findings that still need review."""
    for _, ax, bg in _axes(fig):
        for label, surface in _labels(ax, bg):
            label.set_fontsize(max(label.get_fontsize(), limits.text))
            if (
                surface
                and contrast(
                    _hex(label.get_color(), surface, label.get_alpha()), surface
                )
                < limits.text_ratio
            ):
                ink = _pick(surface, limits.text_ratio)
                if ink:
                    label.set_color(ink)
        for g in _grid(ax):
            if (
                bg
                and contrast(_hex(g.get_color(), bg, g.get_alpha()), bg)
                < limits.graphics_ratio
            ):
                ink = _pick(bg, limits.graphics_ratio)
                if ink:
                    g.set_color(ink)
        series = list(_series(ax))
        used = []
        # keep existing distinctions, even after earlier items change shape
        original = {id(obj): _style(kind, obj) for kind, obj in series}

        for kind, item in series:
            same = [obj for typ, obj in series if typ == kind]
            index = next(i for i, obj in enumerate(same) if obj is item)
            duplicate = sum(original[id(item)] == original[id(obj)] for obj in same) > 1
            marker = _MARKERS[index % len(_MARKERS)]
            if kind == "line":
                if item.get_linewidth() > 0:
                    item.set_linewidth(max(item.get_linewidth(), limits.stroke))
                if duplicate and item.get_marker() in ("", None, "None", " "):
                    item.set_marker(marker)
                    if item.get_linestyle() == "-":
                        item.set_linestyle(("-", "--", "-.", ":")[index % 4])
                if item.get_markersize() > 0:
                    item.set_markersize(max(item.get_markersize(), limits.marker))
            elif kind == "bar" and duplicate:
                for patch in item:
                    if not patch.get_hatch():
                        patch.set_hatch(("/", "\\", "x", ".", "o")[index % 5])
            elif kind == "scatter":
                sizes = item.get_sizes()
                if len(sizes) and sizes.min() > 0 and sizes.min() < limits.marker**2:
                    item.set_sizes(sizes * (limits.marker**2 / sizes.min()))
                if (
                    duplicate
                    and len(item.get_paths()) == 1
                    and item.get_array() is None
                ):
                    shape = MarkerStyle(marker)
                    item.set_paths(
                        [shape.get_path().transformed(shape.get_transform())]
                    )
            colours = set(map(tuple, _colours(kind, item)))
            # mapped colours and varying fills may encode the data itself
            if (
                not bg
                or len(colours) != 1
                or (kind == "scatter" and item.get_array() is not None)
            ):
                continue
            rgba = next(iter(colours))
            if rgba[3] != 1:
                continue
            ink = _hex(rgba)
            if contrast(ink, bg) < limits.graphics_ratio or any(
                min(d for _, d in distances(ink, p)) < limits.distance for p in used
            ):
                choice = _pick(bg, limits.graphics_ratio, used, limits.distance)
                if choice:
                    ink = choice
                    if kind == "line":
                        item.set_color(ink)
                    elif kind == "bar":
                        for patch in item:
                            patch.set_facecolor(ink)
                    elif len(item.get_facecolors()):
                        item.set_facecolor(ink)
                    else:
                        item.set_edgecolor(ink)
            if kind == "bar" and duplicate:
                # hatches use the edge ink and must still show over a corrected fill
                edge = max(("#000000", "#ffffff"), key=lambda c: contrast(c, ink))
                for patch in item:
                    if patch.get_hatch():
                        patch.set_edgecolor(edge)
            used.append(ink)
        # matplotlib legends are proxies and do not follow artist changes
        legend = ax.get_legend()
        if legend:
            for text, proxy in zip(legend.get_texts(), legend.legend_handles):
                found = [
                    (kind, artist)
                    for kind, artist in series
                    if artist.get_label() == text.get_text()
                ]
                if len(found) != 1:
                    continue
                kind, artist = found[0]
                if kind == "line" and hasattr(proxy, "set_marker"):
                    proxy.set_marker(artist.get_marker())
                    proxy.set_linestyle(artist.get_linestyle())
                    proxy.set_linewidth(artist.get_linewidth())
                    proxy.set_color(artist.get_color())
                    proxy.set_markersize(artist.get_markersize())
                if kind == "bar" and hasattr(proxy, "set_hatch"):
                    proxy.set_facecolor(artist[0].get_facecolor())
                    proxy.set_hatch(artist[0].get_hatch())
                    proxy.set_edgecolor(artist[0].get_edgecolor())
                if (
                    kind == "scatter"
                    and isinstance(proxy, PathCollection)
                    and artist.get_array() is None
                ):
                    proxy.set_paths(artist.get_paths())
                    proxy.set_facecolor(artist.get_facecolors())
                    proxy.set_edgecolor(artist.get_edgecolors())
    return check(fig, description=description, limits=limits)
