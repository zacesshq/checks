import type { Check } from "./index.js";
// keep the baseline in the page so measurement never serialises document text
export async function prepare() {
  const settle = async () => {
    await document.fonts.ready;
    await new Promise<void>((done) =>
      requestAnimationFrame(() => requestAnimationFrame(() => done())),
    );
  };
  await settle();
  const rules = {
    reflow: "1.4.10",
    resize: "1.4.4",
    spacing: "1.4.12",
    targets: "2.5.8",
  };

  const collect = () =>
    Array.from(
      document.querySelectorAll<HTMLElement>("html,body,body *"),
    ).filter(
      (el) =>
        el instanceof HTMLElement &&
        !el.matches("script,style,template,option,meta,link"),
    );
  const nodes = collect();
  const saved = nodes.map((el) => ({
    el,
    style: el.getAttribute("style"),
    size: parseFloat(getComputedStyle(el).fontSize),
  }));
  const visible = (el: HTMLElement) => {
    const rect = el.getBoundingClientRect();
    if (
      !rect.width ||
      !rect.height ||
      !el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })
    )
      return false;
    const style = getComputedStyle(el);
    if (
      style.clipPath === "inset(50%)" ||
      style.clip === "rect(0px, 0px, 0px, 0px)"
    )
      return false;
    return !(
      rect.width <= 1 &&
      rect.height <= 1 &&
      style.overflow === "hidden"
    );
  };
  const selector = (el: HTMLElement) => {
    const path: string[] = [];
    for (let part: HTMLElement | null = el; part; part = part.parentElement) {
      if (part.id) {
        path.unshift("#" + CSS.escape(part.id));
        break;
      }
      let position = 1;
      for (
        let prev = part.previousElementSibling;
        prev;
        prev = prev.previousElementSibling
      )
        position++;
      path.unshift(part.localName + ":nth-child(" + position + ")");
    }
    return path.join(" > ");
  };
  const target =
    'a[href],button,input:not([type=hidden]),textarea,select,summary,[role=button],[role=switch],[role=radio],[role=slider],[role=tab],[role=checkbox],[role=link],[contenteditable=true],[tabindex]:not([tabindex="-1"])';
  const hasText = (el: HTMLElement) =>
    Array.from(el.childNodes).some(
      (n) => n.nodeType === Node.TEXT_NODE && n.textContent?.trim(),
    ) || el.matches("select,input:not([type=hidden]),textarea");
  const initialScroll = { x: window.scrollX, y: window.scrollY };
  const paths = new Map(nodes.map((el) => [el, selector(el)]));
  const baseline = new Map(
    nodes
      .filter((el) => visible(el) && hasText(el))
      .map((el) => [el, el.getBoundingClientRect()]),
  );
  const lines = () => {
    const result: { el: HTMLElement; rect: DOMRect }[] = [];
    const range = document.createRange();
    for (const el of nodes) {
      if (!visible(el)) continue;
      for (const n of el.childNodes) {
        if (n.nodeType !== Node.TEXT_NODE || !n.textContent?.trim()) continue;
        range.selectNodeContents(n);
        for (const rect of range.getClientRects())
          if (rect.width > 1 && rect.height > 1) result.push({ el, rect });
      }
    }
    return result.sort((a, b) => a.rect.top - b.rect.top);
  };
  const measure = (mode: Check, minimum: number) => {
    const found = new Map<
      string,
      {
        element: string;
        rule: string;
        measurement: string;
        box: { x: number; y: number; width: number; height: number };
      }
    >();
    function flag(
      el: HTMLElement,
      problem: string,
      detail: string,
      rect = el.getBoundingClientRect(),
    ) {
      const element = paths.get(el) ?? selector(el);
      found.set(problem + " " + element, {
        element,
        rule:
          problem === "obscured"
            ? "2.4.11"
            : problem === "coverage"
              ? "bar-height"
              : rules[mode],
        measurement: problem + " " + detail,
        box: {
          x: rect.x + scrollX,
          y: rect.y + scrollY,
          width: rect.width,
          height: rect.height,
        },
      });
    }
    const width = document.documentElement.clientWidth;
    // text may pass behind a pinned bar, but the focused control must remain visible
    const bars = new Map<HTMLElement, DOMRect>();
    const layer = (el: HTMLElement | null) => {
      for (let p = el; p; p = p.parentElement) if (bars.has(p)) return p;
      return null;
    };
    if (mode === "resize" || mode === "spacing") {
      for (const el of nodes) {
        if (
          ["sticky", "fixed"].includes(getComputedStyle(el).position) &&
          visible(el)
        )
          bars.set(el, el.getBoundingClientRect());
      }
    }
    if (mode === "resize" && bars.size) {
      const height = document.documentElement.clientHeight;
      const active = document.activeElement;
      const strips: number[][] = [];
      for (const [el, rect] of bars) {
        const top = Math.max(rect.top, 0),
          bottom = Math.min(rect.bottom, height);
        if (
          bottom <= top ||
          rect.right <= 0 ||
          rect.left >= width ||
          layer(el.parentElement)
        )
          continue;
        strips.push([top, bottom]);
      }
      let edge = 0,
        covered = 0;
      for (const [top, bottom] of strips.sort((a, b) => a[0] - b[0])) {
        covered += Math.max(0, bottom - Math.max(edge, top));
        edge = Math.max(edge, bottom);
      }
      if (covered > height / 3) {
        const bar = [...bars].find(
          ([, r]) =>
            r.bottom > 0 && r.top < height && r.right > 0 && r.left < width,
        )!;
        flag(
          bar[0],
          "coverage",
          `fixed or sticky content covers ${covered.toFixed(1)} of ${height} px`,
        );
      }
      if (
        active instanceof HTMLElement &&
        active !== document.body &&
        visible(active)
      ) {
        const box = active.getBoundingClientRect();
        const left = Math.max(0, box.left),
          right = Math.min(width, box.right);
        const top = Math.max(0, box.top),
          bottom = Math.min(height, box.bottom);
        // split at bar edges so even a thin visible strip prevents a full occlusion report
        function centres(start: number, end: number, edges: number[]) {
          const cuts = [
            start,
            ...edges.filter((n) => n > start && n < end).sort((a, b) => a - b),
            end,
          ];
          return cuts.slice(1).map((n, i) => (cuts[i] + n) / 2);
        }
        const rects = [...bars.values()];
        const xs = centres(
          left,
          right,
          rects.flatMap((r) => [r.left, r.right]),
        );
        const ys = centres(
          top,
          bottom,
          rects.flatMap((r) => [r.top, r.bottom]),
        );
        const hidden = (x: number, y: number) => {
          for (const item of document.elementsFromPoint(x, y)) {
            if (active.contains(item)) return false;
            const over = layer(item as HTMLElement);
            if (over && !over.contains(active)) return true;
          }
          return false;
        };
        if (
          right > left &&
          bottom > top &&
          xs.every((x) => ys.every((y) => hidden(x, y)))
        )
          flag(
            active,
            "obscured",
            "focus fully behind fixed or sticky content",
            box,
          );
      }
    }

    // narrow layouts can mount different controls after the viewport changes
    for (const original of mode === "reflow" ? collect() : nodes) {
      // a framework can replace a label while the font or viewport changes
      const replacement = original.isConnected
        ? null
        : document.querySelector<HTMLElement>(paths.get(original)!);
      const el =
        replacement?.textContent === original.textContent
          ? replacement
          : original;
      if (!el || !visible(el)) {
        if ((mode === "resize" || mode === "spacing") && baseline.has(original))
          flag(
            original,
            "hidden",
            "previously visible text",
            baseline.get(original),
          );
        continue;
      }
      const r = el.getBoundingClientRect();
      if (mode === "targets") {
        if (
          el.matches(target) &&
          !el.matches(":disabled") &&
          (r.width < minimum || r.height < minimum)
        )
          flag(
            el,
            "target",
            `${r.width.toFixed(1)} x ${r.height.toFixed(1)} px, minimum ${minimum} px`,
          );
        continue;
      }
      const style = getComputedStyle(el);
      if (mode === "reflow") {
        if (el === document.documentElement && el.scrollWidth > width + 1)
          flag(el, "scroll", `${el.scrollWidth} px in ${width} px`);
        if (r.left >= -1 && r.right <= width + 1) continue;
        // a table or diagram can pan inside its own scroll region
        let scrollable = false;
        for (
          let p = el.parentElement;
          p && p !== document.body;
          p = p.parentElement
        ) {
          if (
            /auto|scroll/.test(getComputedStyle(p).overflowX) &&
            p.scrollWidth > p.clientWidth
          ) {
            scrollable = true;
            break;
          }
        }
        if (!scrollable)
          flag(
            el,
            "outside",
            `x ${r.left.toFixed(1)} to ${r.right.toFixed(1)} px in ${width} px`,
          );
        continue;
      }
      if (!el.textContent?.trim() && !el.matches("textarea,input,select"))
        continue;
      const dx = el.scrollWidth - el.clientWidth,
        dy = el.scrollHeight - el.clientHeight;
      if (
        (dx > 1 && /hidden|clip/.test(style.overflowX)) ||
        (dy > 1 && /hidden|clip/.test(style.overflowY))
      ) {
        flag(
          el,
          "clipped",
          `scroll ${el.scrollWidth} x ${el.scrollHeight} px, client ${el.clientWidth} x ${el.clientHeight} px`,
        );
      }
    }
    if (mode === "resize" || mode === "spacing") {
      const spans = lines();
      for (let i = 0; i < spans.length; i++) {
        const { el, rect: a } = spans[i];
        for (
          let j = i + 1;
          j < spans.length && spans[j].rect.top < a.bottom;
          j++
        ) {
          const { el: other, rect: b } = spans[j];
          if (other === el || layer(el) !== layer(other)) continue;
          const x = Math.min(a.right, b.right) - Math.max(a.left, b.left);
          const y = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
          if (x > 1 && y > 1)
            flag(
              el,
              "overlap " + selector(other),
              `${x.toFixed(1)} x ${y.toFixed(1)} px`,
              a,
            );
        }
      }
    }
    return found;
  };
  return {
    apply(mode: Check) {
      if (mode === "resize" || mode === "spacing")
        for (const { el, size } of saved) {
          const set = (name: string, value: string) =>
            el.style.setProperty(name, value, "important");
          if (mode === "resize") set("font-size", size * 2 + "px");
          else {
            set("line-height", "1.5");
            set("letter-spacing", "0.12em");
            set("word-spacing", "0.16em");
            if (el.matches("p")) set("margin-block-end", "2em");
          }
        }
    },
    async run({ check, minimum }: { check: Check; minimum: number }) {
      const before =
        check === "resize" || check === "spacing"
          ? measure(check, 0)
          : new Map();
      this.apply(check);
      await settle();
      const after = measure(check, minimum);
      // the user may already have lost sight of focus before increasing the text size
      for (const [key, row] of before)
        if (row.rule === "2.4.11" && !after.has(key))
          after.set(key, {
            ...row,
            measurement: row.measurement + " before enlargement",
          });
      return [...after]
        .filter(
          ([key, row]) =>
            ["2.4.11", "bar-height"].includes(row.rule) || !before.has(key),
        )
        .map(([, row]) => ({
          ...row,
          box: {
            x: Math.max(0, row.box.x - 16),
            y: Math.max(0, row.box.y - 16),
            width: Math.min(1200, row.box.width + 32),
            height: Math.min(800, row.box.height + 32),
          },
        }));
    },
    async reset(check: Check) {
      if (check === "resize" || check === "spacing") this.restore();
      await settle();
      this.restoreScroll();
    },
    restoreScroll() {
      window.scrollTo({
        left: initialScroll.x,
        top: initialScroll.y,
        behavior: "instant",
      });
    },
    restore() {
      for (const { el, style } of saved) {
        if (style === null) {
          // flush pending CSSOM changes before removing a previously absent attribute
          el.setAttribute("style", "");
          el.removeAttribute("style");
        } else el.setAttribute("style", style);
      }
    },
  };
}
