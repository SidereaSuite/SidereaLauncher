// The paths of the symbols (docs/design.md, Symbole): stroke icons on a 16 grid, never filled. Icon.vue draws them; they live here so a
// test can hold their shape.

export const ICONS = {
  refresh: ["M13.5 8a5.5 5.5 0 1 1-1.6-3.9M13.5 2.5v2.4h-2.4"],
  settings: [
    // A gear: eight teeth (flat top, two flanks) joined by arcs of the root circle, and the hole of the axle.
    "M6.8 3.1L7 1.5L9 1.5L9.2 3.1A5 5 0 0 1 10.6 3.7L11.9 2.7L13.3 4.1L12.3 5.4A5 5 0 0 1 12.9 6.8L14.5 7L14.5 9L12.9 9.2A5 5 0 0 1 12.3 10.6L13.3 11.9L11.9 13.3L10.6 12.3A5 5 0 0 1 9.2 12.9L9 14.5L7 14.5L6.8 12.9A5 5 0 0 1 5.4 12.3L4.1 13.3L2.7 11.9L3.7 10.6A5 5 0 0 1 3.1 9.2L1.5 9L1.5 7L3.1 6.8A5 5 0 0 1 3.7 5.4L2.7 4.1L4.1 2.7L5.4 3.7A5 5 0 0 1 6.8 3.1z",
    "M10.1 8A2.1 2.1 0 1 1 5.9 8A2.1 2.1 0 1 1 10.1 8z",
  ],
  download: ["M8 2.5v8M4.5 7.5L8 11l3.5-3.5M3 13.5h10"],
  check: ["M3 8.5l3.2 3.2L13 4.8"],
  notInstalled: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z"],
  warning: ["M8 2.5l6 10.5H2z", "M8 6.8v3M8 11.6v.1"],
  phone: ["M5.3 1.5h5.4a.8.8 0 0 1 .8.8v11.4a.8.8 0 0 1-.8.8H5.3a.8.8 0 0 1-.8-.8V2.3a.8.8 0 0 1 .8-.8z", "M7.2 12.3h1.6"],
  package: ["M8 1.8l5.5 2.7v7L8 14.2l-5.5-2.7v-7z", "M2.5 4.5L8 7.2l5.5-2.7M8 7.2v7"],
  block: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z", "M4.1 11.9l7.8-7.8"],
  clock: ["M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z", "M8 5v3.2l2.1 1.3"],
  working: ["M8 2.5a5.5 5.5 0 1 0 5.5 5.5"],
} as const;

export type IconName = keyof typeof ICONS;
