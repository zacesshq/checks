# Accessibility

Every terminal contrast result uses words, values and a named pair. We leave the colours, text size and
line wrapping to the terminal. We print no animated progress, flashing samples or
colour escapes. There are no pointer controls.

For a narrow terminal or a screen reader, use `--json` to read one property per line.
A missing measurement has a null value and the status `not_checked`. A colour vision
warning is a cue to check for another way to tell the two roles apart.

Contact [the team](mailto:contact@zacess.com) with the command, terminal and barrier.
We welcome a written description without a screenshot.

## Browser and palette checks

We use a 44 CSS pixel target minimum on Zacess pages and test with reduced motion.
Each finding names the rule and element and gives a measurement alongside the image.
The palette table names both colours and their ratio. A colour vision warning names
the simulation and pair, so the warning is readable without seeing the colours.

## Using the libraries

Use [screen reader mode](crates/terminal/README.md) for labelled fields and slower
progress. A command flag overrides the environment for one run. Status still has a word
when a host enables colour. The [chart library](packages/charts/README.md) checks
markers and patterns as well as contrast. Read the remaining findings after a fix.
The [confidence component](packages/confidence/README.md) lets readers step through
uncertain words with the keyboard. The [pytest plugin](packages/pytest-zacess/README.md)
returns the same written findings as the browser checks.
