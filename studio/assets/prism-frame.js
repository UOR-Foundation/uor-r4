const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["./panels-Cw7AMNiX.js","./preload-helper-C1FmrZbK.js"])))=>i.map(i=>d[i]);
var Ie=Object.defineProperty;var Be=(r,e,n)=>e in r?Ie(r,e,{enumerable:!0,configurable:!0,writable:!0,value:n}):r[e]=n;var me=(r,e,n)=>Be(r,typeof e!="symbol"?e+"":e,n);import{_ as He}from"./preload-helper-C1FmrZbK.js";const je=`/* The Prism frame: the top bar every Prism app opens in, as one web component.
 * This sheet lives in the component's shadow root, so no host page can break
 * it and it breaks no host page. Colour, radius, border, ring, duration and
 * easing come from the Hologram brand kit's tokens, inherited from the page
 * (the component brings them when a page has none). The one exception is the
 * spectrum line, the UOR Foundation's header spectrum, named below. */

:host {
  /* The page's scale, so the frame looks the same on any host. */
  --text-14: 0.875rem;
  --text-16: 1rem;
  --space-1: 0.25rem;
  --space-2: 0.5rem;
  --space-3: 0.75rem;
  --space-4: 1rem;
  --margin: 1rem;
  --column: 45rem;
  --control: 2.25rem;
  --bar-control: 2rem;
  --touch: 3rem;
  /* A bar button's hit box: its circle on a fine pointer, 48 px on a coarse one. */
  --hit: var(--bar-control);
  --radius-control: calc(var(--radius) - 2px);
  --safe-top: env(safe-area-inset-top, 0px);
  --safe-left: env(safe-area-inset-left, 0px);
  --safe-right: env(safe-area-inset-right, 0px);

  --spectrum-red: #fb5661;
  --spectrum-orange: #fa792e;
  --spectrum-amber: #f9cf24;
  --spectrum-yellow: #f6e41e;
  --spectrum-green: #25d05e;
  --spectrum-cyan: #20d0f3;
  --spectrum-blue: #4f81f8;
  --spectrum-violet: #ae6ff6;
  --spectrum-pink: #f368c5;
  --spectrum: linear-gradient(100deg,
    var(--spectrum-red) 0%, var(--spectrum-orange) 7%, var(--spectrum-amber) 14%, var(--spectrum-yellow) 19%,
    var(--spectrum-green) 25%, var(--spectrum-cyan) 31%, var(--spectrum-blue) 38%, var(--spectrum-violet) 45%,
    var(--spectrum-pink) 48%, var(--spectrum-red) 50%, var(--spectrum-orange) 57%, var(--spectrum-amber) 64%,
    var(--spectrum-yellow) 69%, var(--spectrum-green) 75%, var(--spectrum-cyan) 81%, var(--spectrum-blue) 88%,
    var(--spectrum-violet) 95%, var(--spectrum-pink) 98%, var(--spectrum-red) 100%);

  /* The chrome: the bar and the margin around the app are the brand's chrome
   * surface; the app shows through a rounded window inset into it. The bar
   * is exactly the height the page reserves for it, so the window's top
   * edge is the bar's bottom edge. */
  --chrome: var(--sidebar, var(--muted));
  /* The address: on the light chrome a white field, on the dark one barely
   * off the chrome, its hairline drawing it at 3:1 or more (WCAG 1.4.11). */
  --field: light-dark(var(--card), color-mix(in oklab, var(--chrome), var(--foreground) 3%));
  --field-border: var(--muted-foreground);
  --gutter: 0.5rem;
  --window-radius: 0.75rem;
  --frame-height: calc(var(--safe-top) + var(--bar-control) + 0.875rem);

  display: block;
  position: sticky;
  top: 0;
  z-index: 10;
  color: var(--foreground);
  font-family: var(--font-sans);
  font-size: var(--text-16);
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}
@media (min-width: 600px) { :host { --margin: 1.5rem; } }
@media (min-width: 840px) { :host { --column: 80rem; } }
/* Touch: the bar looks the same, and every control in it takes a 48 px tap. */
@media (pointer: coarse) { :host { --hit: var(--touch); } }
/* The theme is the page's colour scheme, which the page sets before its
 * first paint; once the script runs the host says it too, for a page that
 * sets none. */
:host([dark]) { color-scheme: dark; }

* { box-sizing: border-box; }
[hidden] { display: none !important; }

:focus-visible {
  outline: var(--ring-width) solid var(--ring);
  outline-offset: var(--ring-offset);
}

/* Controls, as the page draws them: 36 px on a fine pointer, 48 on a coarse one. */
button, input, .ghost { font: inherit; font-size: var(--text-14); }
button {
  min-height: var(--control);
  padding: 0 var(--space-4);
  border-radius: var(--radius-control);
  border: var(--border-width) solid var(--border);
  background: var(--secondary);
  color: var(--secondary-foreground);
  font-weight: 500;
  cursor: pointer;
  transition: background var(--duration) var(--ease), color var(--duration) var(--ease), border-color var(--duration) var(--ease);
}
button:hover { background: var(--accent); }
button:active { background: var(--accent-pressed); }
button.primary { background: var(--primary); color: var(--primary-foreground); border-color: var(--primary); }
button.primary:hover { background: var(--primary-hover); border-color: var(--primary-hover); }
.ghost, button.ghost {
  display: inline-flex;
  align-items: center;
  min-height: var(--control);
  padding: 0 var(--space-3);
  border-radius: var(--radius-control);
  border: var(--border-width) solid transparent;
  background: transparent;
  color: var(--muted-foreground);
  text-decoration: none;
  font-weight: 500;
}
.ghost:hover, button.ghost:hover { background: var(--accent); color: var(--accent-foreground); }
.chip {
  display: inline-flex;
  align-items: center;
  border-radius: var(--radius-control);
  border: var(--border-width) solid var(--border);
  transition: background var(--duration) var(--ease), color var(--duration) var(--ease);
}
.chip-wait { color: var(--muted-foreground); }
.chip-good { color: var(--success); }
.chip-bad { color: var(--destructive); }

/* The bar: the host is sticky, the bar paints the chrome edge to edge. */
.bar {
  position: relative;
  padding-top: var(--safe-top);
  background: var(--chrome);
  container: bar / inline-size;
}

/* The window: the app is seen through a rounded opening in the chrome, a
 * small margin from every edge, as a desktop shows an app's window. It is
 * one fixed layer whose shadow paints the chrome around the opening, with a
 * hairline just inside its edge; it takes no clicks and moves nothing, so
 * the page keeps its own layout and scroll, and content scrolls away under
 * the window's edges.
 * A page may open a panel beside the window, on the chrome, by setting
 * --prism-aside on <html> to the panel's width: the window and the bar both
 * end that far from the right edge, so the app narrows and the panel sits
 * next to it, never over it. The page animates it (it is registered there). */
.canvas {
  position: fixed;
  top: var(--frame-height);
  left: calc(var(--gutter) + var(--safe-left));
  right: calc(var(--gutter) + var(--safe-right) + var(--prism-aside, 0px));
  bottom: max(var(--gutter), env(safe-area-inset-bottom, 0px));
  border-radius: var(--window-radius);
  box-shadow: inset 0 0 0 var(--border-width) var(--border), 0 0 0 100vmax var(--chrome);
  pointer-events: none;
}

@keyframes spectrum-drift { to { background-position: 200% 0; } }

/* The bar's three parts, as a browser lays them out: home on the left, the
 * address filling the width between, the app's controls on the right; all
 * of it spans the chrome, edge to edge, its controls in line with the
 * window's edges. One line; at 200 percent text it wraps rather than
 * overflow, and the window moves down with it. */
.inner {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  /* 8 px of chrome above the controls, 6 px below them to the window's edge. */
  padding: 0.5rem calc(var(--gutter) + var(--safe-right) + var(--prism-aside, 0px)) 0.375rem calc(var(--gutter) + var(--safe-left));
}
.start, .end { flex: none; display: flex; align-items: center; gap: var(--space-2); }
.end { justify-content: flex-end; }

/* Icons: 20 px line drawings, a fine even stroke, in the text colour of
 * whatever holds them. */
svg {
  flex: none;
  width: 1.25rem;
  height: 1.25rem;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.75;
  stroke-linecap: round;
  stroke-linejoin: round;
}
/* Brand marks are filled shapes, not line drawings. */
svg.gh, svg.fill { fill: currentColor; stroke: none; }

/* The bar's buttons, as Lovable and Claude draw them: a bare 16 px line
 * icon in a quiet grey that brightens on hover over a soft square tint.
 * The tint is drawn under the icon, so on a touch screen the button's hit
 * box grows to 48 px around it and the bar keeps its height. */
.ghost.icon {
  position: relative;
  isolation: isolate;
  flex: none;
  justify-content: center;
  height: var(--hit);
  min-height: var(--hit);
  margin-block: calc((var(--bar-control) - var(--hit)) / 2);
  padding: 0;
  border: 0;
  transition: color var(--duration) var(--ease);
}
.ghost.icon {
  width: var(--hit);
  margin-inline: calc((var(--bar-control) - var(--hit)) / 2);
  color: var(--muted-foreground);
}
.ghost.icon, .ghost.icon:hover, .ghost.icon:active { background: none; }
.ghost.icon::before {
  content: "";
  position: absolute;
  z-index: -1;
  border: var(--border-width) solid transparent;
  transition: background var(--duration) var(--ease), transform var(--duration) var(--ease);
}
.ghost.icon::before { inset: calc((var(--hit) - var(--bar-control)) / 2); border-radius: var(--radius-control); }
.ghost.icon svg { width: 1rem; height: 1rem; stroke-width: 1.6; }
.ghost.icon svg.gh { width: 0.9375rem; height: 0.9375rem; }
/* GitHub with its stars: the mark, then GitHub's own star in its gold and
 * the count beside it, one quiet pill; the count in the muted grey and
 * tabular figures, so it reads as a figure. */
#github .stars { display: none; }
/* In the address, beside share: a small pill the height of share's circle. */
#github.starred { width: auto; gap: 0.375rem; padding-inline: 0.5rem; margin-inline: calc((1.5rem - var(--hit)) / 2 + 0.25rem) 0; }
#github.starred::before { inset: calc((var(--hit) - 1.5rem) / 2) 0; border-radius: 999px; }
#github.starred .stars { display: inline-flex; align-items: center; gap: 0.25rem; font-size: 0.8125rem; font-weight: 500; font-variant-numeric: tabular-nums; letter-spacing: 0.01em; color: var(--muted-foreground); }
#github .stars svg.star { width: 0.75rem; height: 0.75rem; fill: #e3b341; stroke: none; }
#github.starred:hover .stars { color: var(--foreground); }
/* Home is the Hologram logomark, the brand kit's 70 dots exactly, in the
 * full text colour: white on the dark chrome, near-black on the light, as
 * Hologram OS draws it. A touch larger than the line icons, so its dots
 * stay distinct. */
#home { color: var(--foreground); } #home:focus-visible { outline: var(--ring-width) solid var(--ring); outline-offset: var(--ring-offset); border-radius: var(--radius-control); }
#home svg.mark { width: 1.25rem; height: 1.25rem; shape-rendering: geometricPrecision; }
.ghost.icon:hover { color: var(--foreground); }
.ghost.icon:hover::before { background: color-mix(in oklab, var(--chrome), var(--foreground) 7%); }
.ghost.icon:active::before { background: color-mix(in oklab, var(--chrome), var(--foreground) 11%); transform: scale(0.94); }
.ghost.icon:focus-visible { outline: none; }
.ghost.icon:focus-visible::before { outline: var(--ring-width) solid var(--ring); outline-offset: var(--ring-offset); }
/* An icon inside the address, at its right end, as Chrome keeps its own
 * there: a 24 px circle tints on hover. */
.ghost.icon.inset {
  width: var(--hit);
  margin: calc((1.5rem - var(--hit)) / 2);
  margin-inline-end: calc((1.5rem - var(--hit)) / 2 + 0.125rem);
}
.ghost.icon.inset::before { inset: calc((var(--hit) - 1.5rem) / 2); border-radius: 50%; }
/* While the address is edited it steps aside for the text. */
.inner.editing #share, .inner.editing #github, .inner.editing .sep { display: none; }
/* A hairline between GitHub and share, as a browser divides its icons. */
.address .sep { flex: none; width: var(--border-width); height: 1rem; margin-inline: 0.125rem; background: var(--border-strong); }
#github[hidden] + .sep { display: none; }
/* Full screen: the corners point out to enter, in to leave. */
:host([fullscreen]) #fullscreen .expand, :host(:not([fullscreen])) #fullscreen .shrink { display: none; }
/* The account: a line drawing signed out; while the Prism id window is open
 * it breathes; signed in, the same figure filled, in the full text
 * colour, so who is signed in reads at a glance and nothing else changes. */
#account.signed-in { color: var(--foreground); }
#account.signed-in svg.person { fill: currentColor; }
#account.busy svg.person { animation: account-breathe 1.2s var(--ease) infinite; }
@keyframes account-breathe { 50% { opacity: 0.35; } }

/* The address: the app's holo:// name in a pill across the bar, read the
 * way Chrome's address bar reads: the shield first, where Chrome shows
 * the site's security, then the scheme dimmed and the name bright, as a
 * browser shows the domain, and the share icon at the right end. It is
 * also the omnibox: the input lies over the styled address, invisible until
 * focused, so clicking anywhere on the pill edits it, and the suggestions
 * open below. */
.address {
  position: relative;
  flex: 1 1 10rem;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: var(--space-2);
  min-height: var(--bar-control);
  margin: 0;
  padding: 0 var(--space-1);
  border: var(--border-width) solid var(--field-border);
  border-radius: 999px;
  background: var(--field);
  font-size: var(--text-14);
  white-space: nowrap;
  cursor: text;
  transition: background var(--duration) var(--ease), border-color var(--duration) var(--ease);
}
.address:hover { background: color-mix(in oklab, var(--field), var(--foreground) 3%); }
/* Editing: the script's editing class, so the bar stays right when the window
 * loses focus mid-edit; the focus rules give the same look before it runs. */
.address:has(.omnibox:focus), .inner.editing .address { background: var(--background); border-color: transparent; }

/* The spectrum: while the address is edited, a hairline in the full colour
 * spectrum takes the place of the pill's own, one device pixel on a plain
 * screen and one and a half CSS pixels on a sharp one, a little softened,
 * and drifts round every 24 seconds: the UOR Foundation's header spectrum,
 * which the brand kit does not carry. It never drifts under reduced motion. */
.address::before {
  content: "";
  position: absolute;
  inset: calc(-1 * var(--border-width));
  border-radius: inherit;
  background-image: var(--spectrum);
  background-size: 200% 100%;
  opacity: 0;
  pointer-events: none;
  transition: opacity 300ms cubic-bezier(0.4, 0, 0.2, 1);
}
/* The spectrum cut to the hairline by its padding. */
.address::before {
  padding: 1px;
  -webkit-mask: linear-gradient(#000 0 0) content-box, linear-gradient(#000 0 0);
  -webkit-mask-composite: xor;
  mask: linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0);
}
.address:has(.omnibox:focus)::before, .inner.editing .address::before { opacity: 0.85; animation: spectrum-drift 24s linear infinite; }
@media (min-resolution: 2dppx) { .address::before { padding: 1.5px; } }
.field { position: relative; flex: 1; min-width: 0; align-self: stretch; display: flex; align-items: center; }
.url { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.scheme { color: var(--muted-foreground); }
.host { color: var(--foreground); font-weight: 500; }
.address:has(.omnibox:focus) .url, .inner.editing .address .url { visibility: hidden; }

.address .omnibox {
  position: absolute;
  inset: calc(-1 * var(--border-width)) 0;
  width: 100%;
  min-width: 0;
  min-height: 0;
  height: auto;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
  color: transparent;
  caret-color: var(--foreground);
  font-family: var(--font-sans);
  font-size: var(--text-14);
  font-weight: 500;
  outline: none;
}
.address .omnibox:focus, .inner.editing .address .omnibox { color: var(--foreground); }
.address .omnibox::placeholder { color: var(--muted-foreground); font-weight: 400; }
/* The selected address in the quiet inverse, not the brand: it is selected on every focus. */
.address .omnibox::selection { background: var(--primary); color: var(--primary-foreground); }
@media (pointer: coarse) { .opt { min-height: var(--touch); } }

/* The shield, first in the address, where a browser shows a page's
 * security: grey dots while the browser checks, a green tick once every
 * check passed, a red exclamation mark when one failed. Its panel says
 * which. Every state is the same size, so nothing moves. */
.trust svg, .trust-badge svg { width: 1.0625rem; height: 1.0625rem; stroke-width: 1.6; }
.trust .body, .trust-badge .body { fill: currentColor; fill-opacity: 0.16; }
.trust .ok, .trust .bad, .trust-badge .ok, .trust-badge .bad { display: none; }
.trust.good .ok, .trust.bad .bad, .trust-badge.good .ok, .trust-badge.bad .bad { display: inline; }
.trust.good .wait, .trust.bad .wait, .trust-badge.good .wait, .trust-badge.bad .wait { display: none; }
#trust.good, #trust.good:hover, .trust-badge.good { color: var(--success); }
#trust.bad, #trust.bad:hover, .trust-badge.bad { color: var(--destructive); }
#trust.wait, .trust-badge.wait { color: var(--muted-foreground); }
@starting-style {
  .trust-panel:popover-open { opacity: 0; transform: translateY(-0.25rem) scale(0.98); }
}
.trust-badge {
  flex: none;
  display: grid;
  place-items: center;
  width: 2.25rem;
  height: 2.25rem;
  border-radius: 50%;
  background: color-mix(in oklab, currentColor 12%, transparent);
}
.trust-badge svg { width: 1.25rem; height: 1.25rem; }
.trust-sub { color: var(--muted-foreground); }

/* The checks: a mark in its state's colour, the check's name, what it found. */
.checks { margin: 0; padding: var(--space-2) 0; list-style: none; }

@media (pointer: coarse) {
  .trust-panel button.text { min-width: var(--touch); min-height: var(--touch); margin-block: calc((1lh - var(--touch)) / 2); display: inline-flex; align-items: center; justify-content: center; }
  .trust-details { min-height: var(--touch); }
}

/* Share: the icon turns to a tick for a moment once the link is copied. */
#share .done, #share.copied .share { display: none; }
#share.copied .done { display: inline; }
@starting-style {
  .share-panel:popover-open { opacity: 0; transform: translateY(-0.25rem) scale(0.98); }
}
.share-url { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--font-mono); font-size: var(--text-14); color: var(--muted-foreground); }
#share-copy { flex: none; display: inline-flex; align-items: center; gap: var(--space-2); padding: 0 var(--space-3); }
#share-copy svg { width: 1rem; height: 1rem; }
#share-copy .done, #share-copy.copied .link { display: none; }
#share-copy.copied .done { display: inline; }
.share-glyph {
  display: grid;
  place-items: center;
  width: var(--touch);
  height: var(--touch);
  border: var(--border-width) solid var(--border);
  border-radius: 50%;
  background: var(--secondary);
  color: var(--foreground);
  transition: background var(--duration) var(--ease), transform var(--duration) var(--ease);
}

/* Theme: the button shows the theme in use and opens the panel to change it.
 * The icons are drawn in one place; the colour scheme shows the sun or the
 * moon, so it is right from the first paint, and immersive shows the photo. */
#theme { display: inline-grid; place-items: center; }
#theme svg { grid-area: 1 / 1; }
#theme .sun { color: light-dark(currentColor, transparent); }
#theme .moon { color: light-dark(transparent, currentColor); }
#theme .photo, :host([immersive]) #theme .moon { color: transparent; }
:host([immersive]) #theme .photo { color: currentColor; }
@starting-style {
  .theme-panel:popover-open { opacity: 0; transform: translateY(-0.25rem) scale(0.98); }
}
@keyframes breathe { from { opacity: 0.45; } to { opacity: 0.9; } }
@keyframes spin { to { transform: rotate(1turn); } }
/* Immersive keeps the chrome as it is: the photo is the app's, drawn inside
 * the window only (the frame publishes the window's edges; see watchWindow). */

/* Read by screen readers, not shown. */
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }

/* Compact width: the icons pack closer, and GitHub and the address's dot
 * step out (the page's footer links the repository), so holo:// and the
 * name keep their room at 360 px. While the address is edited it takes the
 * whole bar, the way a phone's browser does, and the suggestions span it. */
@media (max-width: 599px) {
  :host { --window-radius: 0.625rem; }
  .inner { gap: var(--space-1); }
  .start, .end { flex: none; gap: var(--space-1); }
  .address { flex-basis: 8rem; }
  #github, .address .sep { display: none; }
  .opt-sub { display: none; }
  .inner.editing > :not(.address) { display: none; }
}

/* Too narrow for one line, as on a phone at large text (container rems
 * follow the page's text size, as media query rems do not): the buttons on
 * top, the address the whole width below. */
@container bar (width < 20rem) {
  .inner { display: grid; grid-template-columns: auto 1fr auto; grid-template-areas: "start . end" "address address address"; }
  .start { grid-area: start; }
  .end { grid-area: end; }
  .address { grid-area: address; }
}

/* Compact height, a phone in landscape: the bar scrolls away with the page,
 * and the app has the whole screen, no window around it. */
@media (max-height: 480px) {
  :host { position: static; }
  .canvas { display: none; }
}

@media print {
  .canvas { display: none; }
}

/* Touch: every control is 48 px, whatever rule sized it above. */
@media (pointer: coarse) {
  button:not(.icon), .ghost:not(.icon) { min-height: var(--touch); }
  /* The address takes a 48 px tap, past its pill's edges. */
  .address .omnibox { inset: calc((var(--bar-control) - var(--touch)) / 2 - var(--border-width)) 0; }
}

@media (forced-colors: active) {
  .bar, .chip, .address, .share-panel, .account-panel, .share-glyph, button { border-color: CanvasText; }
  .address::before { display: none; }
  .address:has(.omnibox:focus) { border-color: Highlight; }
  .canvas { box-shadow: inset 0 0 0 1px CanvasText, 0 0 0 100vmax Canvas; }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { transition: none !important; }
  .address::before, .photo-pick.blank, .find.busy .find-busy { animation: none !important; }
}
`,Ne=`/* GENERATED by brand/scripts/dtcg-to-css.mjs — do not edit by hand.
 * The Hologram brand layer: warm paper (:root) and warm dark (.dark),
 * accent #e93b01. Source of truth: brand/tokens/hologram-tokens.json */

:root {
  --background: #f3f3ee;
  --foreground: #302b28;
  --card: #ffffff;
  --card-foreground: #302b28;
  --popover: #ffffff;
  --popover-foreground: #302b28;
  --primary: #302b28;
  --primary-foreground: #f3f3ee;
  --secondary: #eae9e1;
  --secondary-foreground: #302b28;
  --muted: #eae9e1;
  --muted-foreground: #6b6660;
  --accent: #e0dfd6;
  --accent-foreground: #302b28;
  --brand: #e93b01;
  --brand-foreground: #ffffff;
  --destructive: #e7000b;
  --success: #1f7a4d;
  --success-foreground: #ffffff;
  --muted-foreground-subtle: #8a857e;
  --border: #deddd4;
  --input: #deddd4;
  --ring: #a8a399;
  --chart-1: #e93b01;
  --chart-2: #302b28;
  --chart-3: #6b6660;
  --chart-4: #a8a399;
  --chart-5: #deddd4;
  --sidebar: #eae9e1;
  --sidebar-foreground: #302b28;
  --sidebar-primary: #e93b01;
  --sidebar-primary-foreground: #ffffff;
  --sidebar-accent: #e0dfd6;
  --sidebar-accent-foreground: #302b28;
  --sidebar-border: #deddd4;
  --sidebar-ring: #a8a399;
  --warning: #bb370b;
  --warning-foreground: #ffffff;
  --destructive-foreground: #ffffff;
  --info: #6b6660;
  --link: #302b28;
  --link-hover: #302b28;
  --destructive-subtle: #fcdbdd;
  --destructive-border: #f5999d;
  --warning-subtle: #f5e3dd;
  --warning-border: #e4af9d;
  --success-subtle: #e0ece6;
  --success-border: #a5cab8;
  --info-subtle: #eae9e1;
  --info-border: #deddd4;
  --primary-hover: #474340;
  --accent-pressed: #d2d1c8;
  --border-solid: #deddd4;
  --border-strong: #deddd4;
  --scrim: #0a0a0a59;
  --shadow: #0a0a0a2e;
  --radius: 0.625rem;
  --font-sans: Geist, Inter, sans-serif;
  --font-display: Archivo, Geist, sans-serif;
  --font-mono: Geist Mono, JetBrains Mono, monospace;
  --tracking-display: -0.03em;
  --tracking-caps: 0.22em;
  --border-width: 1px;
  --ring-width: 2px;
  --ring-offset: 2px;
  --duration: 120ms;
  --ease: cubic-bezier(0.2, 0, 0, 1);
  --shadow-overlay: 0 16px 40px -12px #0a0a0a2e;
}

.dark {
  --background: #151312;
  --foreground: #f6f5f4;
  --card: #1e1c1b;
  --card-foreground: #f6f5f4;
  --popover: #1e1c1b;
  --popover-foreground: #f6f5f4;
  --primary: #e7e5e3;
  --primary-foreground: #1e1c1b;
  --secondary: #282624;
  --secondary-foreground: #f6f5f4;
  --muted: #282624;
  --muted-foreground: #a6a4a2;
  --accent: #282624;
  --accent-foreground: #f6f5f4;
  --brand: #e93b01;
  --brand-foreground: #ffffff;
  --destructive: #ff6467;
  --success: #5fd18b;
  --success-foreground: #171717;
  --muted-foreground-subtle: #767472;
  --border: #ffffff1a;
  --input: #ffffff26;
  --ring: #757371;
  --chart-1: #e93b01;
  --chart-2: #d6d4d2;
  --chart-3: #a3a09e;
  --chart-4: #757371;
  --chart-5: #545250;
  --sidebar: #1e1c1b;
  --sidebar-foreground: #f6f5f4;
  --sidebar-primary: #e93b01;
  --sidebar-primary-foreground: #ffffff;
  --sidebar-accent: #282624;
  --sidebar-accent-foreground: #f6f5f4;
  --sidebar-border: #ffffff1a;
  --sidebar-ring: #757371;
  --warning: #ec6032;
  --warning-foreground: #0a0a0a;
  --destructive-foreground: #0a0a0a;
  --info: #a6a4a2;
  --link: #f6f5f4;
  --link-hover: #e7e5e3;
  --destructive-subtle: #3e2626;
  --destructive-border: #783939;
  --warning-subtle: #3b261e;
  --warning-border: #703724;
  --success-subtle: #27352b;
  --success-border: #386448;
  --info-subtle: #282624;
  --info-border: #353332;
  --primary-hover: #ceccca;
  --accent-pressed: #383735;
  --border-solid: #2d2b2a;
  --border-strong: #383635;
  --scrim: #0a0a0a99;
  --shadow: #0a0a0a8c;
  --shadow-overlay: 0 16px 40px -12px #0a0a0a8c;
}
`,ze="https://uor-foundation.github.io/holo-search/",Ue="https://registry.uor.foundation/",z={E0AHdsENmDg:"#0c2659",qtRF_RxCAo0:"#262626","RF4p4rTM-2s":"#262626",Q1p7bh3SHj8:"#0c2626",t7EL2iG3jMc:"#59598c","9wH624ALFQA":"#0c2640",oMcTmNHclZI:"#0c2626",cZgVpseeazg:"#26260c","0wFwSZn6I-I":"#262626"},ge="E0AHdsENmDg",Z=["immersive","dark","light"],De=`
html.immersive { background: var(--prism-backdrop-color, #151312); }
html.immersive body { background: transparent; }
html.immersive body::before {
  content: "";
  position: fixed;
  top: var(--prism-window-top, 0px);
  right: var(--prism-window-right, 0px);
  bottom: var(--prism-window-bottom, 0px);
  left: var(--prism-window-left, 0px);
  border-radius: var(--prism-window-radius, 0px);
  z-index: -1;
  pointer-events: none;
  background: linear-gradient(rgb(12 10 9 / 0.5), rgb(12 10 9 / 0.62)), var(--prism-backdrop, none) center / cover no-repeat, var(--prism-backdrop-color, #151312);
}`;let J=null;const We="https://prism-unsplash.trinity-03d.workers.dev/";new URL(We).origin;const ye=r=>{const e=r&&typeof r=="object"?r:{};return/^[\w-]{6,20}$/.test(e.id??"")&&typeof e.image=="string"&&e.image.startsWith("https://images.unsplash.com/")&&/^#[0-9a-f]{6}$/i.test(e.color??"")&&/^[\w.-]{1,64}$/.test(e.user??"")&&typeof e.name=="string"?{id:e.id,image:e.image,color:e.color,alt:String(e.alt??"").slice(0,200),name:e.name.slice(0,80),user:e.user,page:String(e.page??"")}:null},W=()=>{try{const r=JSON.parse(localStorage.getItem("prism-backdrop-recent")??"[]");return{mode:localStorage.getItem("prism-theme"),photo:localStorage.getItem("prism-backdrop"),recent:(Array.isArray(r)?r:[]).map(ye).filter(Boolean).slice(0,3)}}catch{return{mode:null,photo:null,recent:[]}}},Fe="https://uor-foundation.github.io/template/frame/";let _e=null;const Ve=()=>_e??(_e=new Promise(r=>{const e=["pointermove","pointerdown","touchstart","keydown","wheel","scroll"],n=()=>{for(const t of e)removeEventListener(t,n,!0);r()};for(const t of e)addEventListener(t,n,{capture:!0,passive:!0})})),X="/*PANELS*/";let ne=null,I=null;const B=()=>ne??(ne=(async()=>{if(!/^[0-9a-f]{64}$/.test(X))return He(()=>import("./panels-Cw7AMNiX.js"),__vite__mapDeps([0,1]),import.meta.url);const r=await(await fetch(new URL(`${X}/prism-panels.mjs`,Fe))).arrayBuffer();if(Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",r)),t=>t.toString(16).padStart(2,"0")).join("")!==X)throw new Error("the panels module is not the one this frame names");const n=URL.createObjectURL(new Blob([r],{type:"text/javascript"}));try{return await import(n)}finally{URL.revokeObjectURL(n)}})().catch(r=>{throw ne=null,r})),qe=r=>String(r??"").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;"),Ge=r=>r.toLowerCase().normalize("NFKD").replace(new RegExp("\\p{M}","gu"),"").replace(/[^a-z0-9]+/g,"-").replace(/^-|-$/g,"")||"app",Q=r=>{const e=new CSSStyleSheet;return e.replaceSync(r),e};let fe=null;const ee={storedTheme:W,photoOf:ye},Ye=r=>`
  <div class="canvas" aria-hidden="true"></div>
  <div class="bar"><div class="inner">
    <div class="start">
      <a id="home" class="ghost icon" href="${r.home}" aria-label="Hologram: home" title="Hologram"><svg class="mark fill" viewBox="-104 -104 208 208" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="0.20" cy="-97.39" r="2.61"/><circle cx="-22.86" cy="-86.55" r="2.71"/><circle cx="22.54" cy="-86.32" r="2.81"/><circle cx="-0.03" cy="-76.01" r="2.71"/><circle cx="45.26" cy="-75.92" r="7.80"/><circle cx="-45.82" cy="-75.86" r="2.61"/><circle cx="68.34" cy="-65.13" r="7.70"/><circle cx="-68.83" cy="-65.00" r="2.61"/><circle cx="-22.91" cy="-64.90" r="2.61"/><circle cx="22.71" cy="-64.88" r="2.51"/><circle cx="91.24" cy="-54.34" r="2.61"/><circle cx="-45.94" cy="-54.25" r="7.83"/><circle cx="-91.17" cy="-54.19" r="2.71"/><circle cx="-0.03" cy="-54.19" r="2.71"/><circle cx="45.35" cy="-54.19" r="7.80"/><circle cx="-22.86" cy="-43.64" r="2.71"/><circle cx="22.71" cy="-43.49" r="2.51"/><circle cx="68.29" cy="-43.47" r="7.73"/><circle cx="-68.60" cy="-43.37" r="7.73"/><circle cx="-45.85" cy="-32.63" r="7.77"/><circle cx="45.36" cy="-32.60" r="7.80"/><circle cx="-91.26" cy="-32.55" r="2.71"/><circle cx="0.10" cy="-32.51" r="2.61"/><circle cx="91.24" cy="-32.51" r="2.61"/><circle cx="68.22" cy="-21.95" r="7.83"/><circle cx="22.67" cy="-21.84" r="7.87"/><circle cx="-22.86" cy="-21.82" r="2.71"/><circle cx="-68.57" cy="-21.80" r="7.80"/><circle cx="45.45" cy="-11.06" r="7.73"/><circle cx="-0.19" cy="-11.04" r="7.87"/><circle cx="91.35" cy="-11.01" r="2.81"/><circle cx="-91.54" cy="-10.97" r="2.51"/><circle cx="-45.87" cy="-10.87" r="7.73"/><circle cx="22.71" cy="-0.27" r="8.06"/><circle cx="-22.89" cy="-0.21" r="7.90"/><circle cx="68.28" cy="-0.15" r="7.87"/><circle cx="-68.62" cy="-0.11" r="8.00"/><circle cx="-0.06" cy="10.98" r="7.87"/><circle cx="45.54" cy="11.00" r="7.83"/><circle cx="-45.85" cy="11.02" r="7.77"/><circle cx="-91.26" cy="11.10" r="2.71"/><circle cx="91.24" cy="11.13" r="2.61"/><circle cx="22.71" cy="21.64" r="2.71"/><circle cx="-68.74" cy="21.66" r="7.87"/><circle cx="-22.86" cy="21.67" r="7.87"/><circle cx="68.28" cy="21.67" r="7.87"/><circle cx="-91.54" cy="32.46" r="2.61"/><circle cx="0.15" cy="32.46" r="2.71"/><circle cx="-45.72" cy="32.50" r="7.73"/><circle cx="45.54" cy="32.59" r="7.83"/><circle cx="91.35" cy="32.63" r="2.81"/><circle cx="-23.01" cy="43.23" r="2.61"/><circle cx="68.25" cy="43.31" r="7.83"/><circle cx="-68.71" cy="43.34" r="7.83"/><circle cx="22.71" cy="43.37" r="2.90"/><circle cx="91.39" cy="53.92" r="2.71"/><circle cx="45.48" cy="53.95" r="7.87"/><circle cx="-45.86" cy="53.97" r="7.80"/><circle cx="-91.34" cy="53.99" r="2.61"/><circle cx="0.20" cy="54.09" r="2.61"/><circle cx="-68.57" cy="64.90" r="7.80"/><circle cx="-22.86" cy="64.92" r="2.71"/><circle cx="68.28" cy="64.92" r="2.71"/><circle cx="22.54" cy="65.15" r="2.81"/><circle cx="-45.88" cy="75.56" r="7.80"/><circle cx="0.10" cy="75.62" r="2.61"/><circle cx="45.32" cy="75.62" r="2.61"/><circle cx="22.53" cy="86.47" r="2.71"/><circle cx="-22.86" cy="86.75" r="2.71"/><circle cx="-0.03" cy="97.29" r="2.71"/></svg></a>
    </div>
    <form id="address" class="address" role="search" action="${r.home}" method="get" autocomplete="off">
      <button id="trust" class="ghost icon inset trust wait" type="button" popovertarget="trust-panel" aria-label="Verifying this app" title="Verifying this app"><svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path class="body" d="M12 3 4 6v6c0 4.6 3.4 8.4 8 9 4.6-.6 8-4.4 8-9V6z" /><path class="wait" d="M8.5 12h.01M12 12h.01M15.5 12h.01" /><path class="ok" d="m8.5 12 2.5 2.5 4.5-5" /><path class="bad" d="M12 8v4.5M12 16h.01" /></svg></button>
      <span class="field">
        <span class="url" aria-hidden="true"><span class="scheme">holo://</span><span class="host">${r.slug}</span></span>
        <input id="omnibox" class="omnibox" name="r" type="text" value="holo://${r.slug}" role="combobox" aria-label="Search Prism apps, or paste a holo address or hash" aria-autocomplete="list" aria-expanded="false" aria-controls="omnibox-list" autocomplete="off" autocapitalize="none" autocorrect="off" spellcheck="false" enterkeyhint="go" />
      </span>
      <a id="github" class="ghost icon inset${r.starred}" href="${r.repo}" aria-label="${r.githubLabel}" title="${r.githubLabel}"><svg class="gh" viewBox="0 0 16 16" width="20" height="20" aria-hidden="true" focusable="false"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z" /></svg><span class="stars"><svg class="star" viewBox="0 0 16 16" width="12" height="12" aria-hidden="true" focusable="false"><path d="M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.751.751 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Z" /></svg><span id="stars">${r.starsText}</span></span></a>
      <span class="sep" aria-hidden="true"></span>
      <button id="share" class="ghost icon inset" type="button" popovertarget="share-panel" aria-label="Share this app" title="Share"><svg class="share" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="17.5" cy="5.5" r="2.5" /><circle cx="6.5" cy="12" r="2.5" /><circle cx="17.5" cy="18.5" r="2.5" /><path d="m8.7 13.3 6.6 3.9M15.3 6.8l-6.6 3.9" /></svg><svg class="done" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="m5 12.5 4.5 4.5L19 7.5" /></svg></button>
      <ul id="omnibox-list" class="omnibox-list" role="listbox" aria-label="Prism apps" hidden></ul>
    </form>
    <div class="end">
    <slot name="status"></slot>
    <span id="bar-status" class="sr" aria-live="polite"></span>
    <button id="theme" class="ghost icon" type="button" popovertarget="theme-panel" aria-label="Theme" title="Theme"><svg class="moon" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" /></svg><svg class="sun" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="12" cy="12" r="4" /><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" /></svg><svg class="photo" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><rect x="3" y="4.5" width="18" height="15" rx="2.5" /><circle cx="9" cy="10" r="1.75" /><path d="m3.5 17 5-4.5 3.5 3 3-2.5 5.5 4.5" /></svg></button>
    <button id="fullscreen" class="ghost icon" type="button" aria-label="Enter full screen" title="Full screen"><svg class="expand" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M4 9V5.5A1.5 1.5 0 0 1 5.5 4H9M15 4h3.5A1.5 1.5 0 0 1 20 5.5V9M20 15v3.5a1.5 1.5 0 0 1-1.5 1.5H15M9 20H5.5A1.5 1.5 0 0 1 4 18.5V15" /></svg><svg class="shrink" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M9 4v3.5A1.5 1.5 0 0 1 7.5 9H4M20 9h-3.5A1.5 1.5 0 0 1 15 7.5V4M15 20v-3.5a1.5 1.5 0 0 1 1.5-1.5H20M4 15h3.5A1.5 1.5 0 0 1 9 16.5V20" /></svg></button>
    <button id="account" class="ghost icon" type="button" popovertarget="account-panel" aria-label="Prism ID" title="Prism ID"><svg class="person" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="12" cy="8" r="3.5" /><path d="M5 20c0-3.6 3.1-6 7-6s7 2.4 7 6" /></svg></button>
    </div>
  </div></div>
  <div id="trust-panel" class="trust-panel" popover aria-labelledby="trust-title">
    <div class="trust-head">
      <span id="trust-badge" class="trust-badge wait"><svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path class="body" d="M12 3 4 6v6c0 4.6 3.4 8.4 8 9 4.6-.6 8-4.4 8-9V6z" /><path class="wait" d="M8.5 12h.01M12 12h.01M15.5 12h.01" /><path class="ok" d="m8.5 12 2.5 2.5 4.5-5" /><path class="bad" d="M12 8v4.5M12 16h.01" /></svg></span>
      <div class="trust-words">
        <p id="trust-title" class="trust-title">Verifying this app</p>
        <p id="trust-sub" class="trust-sub">Checking it in your browser</p>
      </div>
    </div>
    <ol class="checks">
      <li id="check-authentic" class="check wait">
        <span class="mark"><svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"><circle class="ring" cx="12" cy="12" r="9" /><path class="wait" d="M8 12h.01M12 12h.01M16 12h.01" /><path class="ok" d="m8 12.5 2.8 2.8L16.5 9.5" /><path class="bad" d="M12 7.5v5M12 16.2h.01" /></svg></span>
        <div class="check-words">
          <p class="check-title">Authentic</p>
          <p id="authentic-detail" class="check-detail">Checking every byte against its fingerprint</p>
          <p id="authentic-print" class="check-meta" hidden><code id="trust-print"></code><button id="trust-copy" class="text" type="button">Copy</button></p>
        </div>
      </li>
      <li id="check-proved" class="check wait" hidden>
        <span class="mark"><svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"><circle class="ring" cx="12" cy="12" r="9" /><path class="wait" d="M8 12h.01M12 12h.01M16 12h.01" /><path class="ok" d="m8 12.5 2.8 2.8L16.5 9.5" /><path class="bad" d="M12 7.5v5M12 16.2h.01" /></svg></span>
        <div class="check-words">
          <p class="check-title">Formally proved</p>
          <p id="proved-detail" class="check-detail"></p>
          <p class="check-meta"><span>Proved in Lean when this app was built</span><a id="trust-proof" class="text" target="_blank" rel="noopener noreferrer" hidden>Attestation</a></p>
        </div>
      </li>
      <li id="check-replayed" class="check wait" hidden>
        <span class="mark"><svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"><circle class="ring" cx="12" cy="12" r="9" /><path class="wait" d="M8 12h.01M12 12h.01M16 12h.01" /><path class="ok" d="m8 12.5 2.8 2.8L16.5 9.5" /><path class="bad" d="M12 7.5v5M12 16.2h.01" /></svg></span>
        <div class="check-words">
          <p class="check-title">Behaves as proved</p>
          <p id="replayed-detail" class="check-detail">Replaying its examples</p>
        </div>
      </li>
    </ol>
    <a id="trust-details" class="trust-details" href="${r.identity}">Full details<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"><path d="M5 12h14M13 6l6 6-6 6" /></svg></a>
  </div>
  <div id="share-panel" class="share-panel" popover aria-labelledby="share-title">
    <p id="share-title" class="share-title">Share ${r.name}</p>
    <div id="share-image" class="share-image"></div>
    <div class="share-link">
      <code class="share-url">${r.host}</code>
      <button id="share-copy" class="primary" type="button" autofocus><svg class="link" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M10 13.5a4.5 4.5 0 0 0 6.4.4l2.8-2.8a4.5 4.5 0 0 0-6.4-6.4l-1.3 1.3" /><path d="M14 10.5a4.5 4.5 0 0 0-6.4-.4l-2.8 2.8a4.5 4.5 0 0 0 6.4 6.4l1.3-1.3" /></svg><svg class="done" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="m5 12.5 4.5 4.5L19 7.5" /></svg><span id="share-copy-label">Copy link</span></button>
    </div>
    <ul class="share-targets">
      <li><a class="share-target" href="${r.x}" target="_blank" rel="noopener noreferrer"><span class="share-glyph"><svg class="fill" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M17.8 3h3.1l-6.8 7.7L22 21h-6.2l-4.9-6.3L5.3 21H2.2l7.2-8.3L1.8 3h6.4l4.4 5.8zm-1.1 16.2h1.7L7.4 4.7H5.6z" /></svg></span>X</a></li>
      <li><a class="share-target" href="${r.linkedin}" target="_blank" rel="noopener noreferrer"><span class="share-glyph"><svg class="fill" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M20.45 20.45h-3.56v-5.57c0-1.33-.02-3.04-1.85-3.04-1.85 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46zM5.34 7.43a2.06 2.06 0 1 1 0-4.13 2.06 2.06 0 0 1 0 4.13M7.12 20.45H3.56V9h3.56zM22.22 0H1.77C.79 0 0 .77 0 1.73v20.54C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.73V1.73C24 .77 23.2 0 22.22 0" /></svg></span>LinkedIn</a></li>
      <li><a class="share-target" href="${r.facebook}" target="_blank" rel="noopener noreferrer"><span class="share-glyph"><svg class="fill" viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><path d="M24 12.07C24 5.41 18.63 0 12 0S0 5.4 0 12.07C0 18.1 4.39 23.1 10.13 24v-8.44H7.08v-3.49h3.04V9.41c0-3.02 1.8-4.7 4.54-4.7 1.31 0 2.68.24 2.68.24v2.97h-1.5c-1.5 0-1.96.93-1.96 1.89v2.26h3.32l-.53 3.5h-2.8V24C19.62 23.1 24 18.1 24 12.07" /></svg></span>Facebook</a></li>
      <li><a class="share-target" href="${r.email}"><span class="share-glyph"><svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m3.5 6.5 8.5 6.5 8.5-6.5" /></svg></span>Email</a></li>
      <li id="share-more-item" hidden><button id="share-more" class="share-target" type="button"><span class="share-glyph"><svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false"><circle cx="5" cy="12" r="1" /><circle cx="12" cy="12" r="1" /><circle cx="19" cy="12" r="1" /></svg></span>More</button></li>
    </ul>
  </div>
  <div id="account-panel" class="account-panel" popover aria-labelledby="account-title"></div>
  <div id="theme-panel" class="theme-panel" popover aria-labelledby="theme-title"></div>
`,S={box:null,prefetched:new Set};function be(r){var s;if(!r)return;let e;try{e=new URL(r,location.href)}catch{return}e.hash="";const n=new URL(location.href);if(n.hash="",!/^https?:$/.test(e.protocol)||e.href===n.href)return;if(document.querySelector('script[type="speculationrules"][data-prism-ahead]')){(s=S.box)!=null&&s.isConnected||(S.box=document.createElement("div"),S.box.setAttribute("aria-hidden","true"),Object.assign(S.box.style,{position:"absolute",width:"1px",height:"1px",overflow:"hidden",clipPath:"inset(50%)",pointerEvents:"none"}),document.body.append(S.box));const c=[...S.box.children].find(d=>d.href===e.href);if(c){S.box.prepend(c);return}const i=Object.assign(document.createElement("a"),{href:e.href,tabIndex:-1});for(i.dataset.prismAhead="",S.box.prepend(i);S.box.children.length>3;)S.box.lastElementChild.remove();return}if(e.origin!==location.origin||S.prefetched.has(e.href))return;S.prefetched.add(e.href);const t=Object.assign(document.createElement("link"),{rel:"prefetch",href:e.href});document.head.append(t)}const we=r=>r<1e3?String(r):r<1e6?`${(r/1e3).toFixed(r<1e4?1:0).replace(/\.0$/,"")}k`:`${(r/1e6).toFixed(1).replace(/\.0$/,"")}m`,xe=r=>{const e=Number.isInteger(r)&&r>0?r:0;return{stars:e,starsText:e?we(e):"",starred:e?" starred":"",githubLabel:e?`Source on GitHub, ${e} star${e===1?"":"s"}`:"Source on GitHub"}},P=r=>(String(r??"").match(/^https:\/\/github\.com\/([\w.-]+\/[\w.-]+?)(?:\.git)?\/?$/)??[])[1]??"",U=Object.freeze({apps:[],stars:{}});let D=null;function ve(){var c,i;if(D)return D;const r=new URL("index/current.json",Ue),e=[...document.querySelectorAll('meta[http-equiv="Content-Security-Policy" i]')].map(d=>d.content).join(";"),n=((c=/(?:^|;)\s*connect-src([^;]*)/.exec(e))==null?void 0:c[1])??((i=/(?:^|;)\s*default-src([^;]*)/.exec(e))==null?void 0:i[1]);if(!(n===void 0||r.origin===location.origin&&n.includes("'self'")||n.includes(r.origin)))return D=Promise.resolve(U);const s=d=>Array.from(new Uint8Array(d),h=>h.toString(16).padStart(2,"0")).join("");return D=(async()=>{const d=await(await fetch(r,{cache:"no-cache"})).json();if(!/^[0-9a-f]{64}$/.test((d==null?void 0:d.sha256)??""))return U;const h=await(await fetch(new URL(`${d.sha256}.json`,r))).arrayBuffer();if(s(await crypto.subtle.digest("SHA-256",h))!==d.sha256)return U;const p=(JSON.parse(new TextDecoder().decode(h)).apps??[]).filter(l=>typeof(l==null?void 0:l.name)=="string"&&/^https:\/\//.test(l.live??""));return{apps:p,stars:Object.fromEntries(p.map(l=>[P(l.repository),l.stars]))}})().catch(()=>U)}const Ke='<svg class="gh" viewBox="0 0 16 16" width="12" height="12" aria-hidden="true" focusable="false"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z" /></svg>',Ze='<svg class="star" viewBox="0 0 16 16" width="12" height="12" aria-hidden="true" focusable="false"><path d="M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.751.751 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Z" /></svg>',Je="https://ntfy.sh",Xe=7,ke=r=>btoa(String.fromCharCode(...new Uint8Array(r))).replace(/\+/g,"-").replace(/\//g,"_").replace(/=+$/,"");function $e(r,e){return new Promise((n,t)=>{const s=indexedDB.open("prism-identity",1);s.onupgradeneeded=()=>s.result.createObjectStore("session"),s.onerror=()=>t(s.error),s.onsuccess=()=>{const c=s.result,i=c.transaction("session",r),d=e(i.objectStore("session"));i.oncomplete=()=>(c.close(),n(d==null?void 0:d.result)),i.onerror=()=>(c.close(),t(i.error))}})}const T={session:null,loaded:null};function Se(){return T.loaded??(T.loaded=$e("readonly",r=>r.get("current")).then(r=>{var e;return T.session=(e=r==null?void 0:r.delegation)!=null&&e.envelope&&r.expires>Date.now()?r:null}).catch(()=>null))}const Qe={SESSION_DAYS:Xe,b64u:ke,store:$e,accountChannel:T,loadSession:Se,PRISM_RELAY:Je};function et(r,e,n){const t=r("name")??e,s=r("address")??Ge(t),c=r("home")??ze,i=r("live")??n,d=r("purpose")??"",h=d?`${t}: ${d.split(new RegExp("(?<=\\.)\\s"))[0]}`:t,p=new URL(i,n),l=m=>new URLSearchParams(m).toString();return{name:t,slug:s,home:c,live:p.href,text:h,repo:r("repo")??"",...xe(Number(r("stars"))),card:r("card")??new URL("og.png",p).href,identity:r("identity")??"#identity-title",host:(p.host+p.pathname).replace(/\/$/,""),x:`https://x.com/intent/post?${l({text:h,url:p.href})}`,linkedin:`https://www.linkedin.com/sharing/share-offsite/?${l({url:p.href})}`,facebook:`https://www.facebook.com/sharer/sharer.php?${l({u:p.href})}`,email:`mailto:?subject=${encodeURIComponent(t)}&body=${encodeURIComponent(`${h}

${p.href}`)}`}}function te(r,e,n,t,s,c,i){const d=r.shadowRoot.querySelector(".bar").getBoundingClientRect(),h=e.getBoundingClientRect(),p=document.documentElement.clientWidth,l=Math.min(s*parseFloat(getComputedStyle(document.documentElement).fontSize),p-32),m=i==="left"?h.left+h.width/2-24:p-h.right;n.style.setProperty(`--${t}-top`,`${Math.round(d.bottom+c)}px`),n.style.setProperty(`--${t}-${i}`,`${Math.round(Math.max(16,Math.min(m,p-l-16)))}px`)}const tt=globalThis.HTMLElement??class{};class Ee extends tt{constructor(){super(),this.attachShadow({mode:"open"}),fe??(fe=Q(je)),this.shadowRoot.adoptedStyleSheets=[fe],this.$=e=>this.shadowRoot.getElementById(e)}connectedCallback(){getComputedStyle(document.documentElement).getPropertyValue("--background").trim()||(document.adoptedStyleSheets=[...document.adoptedStyleSheets,Q(Ne)]),J??(J=Q(De)),document.adoptedStyleSheets.includes(J)||(document.adoptedStyleSheets=[...document.adoptedStyleSheets,J]);const e=W().mode;e!=="light"&&document.documentElement.classList.add("dark"),e!=="immersive"&&document.documentElement.classList.remove("immersive"),this.render(),this.watchTheme(),this.watchHeight()}disconnectedCallback(){var e,n,t,s,c;(e=this.heightWatch)==null||e.disconnect(),(n=this.windowWatch)==null||n.disconnect(),(t=this.fullscreenWatch)==null||t.abort(),(s=this.themeWatch)==null||s.disconnect(),(c=this.accountWatch)==null||c.abort()}attributeChangedCallback(e,n,t){!this.shadowRoot.firstChild||n===t||(["verdict","verdict-label","fingerprint","proof","proof-url","examples"].includes(e)?this.paintTrust():e==="stars"?this.paintStars():this.render())}model(){return et(e=>this.getAttribute(e),document.title,location.href)}render(){const e=this.model(),n=Object.fromEntries(Object.entries(e).map(([s,c])=>[s,qe(c)]));this.data=e,this.shadowRoot.innerHTML=Ye(n),e.repo||(this.$("github").hidden=!0),this.liveStars(),this.paintTrust(),this.paintTheme(),this.styled(this.$("trust-panel")),this.styled(this.$("share-panel")),this.$("omnibox").addEventListener("focus",()=>B().then(s=>this.adoptPanels(s),()=>{}),{once:!0}),this.trust(),this.share(),this.omnibox(),this.themePanel(),this.fullScreen(),this.accountPanel(),this.watchWindow();const t=this.$("home");for(const s of["pointerenter","focus","touchstart"])t.addEventListener(s,()=>be(this.data.home),{passive:!0})}checks(){const e=this.getAttribute("verdict")??"wait",n=this.getAttribute("verdict-label")??"",t=this.getAttribute("proof")??"",s=this.getAttribute("examples"),c=["good","bad"].includes(e)?e:"wait",i=n&&!/^not verified$/i.test(n)?n:"Its bytes do not match its fingerprint",d={authentic:{state:c,detail:{wait:"Checking every byte against its fingerprint",good:"Every byte matches its fingerprint",bad:i}[c]}};if(t&&(d.proved={state:c,detail:t}),s!==null){const[l,m]=s.split("/").map(Number),w=Number.isInteger(l)&&Number.isInteger(m)&&m>0;let y="wait",b="Replaying its examples in your browser";c==="bad"?[y,b]=["bad","Not run: the app is not authentic"]:s==="error"?[y,b]=["bad","Its examples could not be replayed"]:w&&c==="good"&&l===m?[y,b]=["good",`${m} of ${m} examples give their proved answers in your browser`]:w&&c==="good"&&([y,b]=["bad",`${m-l} of ${m} examples gave a wrong answer`]),d.replayed={state:y,detail:b}}const h=Object.values(d).map(l=>l.state);return{state:h.includes("bad")?"bad":h.includes("wait")?"wait":"good",checks:d}}paintTrust(){const{state:e,checks:n}=this.checks(),t=this.getAttribute("fingerprint")??"",s={wait:"Verifying this app",good:"Verified app",bad:"Not verified"}[e],c={wait:"Checking it in your browser",good:n.proved?"Proved in Lean. Checked in your browser.":"Checked in your browser.",bad:"A check failed. Do not trust its answers."}[e],i=this.$("trust");i.classList.remove("wait","good","bad"),i.classList.add(e);const d=`${s}. ${c}`;i.setAttribute("aria-label",d),i.title=d,this.$("trust-badge").className=`trust-badge ${e}`,this.$("trust-title").textContent=s,this.$("trust-sub").textContent=c;for(const l of["authentic","proved","replayed"]){const m=this.$(`check-${l}`),w=n[l];m.hidden=!w,w&&(m.className=`check ${w.state}`,this.$(`${l}-detail`).textContent=w.detail)}this.$("authentic-print").hidden=!t,this.$("trust-print").textContent=t?`blake3:${t.slice(0,8)}…${t.slice(-4)}`:"",this.$("trust-print").title=t;const h=this.getAttribute("proof-url")??"",p=this.$("trust-proof");p.hidden=!/^https:\/\//.test(h),p.hidden||(p.href=h)}trust(){const e=this,n=e.$("trust"),t=e.$("trust-panel");if(typeof t.showPopover!="function"){n.removeAttribute("popovertarget"),n.addEventListener("click",()=>location.hash=e.data.identity);return}t.addEventListener("beforetoggle",s=>{s.newState==="open"&&te(e,n,t,"trust",22,6,"left")}),e.$("trust-copy").addEventListener("click",async()=>{const s=e.$("trust-copy");try{await navigator.clipboard.writeText(e.getAttribute("fingerprint")??""),s.textContent="Copied"}catch{s.textContent="Select it"}setTimeout(()=>s.textContent="Copy",1600)}),e.$("trust-details").addEventListener("click",()=>t.hidePopover())}liveStars(){const e=this.$("github");if(!P(this.data.repo)||!e)return;const n=()=>ve().then(t=>this.applyStars(t));for(const t of["pointerenter","focus","touchstart"])e.addEventListener(t,n,{once:!0,passive:!0})}applyStars({stars:e}){const n=e[P(this.data.repo)];Number.isInteger(n)&&String(n)!==(this.getAttribute("stars")??"")&&this.setAttribute("stars",String(n))}paintStars(){const e=this.$("github");if(!e)return;const{starsText:n,starred:t,githubLabel:s}=xe(Number(this.getAttribute("stars")));e.classList.toggle("starred",!!t),this.$("stars").textContent=n,e.setAttribute("aria-label",s),e.title=s}watchTheme(){this.themeWatch=new MutationObserver(()=>this.paintTheme()),this.themeWatch.observe(document.documentElement,{attributes:!0,attributeFilter:["class"]})}mode(){const e=document.documentElement.classList;return e.contains("immersive")?"immersive":e.contains("dark")?"dark":"light"}photoRef(){var c;const{photo:e,recent:n}=W(),t=e??((c=this.chosen)==null?void 0:c.id);if(t&&z[t])return{id:t,color:z[t]};const s=[...n,this.chosen].find(i=>i&&i.id===t);return s?{id:s.id,color:s.color}:{id:ge,color:z[ge]}}panels(){return Ve().then(B)}adoptPanels(e){I=e.sheet,this.shadowRoot.adoptedStyleSheets.includes(I)||(this.shadowRoot.adoptedStyleSheets=[...this.shadowRoot.adoptedStyleSheets,I])}styled(e){e.addEventListener("beforetoggle",n=>{n.newState!=="open"||I&&this.shadowRoot.adoptedStyleSheets.includes(I)||(n.preventDefault(),B().then(t=>{this.adoptPanels(t),e.showPopover()},()=>{}))})}paintTheme(){const e=this.mode(),n=document.documentElement;this.toggleAttribute("dark",e!=="light"),this.toggleAttribute("immersive",e==="immersive"),e==="immersive"?n.style.setProperty("--prism-backdrop-color",this.photoRef().color):(this.backdrop=null,n.style.removeProperty("--prism-backdrop"),n.style.removeProperty("--prism-backdrop-color")),(e==="immersive"||this.themed)&&(ne??this.panels()).then(c=>c.paint(this,ee),()=>{});const t=this.$("theme");if(!t)return;const s=`Theme: ${e[0].toUpperCase()}${e.slice(1)}`;t.setAttribute("aria-label",s),t.title=s;for(const c of this.shadowRoot.querySelectorAll(".mode"))c.setAttribute("aria-pressed",String(c.dataset.mode===e))}setTheme(e,n){const t=document.documentElement;n&&(this.chosen=n);try{if(localStorage.setItem("prism-theme",e),n&&(localStorage.setItem("prism-backdrop",n.id),!z[n.id])){const s=[n,...W().recent.filter(c=>c.id!==n.id)].slice(0,3);localStorage.setItem("prism-backdrop-recent",JSON.stringify(s))}}catch{}t.classList.toggle("dark",e!=="light"),t.classList.toggle("immersive",e==="immersive"),this.paintTheme()}themePanel(){const e=this,n=e.$("theme"),t=e.$("theme-panel");if(typeof t.showPopover!="function"){n.removeAttribute("popovertarget"),n.addEventListener("click",()=>e.setTheme(Z[(Z.indexOf(e.mode())+1)%Z.length]));return}let s=null;const c=i=>{s||!t.isConnected||(e.adoptPanels(i),t.innerHTML=i.THEME_PANEL,e.themed=!0,s=i.panel(e,ee),i.paint(e,ee))};this.panels().then(c,()=>{});for(const i of["pointerenter","focus"])n.addEventListener(i,()=>this.panels().catch(()=>{}),{passive:!0});t.addEventListener("beforetoggle",i=>{if(i.newState==="open"){if(!s){i.preventDefault(),B().then(d=>{c(d),t.showPopover()},()=>{});return}te(e,n,t,"theme",20,6,"right"),s.open()}})}fullScreen(){var d;const e=this.$("fullscreen"),n=document.documentElement,t=n.requestFullscreen??n.webkitRequestFullscreen,s=document.exitFullscreen??document.webkitExitFullscreen,c=()=>document.fullscreenElement??document.webkitFullscreenElement??null;if(!(document.fullscreenEnabled??document.webkitFullscreenEnabled)||!t||!s){e.hidden=!0;return}const i=()=>{const h=!!c();this.toggleAttribute("fullscreen",h);const p=h?"Exit full screen":"Enter full screen";e.setAttribute("aria-label",p),e.title=h?"Exit full screen":"Full screen"};e.addEventListener("click",()=>{var p;const h=c()?s.call(document):t.call(n);(p=h==null?void 0:h.catch)==null||p.call(h,()=>{})}),(d=this.fullscreenWatch)==null||d.abort(),this.fullscreenWatch=new AbortController;for(const h of["fullscreenchange","webkitfullscreenchange"])document.addEventListener(h,i,{signal:this.fullscreenWatch.signal});i()}get account(){const e=T.session;return e?{id:e.account,key:e.key,expires:e.expires}:null}async sign(e){const n=T.session;if(!n||n.expires<=Date.now())throw Object.assign(new Error("The Prism id is not ready yet"),{name:"IdentityError",code:"signed-out"});const t=await crypto.subtle.sign({name:"ECDSA",hash:"SHA-256"},n.privateKey,e);return{signature:ke(t),delegation:n.delegation}}viaAccount(e){return this.accountsReady?this.accountsReady().then(e):Promise.reject(Object.assign(new Error("A Prism ID cannot work here"),{name:"IdentityError",code:"unsupported"}))}workspaceKey(e){return this.viaAccount(n=>n.workspace(e))}appChannel(e){return this.viaAccount(n=>n.channel(e))}accountPanel(){var h,p;const e=this.$("account"),n=this.$("account-panel");(h=this.accountWatch)==null||h.abort(),this.accountReady=this.accountsReady=null;let t=!1;if(typeof n.showPopover!="function"||!window.isSecureContext||!((p=globalThis.crypto)!=null&&p.subtle)||!globalThis.indexedDB){e.hidden=!0;return}const s=()=>{const l=T.session,m="Prism ID";e.classList.toggle("signed-in",!!l),e.setAttribute("aria-label",m),e.title=m},c=()=>this.$("account-panel")===n,i=()=>{if(!this.accountReady){const l=B().then(m=>{if(!c())throw new Error("the bar was redrawn");this.adoptPanels(m);const w=m.accounts(this,{...Qe,paint:s});return t=!0,w});l.catch(()=>{this.accountReady===l&&(this.accountReady=null)}),this.accountReady=l}return this.accountReady};this.accountsReady=i;const d=()=>i().then(l=>l.reach(),()=>{});for(const l of["pointerenter","focus","touchstart"])e.addEventListener(l,d,{passive:!0});this.accountWatch=new AbortController;for(const l of["pointerdown","keydown"])document.addEventListener(l,d,{passive:!0,once:!0,signal:this.accountWatch.signal});n.addEventListener("beforetoggle",l=>{if(l.newState!=="open"||t)return;l.preventDefault();const m=()=>{const w=this.$("account-panel");w.matches(":popover-open")||w.showPopover()};i().then(m,()=>c()||m())}),s(),Se().then(s)}watchHeight(){"ResizeObserver"in window&&(this.heightWatch=new ResizeObserver(([e])=>{var t,s;const n=((s=(t=e.borderBoxSize)==null?void 0:t[0])==null?void 0:s.blockSize)??e.target.getBoundingClientRect().height;this.style.setProperty("--frame-height",`${n}px`)}),this.heightWatch.observe(this))}watchWindow(){var t;(t=this.windowWatch)==null||t.disconnect();const e=this.shadowRoot.querySelector(".canvas"),n=()=>{const s=document.documentElement,c=getComputedStyle(e).display!=="none",i=e.getBoundingClientRect(),d=c?{top:i.top,right:s.clientWidth-i.right,bottom:s.clientHeight-i.bottom,left:i.left,radius:parseFloat(getComputedStyle(e).borderTopLeftRadius)||0}:{top:0,right:0,bottom:0,left:0,radius:0};for(const[h,p]of Object.entries(d))s.style.setProperty(`--prism-window-${h}`,`${Math.max(0,Math.round(p*100)/100)}px`)};"ResizeObserver"in window&&(this.windowWatch=new ResizeObserver(n),this.windowWatch.observe(e)),n()}share(){const e=this,{live:n,name:t,text:s,card:c}=e.data,i=e.$("share"),d=e.$("share-panel"),h=typeof navigator.share=="function",p=typeof d.showPopover=="function",l=matchMedia("(pointer: coarse)").matches,m=v=>{e.$("bar-status").textContent=v,setTimeout(()=>e.$("bar-status").textContent="",1600)},w=async()=>{try{return await navigator.share({title:t,text:s,url:n}),!0}catch(v){return(v==null?void 0:v.name)==="AbortError"}},y=async()=>{try{return await navigator.clipboard.writeText(n),!0}catch{return!1}},b=async()=>{const v=await y();i.classList.toggle("copied",v),i.title=v?"Link copied":`Copy the link: ${n}`,m(i.title),setTimeout(()=>{i.classList.remove("copied"),i.title="Share"},1600)};if(l&&h||!p){i.removeAttribute("popovertarget"),i.addEventListener("click",async()=>{h&&await w()||await b()});return}d.addEventListener("beforetoggle",v=>{if(v.newState==="open"&&(te(e,i,d,"share",23,8,"right"),!e.$("share-image").firstChild)){const R=Object.assign(new Image(1200,630),{src:c,alt:"",decoding:"async"});e.$("share-image").append(R)}}),e.$("share-copy").addEventListener("click",async()=>{const v=await y(),R=e.$("share-copy");R.classList.toggle("copied",v),e.$("share-copy-label").textContent=v?"Copied":"Select the link",m(v?"Link copied":"Copy failed; select the link"),setTimeout(()=>{R.classList.remove("copied"),e.$("share-copy-label").textContent="Copy link"},1600)});for(const v of d.querySelectorAll("a.share-target"))v.addEventListener("click",()=>d.hidePopover());h&&(e.$("share-more-item").hidden=!1,e.$("share-more").addEventListener("click",async()=>{d.hidePopover(),await w()||await b()}))}omnibox(){var he;const e=this,n=e.$("address"),t=e.$("omnibox"),s=e.$("omnibox-list"),c=e.shadowRoot.querySelector(".inner"),i=t.value,d=i.replace(/^holo:\/\//,""),h=e.data.name,p=e.data.home,l={get fingerprint(){return e.getAttribute("fingerprint")??""}};let m=null,w=null,y=[],b=0;const v=o=>o.length>12?`${o.slice(0,8)}…${o.slice(-4)}`:o,R=((he=document.querySelector('link[rel="icon"]'))==null?void 0:he.href)??"",re=o=>{try{if(typeof o.icon=="string")return new URL(o.icon,p).href;if(typeof o.live=="string")return new URL("icons/icon-192.png",new URL(o.live)).href}catch{}return""},A=o=>o.toLowerCase().replace(/[^a-z0-9]/g,""),Le=o=>{var k,x;const a=[...document.querySelectorAll('meta[http-equiv="Content-Security-Policy" i]')].map($=>$.content).join(";"),g=((k=/(?:^|;)\s*img-src([^;]*)/.exec(a))==null?void 0:k[1])??((x=/(?:^|;)\s*default-src([^;]*)/.exec(a))==null?void 0:x[1]);if(g===void 0)return!0;const f=new URL(o).origin;return f===location.origin&&g.includes("'self'")||g.includes(f)||/(^|\s)(\*|https:)(\s|$)/.test(g)};let se=[];const Ae=o=>fetch(new URL(o,p),{cache:"no-cache"}).then(a=>a.ok?a.json():[]).then(a=>Array.isArray(a)?a:[]).catch(()=>[]),Ce=()=>w??(w=Promise.all([Ae("registry/index.json"),ve()]).then(([o,a])=>{se=a.apps,m=o,e.applyStars(a)})),F=o=>{let a=o.trim();try{const g=new URL(a);g.href.startsWith(p)&&g.searchParams.get("r")&&(a=g.searchParams.get("r"))}catch{}return a.replace(/^holo:\/\//i,"").trim()},Me=o=>/^(sha256:|blake3:)?[0-9a-f]{8,64}$/i.test(o)||/^baf[a-z2-7]{20,}$/i.test(o)||/^https?:\/\//i.test(o);function Te(o){const a=o===i?"":F(o),g=A(a),f=a.replace(/^(sha256|blake3):/i,"").toLowerCase(),k=/^[0-9a-f]{4,64}$/.test(f),x=u=>!g||A(u).includes(g),$=u=>k&&!!u&&u.startsWith(f),E=[];(x(h)||x(d)||$(l.fingerprint))&&E.push({kind:"self",title:h,sub:`holo://${d}`,tag:"This app",icon:R,print:l.fingerprint,repo:P(e.data.repo),stars:Number(e.getAttribute("stars")),match:a});const C=new Set([A(h)]);for(const u of se){const L=u.address??u.name.toLowerCase().replace(/[^a-z0-9]+/g,"-").replace(/^-|-$/g,"");A(u.name)===A(h)||L===d||a&&!x(u.name)&&!x(L)||(C.add(A(u.name)),E.push({kind:"app",title:u.name,sub:`holo://${L}`,tag:"App",icon:re(u),print:u.fingerprint??"",repo:P(u.repository),stars:u.stars,live:u.live,match:a}))}const V={holo:0,model:1,image:2},M=new Map;let q=!1;for(const u of m??[]){if(u.blake3&&u.blake3===l.fingerprint||!$(u.sha256)&&!$(u.blake3)&&C.has(A(u.module??"")))continue;const L=x(u.module??""),j=$(u.sha256)||$(u.blake3);if(a&&!L&&!j)continue;const Y=!!u.blake3,K=Y?"holo":u.kind==="image"?"image":"model";if(q||(q=j),!j){const N=M.get(A(u.module??""));if(N&&V[N.kind]<=V[K])continue;N&&E.splice(E.indexOf(N),1)}const pe={kind:K,title:u.module??"Untitled",sub:Y?`blake3:${v(u.blake3)}`:`sha256:${v(u.sha256)}`,tag:{holo:"App",model:"Model",image:"Image"}[K],icon:re(u),repo:P(u.repository),print:u.blake3??u.sha256??"",target:Y?`blake3:${u.blake3}`:u.sha256,match:L?a:""};E.push(pe),j||M.set(A(u.module??""),pe)}const G=E.slice(0,6),Oe=u=>{const L=u.match(/^((?:sha256|blake3):)?([0-9a-f]{13,})$/i);return L?`${L[1]??""}${v(L[2])}`:u.length>48?`${u.slice(0,47)}…`:u},ue=f.length===64&&f===l.fingerprint;return a&&Me(a)&&!ue&&!q?G.unshift({kind:"open",title:`Open ${Oe(a)}`,sub:"Verified in Holo Search",target:a}):a&&!ue&&!q&&G.push({kind:"search",title:a,sub:"Search Prism apps",target:a}),G}const ae={open:'<path d="M5 12h14M13 6l6 6-6 6" />',search:'<circle cx="11" cy="11" r="6.5" /><path d="m20 20-4.2-4.2" />'},oe=o=>{var f;const a=Object.assign(document.createElement("span"),{className:"opt-tile",textContent:(((f=o.title.match(/[\p{L}\p{N}]/u))==null?void 0:f[0])??"?").toUpperCase()}),g=/^[0-9a-f]{4}/i.test(o.print)?parseInt(o.print.slice(0,4),16):[...o.title].reduce((k,x)=>k*31+x.codePointAt(0),7);return a.style.setProperty("--tile-hue",String(Math.abs(g)%360)),a},Re=o=>{const a=document.createElement("span");if(a.className="opt-icon",ae[o.kind])return a.innerHTML=`<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false">${ae[o.kind]}</svg>`,a;if(!o.icon||!Le(o.icon))return a.append(oe(o)),a;const g=Object.assign(new Image(24,24),{alt:"",decoding:"async"});return g.addEventListener("error",()=>g.replaceWith(oe(o)),{once:!0}),g.src=o.icon,a.append(g),a},Pe=(o,a)=>{const g=document.createElement("span");g.className="opt-title";const f=x=>{const $=document.createElement("b");return $.textContent=x,$},k=a?o.toLowerCase().indexOf(a.toLowerCase()):-1;return k<0?g.append(f(o)):g.append(f(o.slice(0,k)),o.slice(k,k+a.length),f(o.slice(k+a.length))),g};function O(){y=Te(t.value),b=Math.min(b,Math.max(y.length-1,0));const o=y.map((a,g)=>{const f=Object.assign(document.createElement("li"),{id:`omnibox-${g}`,className:`opt opt-${a.kind}`});f.setAttribute("role","option"),f.setAttribute("aria-selected",String(g===b));const k=Object.assign(document.createElement("span"),{className:"opt-sub",textContent:a.sub}),x=document.createElement("span");x.className="opt-fill",f.append(Re(a),Pe(a.title,a.match),k,x);const $=a.repo?a.repo.split("/")[0]:"";if($){const E=Object.assign(document.createElement("span"),{className:"opt-owner",textContent:$,title:`github.com/${a.repo}`});f.append(E);const C=document.createElement("span");C.className="opt-stars",(M=>{C.classList.toggle("unknown",!Number.isInteger(M)),Number.isInteger(M)&&(C.innerHTML=Ke+Ze,C.append(we(M)),C.title=`${M} star${M===1?"":"s"} on GitHub`)})(Number.isInteger(a.stars)?a.stars:null),f.append(C)}return f.setAttribute("aria-label",[a.title,a.sub,a.repo&&`by ${a.repo.split("/")[0]}`,a.tag].filter(Boolean).join(", ")),f.addEventListener("pointerdown",E=>E.preventDefault()),f.addEventListener("pointermove",()=>ie(g)),f.addEventListener("click",()=>_(a)),f});if(!m){const a=document.createElement("li");a.className="opt-note",a.setAttribute("role","presentation"),a.textContent="Loading Prism apps",o.push(a)}s.replaceChildren(...o),s.hidden=o.length===0,t.setAttribute("aria-expanded",String(!s.hidden)),y.length?t.setAttribute("aria-activedescendant",`omnibox-${b}`):t.removeAttribute("aria-activedescendant"),le()}function ie(o){var a;if(y.length){b=(o+y.length)%y.length;for(const g of s.querySelectorAll(".opt"))g.setAttribute("aria-selected",String(g.id===`omnibox-${b}`));t.setAttribute("aria-activedescendant",`omnibox-${b}`),(a=e.$(`omnibox-${b}`))==null||a.scrollIntoView({block:"nearest"}),le()}}function H(){c.classList.remove("editing"),s.hidden=!0,t.setAttribute("aria-expanded","false"),t.removeAttribute("aria-activedescendant"),t.value=i,b=0}const ce=o=>!o||o.kind==="self"?"":o.kind==="app"?o.live:`${p}?r=${encodeURIComponent(o.target)}`;let de=0;const le=()=>{clearTimeout(de),de=setTimeout(()=>be(ce(y[b])),80)};function _(o){if(o.kind==="self"){t.blur(),H();const a=matchMedia("(prefers-reduced-motion: reduce)").matches;scrollTo({top:0,behavior:a?"auto":"smooth"});return}s.hidden=!0,location.assign(ce(o))}t.addEventListener("focus",()=>{c.classList.add("editing"),t.select(),b=0,O(),Ce().then(()=>e.shadowRoot.activeElement===t&&O())}),t.addEventListener("input",()=>{b=0,O()}),t.addEventListener("keydown",o=>{o.key==="ArrowDown"||o.key==="ArrowUp"?(o.preventDefault(),s.hidden&&O(),ie(b+(o.key==="ArrowDown"?1:-1))):o.key==="Tab"&&!o.shiftKey?H():o.key==="Escape"&&(o.preventDefault(),t.value!==i?(t.value=i,t.select(),b=0,O()):(t.blur(),H()))}),t.addEventListener("blur",H),n.addEventListener("submit",o=>{o.preventDefault();const a=y[b]??y[0];a?_(a):F(t.value)&&_({kind:"search",target:F(t.value)})})}}me(Ee,"observedAttributes",["name","address","live","repo","home","purpose","card","identity","verdict","verdict-label","fingerprint","proof","proof-url","examples","stars"]);globalThis.customElements&&!customElements.get("prism-frame")&&customElements.define("prism-frame",Ee);
