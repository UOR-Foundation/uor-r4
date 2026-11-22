import{_ as _e}from"./preload-helper-C1FmrZbK.js";const qe=`/* Every panel the bar opens: the shield's checks, sharing, the address bar's
 * suggestions and the theme (its modes, the Unsplash search and the photos).
 * Loaded with frame/panels.mjs after the visitor's first move, never with the
 * page; a panel opened before then waits for them. */
/* The popovers' common surface and titles. */
.theme-panel, .trust-panel, .share-panel {
  position: fixed;
  margin: 0;
  overflow: auto;
  border: var(--border-width) solid var(--border);
  border-radius: var(--radius);
  background: var(--popover);
  color: var(--popover-foreground);
  box-shadow: var(--shadow-overlay);
  transition: opacity var(--duration) var(--ease), transform var(--duration) var(--ease), overlay var(--duration) allow-discrete, display var(--duration) allow-discrete;
}
.theme-panel:not(:popover-open), .trust-panel:not(:popover-open), .share-panel:not(:popover-open) { opacity: 0; transform: translateY(-0.25rem) scale(0.98); }
:host([dark]) :is(.theme-panel, .trust-panel, .share-panel, .account-panel) { box-shadow: none; border-color: var(--border-strong); }
/* The theme panel: three modes side by side, then three photos to set
 * behind the page, then the photographer's credit. It opens under the theme
 * button (the script sets --theme-top and --theme-right) as share does. */
.theme-panel {
  inset: var(--theme-top, 3rem) var(--theme-right, 1rem) auto auto;
  width: min(20rem, 100vw - 2rem);
  max-height: calc(100vh - var(--theme-top, 3rem) - 1rem);
  padding: var(--space-3);
  font-size: var(--text-14);
  scrollbar-width: thin;
  scrollbar-color: var(--border-strong) transparent;
  transform-origin: top right;
}
.theme-title, .share-title, .trust-title { font-family: var(--font-display); font-weight: 600; font-size: var(--text-16); letter-spacing: var(--tracking-display); }
.theme-title {
  margin: 0 0 var(--space-3);
  padding: 0 var(--space-1);
}
/* The modes: one slim segmented switch, as a system setting draws it. The
 * mode in use is a raised chip inside a sunken track; small, fine icons. */
.modes {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 2px;
  padding: 2px;
  border: var(--border-width) solid var(--border);
  border-radius: calc(var(--radius-control) + 2px);
  background: color-mix(in oklab, var(--muted), var(--background) 40%);
}
.mode {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.375rem;
  min-height: 1.875rem;
  padding: 0 var(--space-2);
  border: 0;
  border-radius: var(--radius-control);
  background: transparent;
  color: var(--muted-foreground);
  font-size: 0.8125rem;
  font-weight: 500;
  letter-spacing: 0.005em;
}
.mode svg { width: 0.875rem; height: 0.875rem; stroke-width: 1.6; }
.mode:hover { background: transparent; color: var(--foreground); }
.mode[aria-pressed="true"] {
  background: var(--popover);
  color: var(--foreground);
  box-shadow: 0 0 0 var(--border-width) var(--border), 0 1px 2px rgb(0 0 0 / 0.12);
}
:host([dark]) .mode[aria-pressed="true"] { background: color-mix(in oklab, var(--popover), var(--foreground) 9%); box-shadow: 0 1px 2px rgb(0 0 0 / 0.4); }
.photos { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.375rem; margin-top: var(--space-2); }
.photo-pick {
  position: relative;
  aspect-ratio: 8 / 5;
  min-height: 0;
  padding: 0;
  overflow: hidden;
  border: 0;
  border-radius: var(--radius-control);
  background: var(--muted);
}
/* Each tile shows the photo's own colour at once and the photo fades in
 * over it, so a page of results arrives as colour, then detail. */
.photo-pick img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  opacity: 0;
  transition: opacity 240ms var(--ease), transform var(--duration) var(--ease);
}
.photo-pick.ready img { opacity: 1; }
.photo-pick:hover img { transform: scale(1.04); }
/* While Unsplash answers: nine quiet tiles, breathing. */
.photo-pick.blank { display: block; animation: breathe 1.2s var(--ease) infinite alternate; }
.photo-pick.blank::after { display: none; }

/* Search: a quiet field under the modes, the busy mark at its end. */
.find {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  height: 2rem;
  margin-top: var(--space-3);
  padding: 0 var(--space-2) 0 0.625rem;
  border: var(--border-width) solid var(--border);
  border-radius: var(--radius-control);
  background: color-mix(in oklab, var(--muted), var(--background) 40%);
  color: var(--muted-foreground);
  transition: border-color var(--duration) var(--ease), background var(--duration) var(--ease);
}
.find:focus-within { border-color: var(--ring); background: var(--popover); color: var(--foreground); }
.find svg { width: 0.875rem; height: 0.875rem; stroke-width: 1.6; }
.find input {
  flex: 1;
  min-width: 0;
  height: 100%;
  padding: 0;
  border: 0;
  outline: 0;
  background: transparent;
  color: var(--foreground);
  font: inherit;
  font-size: 0.8125rem;
}
.find input::placeholder { color: var(--muted-foreground); }
.find input::-webkit-search-cancel-button { -webkit-appearance: none; appearance: none; }
.find-busy {
  flex: none;
  width: 0.75rem;
  height: 0.75rem;
  border: 1.5px solid color-mix(in oklab, currentColor 25%, transparent);
  border-top-color: currentColor;
  border-radius: 50%;
  opacity: 0;
  transition: opacity var(--duration) var(--ease);
}
.find.busy .find-busy { opacity: 1; animation: spin 0.7s linear infinite; }
.photos-note { margin: var(--space-2) 0 0; padding: 0 var(--space-1); color: var(--muted-foreground); font-size: 0.75rem; }
.photos-more {
  display: block;
  width: 100%;
  min-height: 1.875rem;
  margin-top: var(--space-2);
  border: 0;
  background: transparent;
  color: var(--muted-foreground);
  font-size: 0.75rem;
}
.photos-more:hover { background: var(--accent); color: var(--foreground); }
/* The photo in use, ringed; ringed in the accent only while it is shown. */
.photo-pick::after {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  box-shadow: inset 0 0 0 var(--border-width) color-mix(in oklab, var(--foreground) 12%, transparent);
  pointer-events: none;
}
.photo-pick[aria-pressed="true"]::after { box-shadow: inset 0 0 0 2px var(--muted-foreground); }
:host([immersive]) .photo-pick[aria-pressed="true"]::after { box-shadow: inset 0 0 0 2px var(--ring); }
.credit { margin: var(--space-3) 0 0; padding: 0 var(--space-1); color: var(--muted-foreground); font-size: 0.75rem; }
.credit a { color: inherit; text-decoration: underline; text-decoration-color: color-mix(in oklab, currentColor 40%, transparent); text-underline-offset: 0.15em; }
.credit a:hover { color: var(--foreground); }
/* The suggestions: one card under the pill, the chosen row tinted. */
.omnibox-list {
  position: absolute;
  top: calc(100% + var(--space-2));
  left: 0;
  right: 0;
  z-index: 2;
  max-height: min(26rem, 70vh);
  margin: 0;
  padding: var(--space-1);
  overflow: auto;
  list-style: none;
  border: var(--border-width) solid var(--border);
  border-radius: var(--radius);
  background: var(--popover);
  color: var(--popover-foreground);
  box-shadow: var(--shadow-overlay);
  white-space: normal;
  cursor: default;
}
:host([dark]) .omnibox-list { box-shadow: none; border-color: var(--border-strong); }
/* A suggestion: one row, read left to right. The app's icon, its name, its
 * address or short fingerprint, and on the right what it is. Every row is
 * the same height; anything too long ends in an ellipsis. */
.opt {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  min-height: 2.5rem;
  padding: 0 var(--space-3);
  border-radius: var(--radius-control);
  font-size: var(--text-14);
  white-space: nowrap;
  cursor: pointer;
}
.opt[aria-selected="true"] { background: var(--accent); }
.opt-icon {
  flex: none;
  display: grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  color: var(--muted-foreground);
}
.opt-icon img { display: block; width: 1.5rem; height: 1.5rem; border-radius: 0.375rem; object-fit: cover; }
.opt-icon svg { width: 1rem; height: 1rem; }
/* The tile: the name's first letter on the app's own hue. */
.opt-tile {
  display: grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 0.375rem;
  background: oklch(0.6 0.11 var(--tile-hue, 250));
  color: #fff;
  font-family: var(--font-display);
  font-size: 0.75rem;
  font-weight: 600;
  line-height: 1;
}
:host([dark]) .opt-tile { background: oklch(0.52 0.1 var(--tile-hue, 250)); }
.opt-title { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; color: var(--muted-foreground); }
.opt-title b { font-weight: 600; color: var(--foreground); }
.opt-sub { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-family: var(--font-mono); font-size: 0.8125rem; color: var(--muted-foreground); }
/* Owner and stars sit on the right: quiet, one line. A row says what it is
 * to a screen reader; on screen, this app is the first row, chosen. */
.opt-fill { flex: 1 1 0; min-width: 0; }
.opt-owner { flex: none; max-width: 9rem; overflow: hidden; text-overflow: ellipsis; font-size: 0.8125rem; color: var(--muted-foreground); }
.opt-stars { flex: none; display: inline-flex; align-items: center; justify-content: flex-end; gap: 0.25rem; min-width: 3.25rem; font-size: 0.8125rem; font-weight: 500; font-variant-numeric: tabular-nums; color: var(--muted-foreground); }
/* A count not known yet keeps its place, so owners stay in line. */
.opt-stars.unknown { visibility: hidden; }
.opt-stars svg.star { width: 0.75rem; height: 0.75rem; fill: #e3b341; stroke: none; }
.opt-stars svg.gh { width: 0.8125rem; height: 0.8125rem; margin-inline-end: 0.125rem; color: var(--muted-foreground); }
.opt-note { padding: var(--space-2) var(--space-3); font-size: var(--text-14); color: var(--muted-foreground); }

/* The panel: what a browser's page information is to a page, for an app.
 * A headline and one line under it, then the three checks, each with its
 * mark, its name and what was found, then the page's full details. It
 * opens under the shield (the script sets --trust-top and --trust-left),
 * lifts in over one beat and closes on Escape or a click outside. */
.trust-panel {
  inset: var(--trust-top, 3rem) auto auto var(--trust-left, 1rem);
  width: min(22rem, 100vw - 2rem);
  max-height: calc(100vh - var(--trust-top, 3rem) - 1rem);
  padding: var(--space-2);
  font-size: var(--text-14);
  line-height: 1.45;
  transform-origin: top left;
}
.trust-panel p { margin: 0; }

.trust-head {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-2) var(--space-3);
  border-bottom: var(--border-width) solid var(--border);
}
.trust-words { min-width: 0; }
.check { display: flex; gap: var(--space-3); padding: var(--space-2); }
.check .mark { flex: none; display: grid; place-items: center; width: 1.25rem; height: 1.3125rem; }
.check .mark svg { width: 1rem; height: 1rem; fill: none; stroke: currentColor; stroke-width: 1.75; }
.check .ok, .check .bad { display: none; }
.check.good .ok, .check.bad .bad { display: inline; }
.check.good .wait, .check.bad .wait { display: none; }
.check.good .mark { color: var(--success); }
.check.bad .mark { color: var(--destructive); }
.check.wait .mark { color: var(--muted-foreground); }
.check-words { min-width: 0; display: grid; gap: 0.125rem; }
.check-title { font-weight: 600; }
.check-detail { color: var(--muted-foreground); overflow-wrap: anywhere; }
#check-proved .check-detail { color: var(--foreground); }
.check-meta { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--space-2); color: var(--muted-foreground); font-size: 0.8125rem; }
.check-meta code { font-family: var(--font-mono); font-size: 0.8125rem; color: var(--foreground); }

/* Small text actions in the panel: Copy, Attestation. */
.trust-panel .text {
  min-height: 0;
  padding: 0;
  border: 0;
  background: none;
  color: var(--foreground);
  font: inherit;
  font-weight: 500;
  text-decoration: underline;
  text-decoration-color: var(--border-strong);
  text-underline-offset: 0.2em;
  cursor: pointer;
}
.trust-panel .text:hover { background: none; text-decoration-color: currentColor; }

/* The page's full verification details, one row at the foot. */
.trust-details {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 2.5rem;
  padding: 0 var(--space-2);
  border-top: var(--border-width) solid var(--border);
  border-radius: 0 0 calc(var(--radius) - var(--space-2)) calc(var(--radius) - var(--space-2));
  color: var(--foreground);
  font-weight: 500;
  text-decoration: none;
}
.trust-details:hover { background: var(--accent); }
.trust-details svg { width: 1rem; height: 1rem; color: var(--muted-foreground); }

/* The share panel: the card the platforms will show, the link to copy, and
 * one tap to each platform. It opens under the share button (the script sets
 * --share-top and --share-right), lifts in over one beat, closes on Escape or
 * a click outside, and gives focus back to the button. Light ground: the
 * overlay shadow; dark ground: no shadow, a stronger hairline. */
.share-panel {
  inset: var(--share-top, 4rem) var(--share-right, 1rem) auto auto;
  width: min(23rem, 100vw - 2rem);
  max-height: calc(100vh - var(--share-top, 4rem) - 1rem);
  padding: var(--space-4);
  transform-origin: top right;
}
.share-title {
  margin: 0 0 var(--space-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* The card, exactly as the platforms will show it. */
.share-image {
  aspect-ratio: 1200 / 630;
  margin: 0 0 var(--space-3);
  border: var(--border-width) solid var(--border);
  border-radius: var(--radius-control);
  overflow: hidden;
  background: var(--muted);
}
.share-image img { display: block; width: 100%; height: 100%; }
/* The link and its copy button, one field. */
.share-link {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  margin: 0 0 var(--space-4);
  padding: var(--space-1) var(--space-1) var(--space-1) var(--space-3);
  border: var(--border-width) solid var(--input);
  border-radius: var(--radius-control);
  background: var(--background);
}
/* The platforms: a round glyph each, its name below. */
.share-targets {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(3.5rem, 1fr));
  gap: var(--space-2);
  margin: 0;
  padding: 0;
  list-style: none;
}
.share-target {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--space-1);
  width: 100%;
  min-height: auto;
  padding: var(--space-1) 0;
  border: 0;
  border-radius: var(--radius-control);
  background: transparent;
  color: var(--muted-foreground);
  font-size: var(--text-14);
  font-weight: 500;
  text-decoration: none;
  cursor: pointer;
}
.share-target:hover { background: transparent; color: var(--foreground); }
.share-target:hover .share-glyph { background: var(--accent); }
.share-target:active .share-glyph { transform: scale(0.94); }

/* The account dialog: centred over the app, which dims and blurs behind it,
 * so the one thing to do is the only thing in view. Its proportions follow
 * the golden ratio (1.618): the width is 1.618 x 16rem, the padding 1.618rem,
 * the title 1.618 x the body text, the gaps 0.618, 1 and 1.618rem, and the
 * backdrop dims by 0.382. Outside, Escape or the close button dismisses it. */
.account-panel { position: fixed; inset: 0; width: min(25.888rem, 100vw - 2rem); height: fit-content; max-height: calc(100dvh - 2rem); margin: auto; padding: 1.618rem; overflow: auto; border: var(--border-width) solid var(--border); border-radius: calc(var(--radius) * 1.618); background: var(--popover); color: var(--popover-foreground); box-shadow: var(--shadow-overlay); font-size: var(--text-14); line-height: 1.5; transition: opacity var(--duration) var(--ease), transform var(--duration) var(--ease), overlay var(--duration) allow-discrete, display var(--duration) allow-discrete; }
.account-panel:not(:popover-open) { opacity: 0; transform: scale(0.98); }
@starting-style {
  .account-panel:popover-open { opacity: 0; transform: scale(0.98); }
}
.account-panel::backdrop {
  background: rgb(0 0 0 / 0.382);
  -webkit-backdrop-filter: blur(1rem);
  backdrop-filter: blur(1rem);
}
.account-panel p, .account-panel h2 { margin: 0; }
.account-close { position: absolute; top: 1rem; right: 1rem; display: grid; place-items: center; width: 2rem; height: 2rem; min-height: 0; padding: 0; border: 0; border-radius: var(--radius-control); background: none; color: var(--muted-foreground); cursor: pointer; }
.account-close:hover { background: var(--accent); color: var(--foreground); }
.account-close svg { fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
.account-title { padding-right: 2.618rem; font-family: var(--font-display); font-weight: 600; font-size: 1.382rem; line-height: 1.236; letter-spacing: var(--tracking-display); }
.account-sub { margin: 0.382rem 0 1rem !important; color: var(--muted-foreground); font-size: var(--text-14); }
.account-in { display: grid; gap: 0.382rem; }
.account-id { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); margin-bottom: 0.618rem !important; padding: 0.618rem 1rem; border: var(--border-width) solid var(--border); border-radius: var(--radius-control); background: var(--background); }
.account-id code { font-family: var(--font-mono); color: var(--muted-foreground); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.account-qr { display: block; width: min(100%, 14rem); aspect-ratio: 1; margin: 0 auto 0.618rem; background: #fff; border-radius: var(--radius-control); }
.account-qr path { fill: #000; }
.account-panel .text { padding: 0; border: 0; background: none; color: var(--foreground); font-weight: 500; text-decoration: underline; text-decoration-color: var(--border-strong); text-underline-offset: 0.2em; cursor: pointer; }
/* The id itself, then the one thing worth doing now, then every choice grouped by why you would make it:
 * each row says what it does, and in a muted line, why. Icons are outlines at the text colour. */
.account-panel .glyph { flex: none; width: 1.125rem; height: 1.125rem; fill: none; stroke: currentColor; stroke-width: 1.75; stroke-linecap: round; stroke-linejoin: round; }
.account-card { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem; border: var(--border-width) solid var(--border); border-radius: calc(var(--radius) * 1.236); background: var(--background); }
.account-panel .account-avatar { width: 2.5rem; height: 2.5rem; padding: 0.5rem; border-radius: 50%; background: var(--accent); stroke-width: 1.5; }
.account-who { display: grid; flex: 1; min-width: 0; gap: 0.125rem; }
.account-who code { font-family: var(--font-mono); font-size: var(--text-14); color: var(--foreground); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.account-panel small { display: flex; align-items: center; gap: 0.25rem; color: var(--muted-foreground); font-size: 0.75rem; line-height: 1.4; }
.account-who small .glyph { width: 0.75rem; height: 0.75rem; }
.account-icon { display: grid; place-items: center; width: 2rem; height: 2rem; min-height: 0; padding: 0; border: 0; border-radius: var(--radius-control); background: none; color: var(--muted-foreground); cursor: pointer; }
.account-icon:hover { background: var(--accent); color: var(--foreground); }
.account-kit { display: flex; gap: 0.75rem; margin-top: 0.382rem; padding: 0.875rem; border: var(--border-width) solid var(--border-strong); border-radius: calc(var(--radius) * 1.236); }
.account-kit > span { display: grid; gap: 0.25rem; flex: 1; }
.account-kit small { display: block; margin-bottom: 0.5rem; }
.account-kit .primary { min-height: 2.25rem; font-size: var(--text-14); }
.account-group { margin: 1rem 0 0.125rem !important; padding: 0 0.625rem; color: var(--muted-foreground); font-size: 0.75rem; font-weight: 500; }
.account-panel .row { display: flex; align-items: center; justify-content: flex-start; gap: 0.75rem; width: 100%; min-height: 2.618rem; padding: 0.5rem 0.625rem; border: 0; border-radius: var(--radius-control); background: none; color: var(--foreground); font: inherit; text-align: start; cursor: pointer; transition: background var(--duration) var(--ease); }
.account-panel .row > span { display: grid; flex: 1; min-width: 0; }
.account-panel .row b { font-weight: 500; }
.account-panel .row > .glyph:first-child { color: var(--muted-foreground); }
.account-panel .row .chevron { width: 1rem; height: 1rem; color: var(--muted-foreground); opacity: 0.618; }
.account-panel .row:hover { background: var(--accent); }
.account-panel .row:focus-visible, .account-panel .text:focus-visible, .account-close:focus-visible, .account-icon:focus-visible { outline: var(--ring-width) solid var(--ring); outline-offset: var(--ring-offset); }
.account-panel .primary { width: 100%; min-height: 2.618rem; font-size: 1rem; }
.account-panel .account-in > p { margin-bottom: 0.618rem; color: var(--muted-foreground); }
.account-panel .account-in > p b { color: var(--foreground); font-weight: 600; }
.account-panel input:not([type="file"]) { width: 100%; min-height: 2.618rem; padding: 0 1rem; border: var(--border-width) solid var(--border); border-radius: var(--radius-control); background: var(--background); color: var(--foreground); font: inherit; font-size: 1rem; }
.account-panel #account-code { margin-top: 0.382rem; font-family: var(--font-mono); letter-spacing: 0.2em; }
.account-panel label { display: grid; color: var(--muted-foreground); }
.account-panel input:focus-visible { outline: var(--ring-width) solid var(--ring); outline-offset: var(--ring-offset); }
.account-code { margin-top: 0.618rem !important; color: var(--foreground); font-size: 1rem; }
.account-devices { display: grid; gap: 0.382rem; margin: 0; padding: 0; list-style: none; }
.account-devices li { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); min-height: 2.618rem; padding: 0 1rem; border: var(--border-width) solid var(--border); border-radius: var(--radius-control); }
.account-devices code { font-family: var(--font-mono); color: var(--muted-foreground); }
.account-error { margin-top: 1rem !important; color: var(--destructive, #c2410c); }
.account-panel.busy > :not(.account-close) { opacity: 0.618; pointer-events: none; }
@media (pointer: coarse) {
  .account-panel .row, .account-panel .primary, .account-panel input:not([type="file"]) { min-height: var(--touch); }
  .account-close { top: 0.618rem; right: 0.618rem; width: var(--touch); height: var(--touch); min-height: var(--touch); }
}
@media (prefers-reduced-transparency: reduce) { .account-panel::backdrop { -webkit-backdrop-filter: none; backdrop-filter: none; background: rgb(0 0 0 / 0.618); } }
`,ce=typeof CSSStyleSheet=="function"?new CSSStyleSheet:null;ce==null||ce.replaceSync(qe);const Ie="utm_source=prism&utm_medium=referral",ne="https://prism-unsplash.trinity-03d.workers.dev/",He="https://uor-foundation.github.io/template/frame/",V=[{id:"E0AHdsENmDg",image:"https://images.unsplash.com/photo-1464802686167-b939a6910659?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHwxfHxzcGFjZXxlbnwxfDB8fHwxNzk0MDU1OTU2fDA&ixlib=rb-4.1.0",color:"#0c2659",alt:"The Milky Way in blue and violet",name:"Jeremy Thomas",user:"jeremythomasphoto",page:"https://unsplash.com/photos/blue-and-purple-galaxy-digital-wallpaper-E0AHdsENmDg"},{id:"qtRF_RxCAo0",image:"https://images.unsplash.com/photo-1610296669228-602fa827fc1f?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHw0fHxzcGFjZXxlbnwxfDB8fHwxNzk0MDU1OTU2fDA&ixlib=rb-4.1.0",color:"#262626",alt:"A nebula in blue, gold and rust",name:"Aldebaran S",user:"aldebarans",page:"https://unsplash.com/photos/blue-and-black-galaxy-digital-wallpaper-qtRF_RxCAo0"},{id:"RF4p4rTM-2s",image:"https://images.unsplash.com/photo-1506703719100-a0f3a48c0f86?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHw1fHxtaWxreSUyMHdheXxlbnwxfDB8fHwxNzk0MDU2MjUxfDA&ixlib=rb-4.1.0",color:"#262626",alt:"The Andromeda galaxy among stars",name:"Bryan Goff",user:"bryangoffphoto",page:"https://unsplash.com/photos/galaxy-with-starry-night-RF4p4rTM-2s"},{id:"Q1p7bh3SHj8",image:"https://images.unsplash.com/photo-1451187580459-43490279c0fa?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHw1fHxzcGFjZXxlbnwxfDB8fHwxNzk0MDU1OTU2fDA&ixlib=rb-4.1.0",color:"#0c2626",alt:"City lights across Earth at night, from orbit",name:"NASA",user:"nasa",page:"https://unsplash.com/photos/photo-of-outer-space-Q1p7bh3SHj8"},{id:"t7EL2iG3jMc",image:"https://images.unsplash.com/photo-1534996858221-380b92700493?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHw5fHxzcGFjZXxlbnwxfDB8fHwxNzk0MDU1OTU2fDA&ixlib=rb-4.1.0",color:"#59598c",alt:"Earth's blue horizon against space",name:"ActionVance",user:"actionvance",page:"https://unsplash.com/photos/outer-space-photography-of-earth-t7EL2iG3jMc"},{id:"9wH624ALFQA",image:"https://images.unsplash.com/photo-1515705576963-95cad62945b6?ixid=M3w4OTc5NTl8MHwxfHNlYXJjaHwxfHxtaWxreSUyMHdheXxlbnwxfDB8fHwxNzk0MDU2MjUxfDA&ixlib=rb-4.1.0",color:"#0c2640",alt:"The Milky Way rising over mountains",name:"Dns Dgn",user:"dnsdgn",page:"https://unsplash.com/photos/milky-way-on-mountains-9wH624ALFQA"},{id:"oMcTmNHclZI",image:"https://images.unsplash.com/photo-1628818144466-856f7d477125?ixid=M3w4OTc5NTl8MHwxfGFsbHx8fHx8fHx8fDE3OTQwNTIyMTV8&ixlib=rb-4.1.0",color:"#0c2626",alt:"Green and violet aurora over a starry sky",name:"Condor Wei",user:"cwcanchn",page:"https://unsplash.com/photos/aurora-borealis-in-starry-night-sky-oMcTmNHclZI"},{id:"cZgVpseeazg",image:"https://images.unsplash.com/photo-1545431766-45ff67845191?ixid=M3w4OTc5NTl8MHwxfGFsbHx8fHx8fHx8fDE3OTQwNTIyMTB8&ixlib=rb-4.1.0",color:"#26260c",alt:"A soft blur of rainbow light",name:"Sean Sinclair",user:"seanwsinclair",page:"https://unsplash.com/photos/abstract-rainbow-color-blur-cZgVpseeazg"},{id:"0wFwSZn6I-I",image:"https://images.unsplash.com/photo-1709625862266-014ef072fd93?ixid=M3w4OTc5NTl8MHwxfGFsbHx8fHx8fHx8fDE3OTQwNTIyMTJ8&ixlib=rb-4.1.0",color:"#262626",alt:"Dark curved forms in soft light",name:"Pawel Czerwinski",user:"pawel_czerwinski",page:"https://unsplash.com/photos/a-black-and-white-photo-of-a-curved-object-0wFwSZn6I-I"}],$e="holo-backdrops",Ke=4,Fe=async e=>{try{return await(await caches.open($e)).match(e)??null}catch{return null}},Ye=async(e,a)=>{try{const i=await caches.open($e);await i.put(e,a);const l=await i.keys();for(const s of l.slice(0,Math.max(0,l.length-Ke)))await i.delete(s)}catch{}},Q=new Map,Ge=(e,{thumb:a=!1}={})=>{if(!Q.has(e)){const i=(async()=>{let l=a?null:await Fe(e);if(!l){if(l=await fetch(e),!l.ok)throw new Error(`backdrop: HTTP ${l.status}`);a||Ye(e,l.clone())}const s=await l.blob();return new Promise((u,n)=>{const h=new FileReader;h.onload=()=>u(h.result),h.onerror=()=>n(h.error),h.readAsDataURL(s)})})();i.catch(()=>Q.delete(e)),Q.set(e,i)}return Q.get(e)},ae=e=>V.some(a=>a.id===e.id),je=(e,a=!1)=>Ge(ae(e)?new URL(`backdrops/${e.id}${a?"-thumb":""}.jpg`,He).href:`${ne}image?${new URLSearchParams(a?{src:e.image,w:"240",h:"150"}:{src:e.image,w:"2400"})}`,{thumb:a}),Oe=()=>{var l;const e=((l=document.querySelector('meta[http-equiv="Content-Security-Policy" i]'))==null?void 0:l.content)??"",a=/(?:^|;)\s*connect-src\s([^;]*)/i.exec(e)??/(?:^|;)\s*default-src\s([^;]*)/i.exec(e);if(!a)return!0;const i=new URL(ne).origin;return a[1].trim().split(/\s+/).some(s=>s==="*"||s.replace(/\/$/,"")===i)};function he(e,a){var u;const{photo:i,recent:l}=a.storedTheme(),s=i??((u=e.chosen)==null?void 0:u.id);return[...V,...l,e.chosen].find(n=>n&&n.id===s)??V[0]}function Ct(e,a){const i=e.mode(),l=he(e,a),s=ae(l)||Oe()?l:V[0],u=document.documentElement;i==="immersive"&&(u.style.setProperty("--prism-backdrop-color",s.color),e.backdrop!==s.id&&(e.backdrop=s.id,je(s).then(h=>{e.backdrop===s.id&&u.style.setProperty("--prism-backdrop",`url("${h}")`)}).catch(()=>{e.backdrop===s.id&&(e.backdrop=null)})));for(const h of e.shadowRoot.querySelectorAll(".mode"))h.setAttribute("aria-pressed",String(h.dataset.mode===i));for(const h of e.shadowRoot.querySelectorAll("button.photo-pick"))h.setAttribute("aria-pressed",String(h.dataset.photo===s.id));const n=e.$("credit-name");n&&(n.textContent=s.name,n.href=`https://unsplash.com/@${s.user}?${Ie}`)}function It(e,a){for(const d of e.$("theme-panel").querySelectorAll(".mode"))d.addEventListener("click",()=>e.setTheme(d.dataset.mode));const i=e.$("photos"),l=e.$("photos-note"),s=e.$("photos-more"),u=e.$("find"),n=e.$("find-input");u.hidden=!Oe();let h="",r=1,y=null,b=0;const v=d=>{const k=Object.assign(document.createElement("button"),{type:"button",className:"photo-pick"});k.dataset.photo=d.id;const f=`${d.alt||"Photo"}, by ${d.name}`;k.setAttribute("aria-label",f),k.title=f,k.setAttribute("aria-pressed",String(d.id===he(e,a).id)),k.style.backgroundColor=d.color;const S=Object.assign(new Image(240,150),{alt:"",decoding:"async"});return S.addEventListener("load",()=>k.classList.add("ready"),{once:!0}),je(d,!0).then(C=>S.src=C).catch(()=>{}),k.append(S),k.addEventListener("click",()=>{e.setTheme("immersive",d),ae(d)||fetch(`${ne}use?id=${encodeURIComponent(d.id)}`,{method:"POST"}).catch(()=>{})}),k},T=d=>d.filter((k,f)=>d.findIndex(S=>S.id===k.id)===f),L=d=>{l.textContent=d,l.hidden=!d},M=()=>{const d=e.chosen&&!ae(e.chosen)?[e.chosen]:[],f=T([...d,...a.storedTheme().recent,...V]).slice(0,9),S=he(e,a);f.some(C=>C.id===S.id)||(f[f.length-1]=S),i.replaceChildren(...f.map(v)),s.hidden=!0,L("")},$=()=>i.replaceChildren(...Array.from({length:9},()=>{const d=document.createElement("span");return d.className="photo-pick blank",d})),P=d=>{y===d&&(u.classList.remove("busy"),i.setAttribute("aria-busy","false"))};async function j(d,k=0){y==null||y.abort();const f=y=new AbortController;u.classList.add("busy"),i.setAttribute("aria-busy","true"),k||($(),s.hidden=!0,L(""));let S=0;try{const C=await fetch(`${ne}search?${new URLSearchParams({q:d,page:String(k||1)})}`,{signal:f.signal});S=C.status;const N=await C.json();if(!C.ok)throw new Error(N.error??`HTTP ${S}`);const q=(Array.isArray(N.photos)?N.photos:[]).map(a.photoOf).filter(Boolean);r=N.page??1,k?i.append(...q.map(v)):i.replaceChildren(...q.map(v)),s.hidden=!N.more||!q.length,!k&&!q.length&&L(`No photos for “${d}”`)}catch(C){if(C.name==="AbortError")return;k||M(),L(S===429?"Unsplash needs a short rest. Try again soon.":"Search isn’t available right now.")}finally{P(f)}}return n.addEventListener("input",()=>{clearTimeout(b);const d=n.value.trim();if(d!==h){if(h=d,!d){y==null||y.abort(),P(y),M();return}b=setTimeout(()=>j(d),280)}}),n.addEventListener("keydown",d=>{d.key==="Enter"?(d.preventDefault(),clearTimeout(b),h&&j(h)):d.key==="Escape"&&n.value&&(d.preventDefault(),d.stopPropagation(),n.value="",n.dispatchEvent(new Event("input")))}),s.addEventListener("click",()=>h&&j(h,r+1)),{open:()=>h||M()}}const Re="prism/session/1",Pe=8*24*60*60*1e3,Ne=e=>btoa(String.fromCharCode(...new Uint8Array(e))).replace(/\+/g,"-").replace(/\//g,"_").replace(/=+$/,"");class re extends Error{constructor(a,i){super(i),this.name="IdentityError",this.code=a}}const x=(e,a)=>{throw new re(e,a)},de="/*PRISM_ID*/";let Te=null;const X=()=>Te??(Te=(async()=>{if(!/^[0-9a-f]{64}$/.test(de))return _e(()=>import("./prism-id-DPGTXmIr.js"),[],import.meta.url);const e=await(await fetch(new URL(`${de}/prism-id.mjs`,He))).arrayBuffer();if(Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",e)),l=>l.toString(16).padStart(2,"0")).join("")!==de)throw new Error("Prism id is not the module this frame names");const i=URL.createObjectURL(new Blob([e],{type:"text/javascript"}));try{return await import(i)}finally{URL.revokeObjectURL(i)}})().catch(e=>{throw Te=null,e}));async function We(e,{now:a=Date.now(),fresh:i=6e4,hear:l=!0}={}){const s=await X(),{app:u,envelope:n,records:h}=e??{},r=n==null?void 0:n.body;(typeof u!="string"||!/^https?:\/\/[^/]+$/.test(u))&&x("app","The session names no app"),(r==null?void 0:r.action)!==Re&&x("action","The signature is not a session");const{sessionKey:y,expires:b}=r.payload??{};(typeof y!="string"||!/^[\w-]{87}$/.test(y))&&x("key","The session key is malformed"),(!Number.isSafeInteger(b)||b<=a)&&x("expired","The session has expired"),b>r.at+Pe&&x("expired","The session lasts too long");let v;try{v=await s.logFromRecords(h)}catch(M){throw M instanceof s.PrismIdError&&x("log","The log does not parse"),M}const T=i?a:r.at;let L;try{L=await s.verifyAction(r.prism,v,n,{audience:u,now:T,window:i||1,...J&&l?{bus:A(s)}:{}})}catch(M){throw M instanceof s.PrismIdError&&x("log",`The log does not resolve: ${M.message}`),M}return L.allowed||x(L.reason==="scope"?"scope":"signature",`The session was refused (${L.reason})`),{account:r.prism,key:n.signer,sessionKey:y,expires:b}}function H(e,a){return new Promise((i,l)=>{const s=indexedDB.open("prism-id",1);s.onupgradeneeded=()=>s.result.createObjectStore("prism"),s.onerror=()=>l(s.error),s.onsuccess=()=>{const u=s.result.transaction("prism",e),n=a(u.objectStore("prism"));u.oncomplete=()=>(s.result.close(),i(n==null?void 0:n.result)),u.onerror=()=>(s.result.close(),l(u.error))}})}const Xe=()=>H("readonly",e=>e.get("self")).catch(()=>null),G=(e,a)=>H("readwrite",i=>(a&&i.put(a,"workspace"),i.put(e,"self"))),Je=()=>H("readwrite",e=>e.delete("self")),Ve=()=>H("readonly",e=>e.get("kit")).catch(()=>null),Ze=e=>H("readwrite",a=>a.put(e,"kit")),le=()=>H("readwrite",e=>e.delete("kit")),ee=()=>H("readonly",e=>e.get("guarding")).then(e=>e??[],()=>[]),Se=e=>H("readwrite",a=>a.put(e,"guarding")),Qe=()=>H("readonly",e=>e.get("guarded")).catch(()=>null),et=e=>H("readwrite",a=>a.put(e,"guarded")),pe=()=>H("readonly",e=>e.get("workspace")).catch(()=>null);async function tt(e,a,i){i&&i.prism!==a.prism&&x("removed","This device was removed from the Prism ID that keeps this work");const l=i?await e.openPrivate(a,i.sealed):{key:e.toBase64Url(crypto.getRandomValues(new Uint8Array(32)))},s=await e.currentBoundary(a).catch(()=>i?null:x("stale-key","This device is waiting for your Prism ID's newest key")),u=s&&(i==null?void 0:i.sealed.key)!==s.keyId?{prism:a.prism,sealed:(await e.sealPrivate(a,l)).sealed}:null;return{key:e.fromBase64Url(l.key),record:u}}async function nt(e,a,i){const{keyId:l}=await e.currentBoundary(a),s=await crypto.subtle.sign("HMAC",a.keyring.get(l).topic,new TextEncoder().encode(`prism/app-channel/1 ${i}`));return"prism-app:"+Array.from(new Uint8Array(s),u=>u.toString(16).padStart(2,"0")).join("")}const Ee=async(e,a,i,l)=>a&&i&&a.prism===i.prism?{prism:l.prism,sealed:(await e.sealPrivate(l,await e.openPrivate(i,a.sealed))).sealed}:null;let J=null,at=null;const rt=e=>{var l,s;const a=[...document.querySelectorAll('meta[http-equiv="Content-Security-Policy" i]')].map(u=>u.content).join(";"),i=((l=/(?:^|;)\s*connect-src([^;]*)/.exec(a))==null?void 0:l[1])??((s=/(?:^|;)\s*default-src([^;]*)/.exec(a))==null?void 0:s[1]);return i===void 0||i.includes(e)},A=e=>at??(at=e.createRelayBus({relay:J&&rt(new URL(J).origin)?J:null}));async function ot(e,a){for(const i of a.keyring.keys())await e.publishSync(a,A(e),{keyId:i}).catch(()=>{});await e.publishLog(a,A(e)).catch(()=>{})}async function F(e,a){for(const i of[...a.keyring.keys()]){const l=await e.syncTopic(a,i).catch(()=>null);if(l)for(const s of await A(e).retained(l).catch(()=>[]))try{a=await e.receiveSync(a,s)}catch(u){if(!(u instanceof e.PrismIdError)&&!(u instanceof DOMException)&&!(u instanceof SyntaxError))throw u}}return a}const ue=(e,a,i=!0)=>e.heardLog(a.prism,a.log,A(e),{own:i}).catch(()=>a.log),ve="prism/recovery-kit/1",Ae={threshold:1,guardians:[{paper:!0}]},it=(e,a)=>({kind:ve,prism:e.prism,share:a,records:[...e.log.values()]}),De="prism-guardian:",Le="prism-help:",R={offer:"prism/guardian-offer/1",share:"prism/guardian-share/1",kept:"prism/guardian-kept/1",help:"prism/guardian-help/1",release:"prism/guardian-release/1"},st=e=>({threshold:2,guardians:[{paper:!0},e]}),ct=5*6e4,Me=()=>Ne(crypto.getRandomValues(new Uint8Array(32))),Ce=(e,a)=>{const i=e.trim().startsWith(a)?e.trim().slice(a.length):"";return/^[\w-]{43}$/.test(i)||x("link","That is not the link they sent"),i};function W(e,a,i,l=()=>!0,s=ct){let u=()=>{},n=0;const h=()=>(clearTimeout(n),u());return{found:new Promise((y,b)=>{u=A(e).subscribe(a,v=>{const T=te(v);(T==null?void 0:T.kind)===i&&l(T)&&y(T)}),n=setTimeout(()=>b(new re("wait","The other device did not answer in time. Try again")),s)}).finally(h),stop:h}}function dt(e,{size:a,modules:i}){let l="";i.forEach((u,n)=>u.forEach((h,r)=>h&&(l+=`M${r+4} ${n+4}h1v1h-1z`))),e.setAttribute("viewBox",`0 0 ${a+8} ${a+8}`);const s=document.createElementNS("http://www.w3.org/2000/svg","path");s.setAttribute("d",l),e.replaceChildren(s)}const B=e=>new TextEncoder().encode(JSON.stringify(e)),te=e=>{try{return JSON.parse(new TextDecoder().decode(e))}catch{return null}},lt=e=>`${e.slice(0,15)}…${e.slice(-4)}`,pt=e=>e&&e[0].toUpperCase()+e.slice(1)+(/[.!?]$/.test(e)?"":"."),ut={browser:"Browser",native:"App",mobile:"Phone",embedded:"Device",recovery:"Recovery kit"},_=(e,a="")=>`<svg class="glyph ${a}" viewBox="0 0 24 24" aria-hidden="true" focusable="false">${e}</svg>`,[ht,vt,mt,gt,ft,wt,bt]=['<circle cx="12" cy="12" r="10"/><circle cx="12" cy="10" r="4"/><path d="M18 20a6 6 0 0 0-12 0"/>','<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>','<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>','<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>','<path d="m9 18 6-6-6-6"/>','<path d="M20 6 9 17l-5-5"/>','<path d="m15 18-6-6 6-6"/>'],[yt,kt,xt,Tt,St,Et,At]=['<path d="M20 16V7a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v9m16 0H4m16 0 1.28 2.55a1 1 0 0 1-.9 1.45H3.62a1 1 0 0 1-.9-1.45L4 16"/>','<path d="M5 12h14M12 5v14"/>','<path d="M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4M10 17l5-5-5-5M15 12H3"/>','<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"/>','<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="4"/><path d="m4.93 4.93 4.24 4.24m5.66 0 4.24-4.24m-4.24 9.9 4.24 4.24m-9.9-4.24-4.24 4.24"/>','<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>','<path d="M2.59 17.41A2 2 0 0 0 2 18.83V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.17a2 2 0 0 0 1.41-.59l.82-.81a6.5 6.5 0 1 0-4-4z"/><circle cx="16.5" cy="7.5" r=".5"/>'],Y=(e,a,i,l,s=!1)=>`<button id="account-${e}" class="row" type="button"${s?" hidden":""}>${_(a)}<span><b>${i}</b><small>${l}</small></span>${_(ft,"chevron")}</button>`,Dt=`
<button class="account-close" type="button" popovertarget="account-panel" popovertargetaction="hide" aria-label="Close"><svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false"><path d="M6 6l12 12M18 6 6 18" /></svg></button>
<h2 id="account-title" class="account-title">Prism ID</h2>
<p id="account-sub" class="account-sub"></p>
<div id="account-view-held" class="account-in" hidden>
  <div class="account-card">${_(ht,"account-avatar")}<span class="account-who"><code id="account-id"></code><small>${_(vt)}<span id="account-held"></span></small></span><button id="account-copy" class="account-icon" type="button" aria-label="Copy your Prism ID" title="Copy">${_(mt)}</button></div>
  <div id="account-kit" class="account-kit" hidden>${_(gt)}<span><b>Save your recovery kit</b><small>If you lose every device, it brings your ID back. Whoever holds it can take your ID, so keep it offline.</small><button id="account-kit-save" class="primary" type="button">Save recovery kit</button></span></div>
  <p class="account-group">Devices</p>
  ${Y("devices",yt,"Your devices","See where your ID is, or remove a device")}
  ${Y("link",kt,"Add a device","A phone, a computer or another Prism app")}
  ${Y("join",xt,"Use an ID you already have","Bring your Prism ID here from another device")}
  <p class="account-group">Recovery</p>
  ${Y("guard",Tt,"Add a guardian","Someone you trust, who helps you recover",!0)}
  ${Y("recover",St,"Recover with a kit","Lost your devices? Start here")}
  ${Y("guardian",Et,"Be someone's guardian","Keep a share of a friend's recovery")}
  ${Y("help",At,"Help someone recover","Release your share to a person you know",!0)}
</div>
<div id="account-view-offer" class="account-in" hidden>
  <p>On a phone, scan this code. On a computer or in another Prism app, open Prism ID, choose <b>Use an ID you already have</b> and paste the link. It works once, for five minutes.</p>
  <svg id="account-qr" class="account-qr" role="img" aria-label="QR code of the link"></svg>
  <p class="account-id"><code id="account-offer"></code><button id="account-offer-copy" class="text" type="button">Copy</button></p>
  <label id="account-confirm" hidden>Type the code the new device shows <input id="account-code" inputmode="numeric" autocomplete="one-time-code" maxlength="6" pattern="[0-9]{6}" /></label>
  <button id="account-accept" class="primary" type="button" hidden>Add it</button>
</div>
<div id="account-view-join" class="account-in" hidden>
  <p>On a device that has your Prism ID, open Prism ID, choose <b>Add a device</b> and paste its link here.</p>
  <input id="account-uri" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-label="Link from your other device" />
  <button id="account-join-go" class="primary" type="button">Use this ID</button>
  <p id="account-join-code" class="account-code" hidden></p>
</div>
<div id="account-view-recover" class="account-in" hidden>
  <p>Choose the recovery kit you saved. This browser becomes your Prism ID's device, every other device is removed, and you get a new kit to save.</p>
  <input id="account-kit-file" type="file" accept=".json,application/json" aria-label="Recovery kit" />
  <div id="account-ask" hidden>
    <p>This kit also needs your guardian. Send them this link; they open Prism ID in any Prism app, choose <b>Help someone recover</b> and paste it. Then read them this code: <b id="account-ask-code"></b></p>
    <p class="account-id"><code id="account-ask-link"></code><button id="account-ask-copy" class="text" type="button">Copy</button></p>
  </div>
</div>
<div id="account-view-guard" class="account-in" hidden>
  <p>Ask someone you trust to open Prism ID in any Prism app, choose <b>Be someone's guardian</b>, and send you the link it shows. Paste it here.</p>
  <input id="account-guard-uri" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-label="Link from your guardian" />
  <label id="account-guard-kit-label" hidden>Your recovery kit <input id="account-guard-kit" type="file" accept=".json,application/json" /></label>
  <button id="account-guard-go" class="primary" type="button">Add guardian</button>
</div>
<div id="account-view-guardian" class="account-in" hidden>
  <p>Send this link to the person. Keep this open until it says you are their guardian. If they ever lose every device, they will ask you to help.</p>
  <p class="account-id"><code id="account-guardian-link"></code><button id="account-guardian-copy" class="text" type="button">Copy</button></p>
</div>
<div id="account-view-help" class="account-in" hidden>
  <p>Paste the link the person sent you.</p>
  <input id="account-help-uri" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-label="Link from the person" />
  <button id="account-help-go" class="primary" type="button">Find their request</button>
  <div id="account-help-check" hidden>
    <p>Release your share only after you have talked to them, by voice or in person, and they read you this code: <b id="account-help-code"></b></p>
    <button id="account-help-release" class="primary" type="button">Release my share</button>
  </div>
</div>
<div id="account-view-devices" class="account-in" hidden>
  <ul id="account-device-list" class="account-devices"></ul>
</div>
<p id="account-error" class="account-error" role="alert" hidden></p>
<button id="account-back" class="row" type="button" hidden>${_(bt)}<span>Back</span></button>
`,Lt={held:["Prism ID","Every Prism app knows you by this ID. There is no password to remember and no account to make."],offer:["Add a device",""],join:["Use an ID you already have",""],recover:["Recover with a kit",""],devices:["Your devices","A device you remove can no longer act as you once it syncs."],guard:["Add a guardian","Your new kit then needs them too, so a lost or copied kit alone cannot bring your ID back."],guardian:["Be someone's guardian",""],help:["Help someone recover",""]};function Ht(e,a){const{SESSION_DAYS:i,store:l,accountChannel:s,loadSession:u}=a;J=(()=>{try{return localStorage.getItem("uor.studio.enablePrismSync")==="1"?a.PRISM_RELAY??null:null}catch{return null}})(),e.$("account-panel").innerHTML=Dt;const n=t=>e.$(`account-${t}`),h=e.$("account-panel");let r=null,y="held",b=null,v=null,T=[],L=!1,M=!1;const $=t=>{e.$("bar-status").textContent=t,setTimeout(()=>e.$("bar-status").textContent="",1600)},P=()=>{j(),e.dispatchEvent(new CustomEvent("accountchange",{detail:e.account,bubbles:!0,composed:!0}))};function j(){a.paint();for(const o of["held","offer","join","recover","devices","guard","guardian","help"])n(`view-${o}`).hidden=o!==y;const[t,c]=Lt[y];n("title").textContent=t,n("sub").textContent=c,n("sub").hidden=!c,n("kit").hidden=!b;for(const o of["link","devices","guardian"])n(o).hidden=!r;n("guard").hidden=!r||L,n("help").hidden=!r||!T.length,n("back").hidden=y==="held",n("id").textContent=r?lt(r.prism):"Making your Prism ID",n("id").title=(r==null?void 0:r.prism)??"",n("held").textContent=M?"Your ID and your work, sealed on your devices":"Held only on your devices"}const d=t=>{y=t,n("error").hidden=!0,j()},k=t=>{n("error").textContent=t,n("error").hidden=!1},f=async t=>{h.classList.add("busy"),e.$("account").classList.add("busy"),n("error").hidden=!0;try{const c=await X();try{await t(c)}catch(o){if(o instanceof c.PrismIdError||o instanceof re)k(pt(o.message));else throw o}}catch{k("That did not work. Try again.")}finally{h.classList.remove("busy"),e.$("account").classList.remove("busy")}},S=async(t,c,o)=>{r=c,await G(r,o),await ot(t,r)},C=async(t,{fresh:c=!1}={})=>{if(c||(r=await F(t,r)),await G(r),!c&&!await t.canSign(r.prism,await ue(t,r),r.device.id))return await Je(),await le(),r=null,b=null,me(t);const o=await crypto.subtle.generateKey({name:"ECDSA",namedCurve:"P-256"},!1,["sign","verify"]),p=Ne(await crypto.subtle.exportKey("raw",o.publicKey)),g=Date.now()+i*864e5,m=await t.signAction(r,Re,{sessionKey:p,expires:g},{now:Date.now(),audience:location.origin}),w={app:location.origin,envelope:m,records:[...r.log.values()]},E={...await We(w,{hear:!c}),delegation:w,privateKey:o.privateKey};await l("readwrite",K=>K.put(E,"current")),s.session=E,P()},N=async t=>{b=it(r,t),await Ze(b)};let q=null;async function me(t){var o;r??(r=await Xe()),b??(b=await Ve()),T=await ee(),r&&(L=await Qe()===((o=await t.resolvePrism(r.prism,r.log).catch(()=>null))==null?void 0:o.recovery));let c=!1;if(!r){const p=await t.createRecovery(await t.createPrism({deviceClass:"browser",protection:"software"}),Ae);r=p.session,await G(r),await N(p.shares[0]),c=!0,oe=!0}await u(),s.session&&await Ue(t),s.session||await C(t,{fresh:c}),j()}let oe=!1;async function Ue(t){oe||(oe=!0,r=await F(t,r),await G(r),!await t.canSign(r.prism,await ue(t,r),r.device.id)&&(await l("readwrite",c=>c.delete("current")).catch(()=>{}),s.session=null,P()))}const ie=()=>q??(q=X().then(me).catch(()=>{}).finally(()=>q=null));n("kit-save").addEventListener("click",async()=>{if(!b)return;const t=Object.assign(document.createElement("a"),{href:URL.createObjectURL(new Blob([JSON.stringify(b,null,1)],{type:"application/json"})),download:"prism-id-recovery-kit.json"});t.click(),setTimeout(()=>URL.revokeObjectURL(t.href),1e3),b=null,await le().catch(()=>{}),j(),$("Recovery kit saved")});const D=()=>{var t;(t=v==null?void 0:v.stop)==null||t.call(v),v=null;for(const c of["ask","help-check","confirm","accept","join-code"])n(c).hidden=!0;n("code").value=""};n("link").addEventListener("click",()=>f(async t=>{D(),r=await F(t,r);const{uri:c,pending:o}=await t.createLinkOffer(r,{now:Date.now()}),p=await t.rendezvousTopic(o.offer.secret);v={pending:o,topic:p,request:null},v.stop=A(t).subscribe(p,g=>{const m=te(g);(m==null?void 0:m.kind)!==t.KIND.request||!v||v.request||(v.request=m,n("confirm").hidden=n("accept").hidden=!1,n("code").focus())}),n("offer").textContent=c,n("offer").title=c,dt(n("qr"),t.linkQr(c)),d("offer")})),n("offer-copy").addEventListener("click",()=>Z(n("offer-copy"),n("offer").textContent)),n("accept").addEventListener("click",()=>f(async t=>{if(!(v!=null&&v.request))return;const c=await t.acceptLinkRequest(r,v.pending,v.request,{now:Date.now(),confirmCode:n("code").value.trim()});await A(t).publish(v.topic,B(c.response)),await S(t,c.session),D(),d("held"),h.hidePopover(),$("Device added")})),n("join-go").addEventListener("click",()=>f(async t=>{D();const c=t.parseLinkUri(n("uri").value.trim());c.expires<=Date.now()&&x("offer","That link has expired. Make a new one");const o=await t.createDevice({deviceClass:"browser",protection:"software"}),p=await t.rendezvousTopic(c.secret),g=new Promise((m,w)=>{v={topic:p},v.stop=A(t).subscribe(p,O=>{const E=te(O);(E==null?void 0:E.kind)===t.KIND.response&&t.completeLink(o,c,E).then(m,w)}),setTimeout(()=>w(new re("offer","The other device did not answer. Make a new link and try again")),Math.max(0,c.expires-Date.now()))});await A(t).publish(p,B(await t.requestLink(o,c))),n("join-code").textContent=`Type ${await t.linkCode(c.secret,o.record)} on your other device.`,n("join-code").hidden=!1,h.classList.remove("busy");try{const m=await g;await S(t,m,await Ee(t,await pe(),r,m))}finally{D()}n("uri").value="",b=null,await le(),await C(t),d("held"),$("This app uses your Prism ID")})),n("kit-file").addEventListener("change",()=>f(async t=>{var fe;const c=n("kit-file").files[0];n("kit-file").value="";let o;try{o=JSON.parse(await c.text())}catch{x("kit","That is not a recovery kit")}((o==null?void 0:o.kind)!==ve||!Array.isArray(o.records))&&x("kit","That is not a recovery kit");const p=await t.createDevice({deviceClass:"browser",protection:"software"}),g=[o.share];if(((fe=o.share)==null?void 0:fe.threshold)===2){D();const I=Me(),we=await t.rendezvousTopic(I),be=W(t,we,R.release,ye=>{var ke,xe;return((ke=ye.share)==null?void 0:ke.guardian)===p.id&&((xe=ye.share)==null?void 0:xe.recovery)===o.share.recovery});v={stop:be.stop},await A(t).publish(we,B({kind:R.help,prism:o.prism,recovery:o.share.recovery,device:p.record})),n("ask-link").textContent=Le+I,n("ask-code").textContent=await t.recoveryCode(o.prism,p.record),n("ask").hidden=!1,h.classList.remove("busy"),g.push((await be.found).share),D()}const m=await t.recoverPrism({prism:o.prism,records:o.records,shares:g,device:p,rotateRecovery:Ae}),w=await F(t,m.session),O=await ue(t,w,!1),E=()=>x("kit","That recovery kit was already used, and replaced by a newer one"),K=await t.resolvePrism(w.prism,O).catch(I=>(I==null?void 0:I.code)==="fork"?E():Promise.reject(I));(K.active.filter(I=>K.roles[I]==="recovery"&&I!==m.shares[0].recovery).length||!await t.canSign(w.prism,O,w.device.id))&&E(),await S(t,w,await Ee(t,await pe(),r,w)),await N(m.shares[0]),await l("readwrite",I=>I.delete("current")).catch(()=>{}),s.session=null,await C(t),d("held"),$("Prism ID recovered")}));const ge=async t=>{const c=await t.resolvePrism(r.prism,r.log);n("device-list").replaceChildren(...c.active.map(o=>{const p=document.createElement("li"),g=c.devices[o],m=document.createElement("span"),w=Object.assign(document.createElement("code"),{textContent:o.slice(7,15),title:o});if(m.append(`${ut[g.class]??"Device"} `,w,o===r.device.id?" (this one)":""),p.append(m),o!==r.device.id&&c.roles[o]!=="recovery"){const O=Object.assign(document.createElement("button"),{type:"button",className:"text",textContent:"Remove"});O.addEventListener("click",()=>f(async E=>{await S(E,await E.revokeDevice(await F(E,r),o)),await ge(E)})),p.append(O)}return p}))};n("devices").addEventListener("click",()=>f(async t=>{r=await F(t,r),await G(r),await ge(t),d("devices")})),n("join").addEventListener("click",()=>(d("join"),n("uri").focus())),n("recover").addEventListener("click",()=>d("recover")),n("ask-copy").addEventListener("click",()=>Z(n("ask-copy"),n("ask-link").textContent)),n("guard").addEventListener("click",()=>{n("guard-kit-label").hidden=!!b,d("guard"),n("guard-uri").focus()}),n("guard-go").addEventListener("click",()=>f(async t=>{var K;D();const c=Ce(n("guard-uri").value,De);let o=b;if(!o){const z=n("guard-kit").files[0];z||x("kit","Choose your recovery kit too");try{o=JSON.parse(await z.text())}catch{x("kit","That is not a recovery kit")}}((o==null?void 0:o.kind)!==ve||o.prism!==r.prism||((K=o.share)==null?void 0:K.threshold)!==1)&&x("kit","That is not this id's recovery kit");const p=await t.rendezvousTopic(c),g=W(t,p,R.offer);v={stop:g.stop};const m=(await g.found).device;t.checkDeviceRecord(m),r=await F(t,r);const w=await t.replaceRecovery(r,[o.share],st(m)),O=w.shares.find(z=>z.guardian!=="paper"),E=W(t,p,R.kept,z=>z.recovery===w.recovery);v={stop:E.stop},await A(t).publish(p,B({kind:R.share,share:O})),await E.found,D(),await S(t,w.session),await et(w.recovery),L=!0,await N(w.shares.find(z=>z.guardian==="paper")),n("guard-uri").value="",d("held"),$("Guardian added. Save your new recovery kit")})),n("guardian").addEventListener("click",()=>f(async t=>{D();const c=Me(),o=await t.rendezvousTopic(c),p=W(t,o,R.share,m=>{var w;return((w=m.share)==null?void 0:w.kind)===t.KIND.recoveryShare&&m.share.guardian===r.device.id});v={stop:p.stop},await A(t).publish(o,B({kind:R.offer,device:r.device.record})),n("guardian-link").textContent=De+c,d("guardian"),h.classList.remove("busy");const{share:g}=await p.found;T=[...(await ee()).filter(m=>m.prism!==g.prism),g],await Se(T),await A(t).publish(o,B({kind:R.kept,recovery:g.recovery})),D(),d("held"),$("You are their guardian now")})),n("guardian-copy").addEventListener("click",()=>Z(n("guardian-copy"),n("guardian-link").textContent));let U=null;n("help").addEventListener("click",()=>{U=null,d("help"),n("help-uri").focus()}),n("help-go").addEventListener("click",()=>f(async t=>{D();const c=await t.rendezvousTopic(Ce(n("help-uri").value,Le)),o=W(t,c,R.help,()=>!0,15e3);v={stop:o.stop};const p=await o.found;t.checkDeviceRecord(p.device),T=await ee();const g=T.find(m=>m.prism===p.prism&&m.recovery===p.recovery);g||x("share","You hold no share for that request: it was released already, or it is for someone else"),U={topic:c,share:g,device:p.device},n("help-code").textContent=await t.recoveryCode(p.prism,p.device),n("help-check").hidden=!1})),n("help-release").addEventListener("click",()=>f(async t=>{if(!U)return;const c=await t.releaseShare(r.device,U.share,U.device);T=(await ee()).filter(o=>!(o.prism===U.share.prism&&o.recovery===U.share.recovery)),await Se(T),await A(t).publish(U.topic,B({kind:R.release,share:c})),U=null,n("help-uri").value="",D(),d("held"),$("Share released")})),n("back").addEventListener("click",()=>{D(),d("held")});const Z=async(t,c)=>{const o=t.innerHTML,p=await navigator.clipboard.writeText(c).then(()=>"Copied",()=>"Select it");t.classList.contains("account-icon")?(t.innerHTML=_(wt),$(p)):t.textContent=p,setTimeout(()=>t.innerHTML=o,1600)};n("copy").addEventListener("click",()=>Z(n("copy"),(r==null?void 0:r.prism)??""));const se=()=>(j(),ie());h.addEventListener("beforetoggle",t=>{t.newState==="open"&&(D(),y="held",se())});const ze=async({replace:t=!1}={})=>{const c=await X();await ie(),r||x("unsupported","There is no Prism ID here yet");const{key:o,record:p}=await tt(c,r,t?null:await pe());return p&&await G(r,p),M=!0,j(),o},Be=async t=>{const c=await X();await ie(),r||x("unsupported","There is no Prism ID here yet");const o=await nt(c,r,location.origin),p=A(c).subscribe(o,g=>c.openPrivate(r,te(g)).then(t,()=>{}));return{send:async g=>A(c).publish(o,B((await c.sealPrivate(r,g)).sealed)),stop:p}};return se(),{reach:se,workspace:ze,channel:Be}}const $t=`
    <p id="theme-title" class="theme-title">Theme</p>
    <div class="modes" role="group" aria-labelledby="theme-title">
      <button class="mode" type="button" aria-pressed="false" data-mode="immersive"><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><rect x="2" y="3" width="12" height="10" rx="2" /><circle cx="5.75" cy="6.5" r="1" /><path d="m2.5 11.5 3.25-3 2.5 2 2-1.75 3.25 2.75" /></svg>Immersive</button>
      <button class="mode" type="button" aria-pressed="false" data-mode="dark"><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><path d="M13.5 9.6A5.6 5.6 0 1 1 6.4 2.5a4.5 4.5 0 0 0 7.1 7.1z" /></svg>Dark</button>
      <button class="mode" type="button" aria-pressed="false" data-mode="light"><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><circle cx="8" cy="8" r="2.75" /><path d="M8 1.5v1.25M8 13.25v1.25M1.5 8h1.25M13.25 8h1.25M3.4 3.4l.9.9M11.7 11.7l.9.9M3.4 12.6l.9-.9M11.7 4.3l.9-.9" /></svg>Light</button>
    </div>
    <label id="find" class="find" hidden><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false"><circle cx="7" cy="7" r="4.5" /><path d="m10.5 10.5 3 3" /></svg><input id="find-input" type="search" placeholder="Search Unsplash" aria-label="Search Unsplash for a background" aria-controls="photos" autocomplete="off" autocapitalize="none" spellcheck="false" enterkeyhint="search" /><span id="find-busy" class="find-busy" aria-hidden="true"></span></label>
    <div id="photos" class="photos" role="group" aria-label="Immersive background" aria-busy="false"></div>
    <p id="photos-note" class="photos-note" role="status" hidden></p>
    <button id="photos-more" class="photos-more" type="button" hidden>More photos</button>
    <p class="credit">Photo by <a id="credit-name" target="_blank" rel="noopener noreferrer"></a> on <a href="https://unsplash.com/?${Ie}" target="_blank" rel="noopener noreferrer">Unsplash</a></p>
`;export{re as IdentityError,$t as THEME_PANEL,Ht as accounts,nt as appTopic,Ee as carryWorkspace,he as current,Xe as loadDevice,tt as openWorkspace,Ct as paint,It as panel,X as prismId,ce as sheet,We as verifySession};
