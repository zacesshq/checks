import matplotlib.pyplot as plt
import numpy as np
import pytest
import zacess_charts as zc
from zacess_charts._contrast import contrast, distances


def test_binding():
    assert contrast("#ffffff", "#000000") == 21
    assert len(distances("#ffffff", "#ff0000")) == 3
    assert all(d == 0 for _, d in distances("#fff000", "#fff000"))


@pytest.mark.parametrize("kind", ["line", "bar", "scatter"])
def test_chart(kind):
    fig, ax = plt.subplots()
    for i, c in enumerate(["#eeeeee", "#efefef"]):
        args = {"color": c, "label": f"Group {i}"}
        x = np.arange(3) + i * 0.3
        if kind == "line":
            ax.plot(x, [1, 4, 3], linewidth=0.3, **args)
        elif kind == "scatter":
            ax.scatter(x, [1, 4, 3], s=4, **args)
        else:
            ax.bar(x, [1, 4, 3], width=0.3, **args)
    ax.set(title="Visits", xlabel="Week", ylabel="Visits")
    ax.annotate("peak", (1, 4), fontsize=7)
    ax.grid(color="#f0f0f0")
    ax.legend()
    fig.zacess_description = "Both groups peaked at four visits."
    original = ax.dataLim.bounds
    faults = {f.rule for f in zc.check(fig)}
    assert {"colour-alone", "contrast", "text", "vision"} <= faults
    assert not zc.fix(fig)
    if kind == "bar":
        from matplotlib.colors import to_hex

        for patch in ax.patches:
            assert (
                contrast(to_hex(patch.get_edgecolor()), to_hex(patch.get_facecolor()))
                >= 3
            )
    assert ax.dataLim.bounds == original
    assert not zc.fix(fig)
    plt.close(fig)


def test_semantic_scales_and_missing_labels():
    fig, ax = plt.subplots()
    dots = ax.scatter([1, 2], [2, 1], s=[2, 4], c=[5, 7])
    fig.canvas.draw()
    before = dots.get_facecolors().copy()
    report = zc.fix(fig)
    assert {"description", "label"} <= {f.rule for f in report}
    np.testing.assert_equal(before, dots.get_facecolors())
    np.testing.assert_equal(dots.get_sizes(), [36, 72])
    plt.close(fig)


def test_dark_and_translucent():
    fig, ax = plt.subplots(facecolor="black")
    ax.set_facecolor("black")
    line = ax.plot([1, 2], color="black")[0]
    zc.fix(fig)
    assert contrast(line.get_color(), "#000000") >= 3
    fig.patch.set_alpha(0)
    ax.patch.set_alpha(0)
    assert any(f.rule == "background" for f in zc.check(fig))
    plt.close(fig)


def test_release_defaults_and_override():
    assert zc.Limits() == zc.Limits(
        text=12, stroke=1.5, marker=6, text_ratio=4.5, graphics_ratio=3, distance=0.04
    )
    fig, ax = plt.subplots()
    (line,) = ax.plot([1, 2], linewidth=2)
    assert not any(f.rule == "line" for f in zc.check(fig))
    limits = zc.Limits(stroke=3)
    assert any(f.rule == "line" for f in zc.check(fig, limits=limits))
    zc.fix(fig, limits=limits)
    assert line.get_linewidth() == 3
    plt.close(fig)
