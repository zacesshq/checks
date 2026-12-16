# Check a matplotlib figure

```python
import matplotlib.pyplot as plt
import zacess_charts as zc

fig, ax = plt.subplots()
ax.plot([1, 2, 3], [4, 7, 5], linewidth=0.6, color="#dddddd")
ax.set(title="Weekly visits", xlabel="Week", ylabel="Visits")
fig.zacess_description = "Visits peaked at seven in week two."
print(zc.check(fig))
remaining = zc.fix(fig)
```

For the wheel use `python -m pip install zacess-charts`.
Install from the workspace with `python -m pip install ./packages/charts` in a virtual
environment with Python 3.10 or later and stable Rust. Run `python -m pytest packages/charts/tests`
with pytest installed. The [notebook](https://github.com/zacesshq/checks/blob/main/packages/charts/examples.ipynb) compares line, bar and scatter
charts before and after correction. Each example includes its source values.

## What we measure

We check series, tick labels, legends, annotations and visible grid lines. The default
minimum sizes are 12 pt for text, 1.5 pt for lines and 6 pt for markers at the figure's
original size. Scatter sizes use square points. We use 4.5:1 for text, 3:1 for graphics
and 0.04 OKLab distance after colour vision simulation. These are the release defaults.
Pass a `Limits` instance to change them. Contrast and simulation run in the Rust core.

We compare styles within each chart type and recognise direct labels by matching
annotation text to series labels. Check their placement by eye. We flag missing titles,
axis labels and descriptions. Supply a description as shown above or with the
`description` argument. Include it with the saved chart in your report or web page.

## After a fix

We keep the data, enlarge small elements and vary markers, line styles and hatching.
We check replacement colours against the surface and prior choices. We leave mapped
colours and varying fills for review. We cannot infer what a manually chosen series
colour means. Check semantic colours, custom legends, any remaining findings and
the final layout before using a corrected figure. An unknown background has no proof.
