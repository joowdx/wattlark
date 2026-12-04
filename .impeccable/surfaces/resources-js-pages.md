---
version: 1
slug: "resources-js-pages"
primary_target: "resources/js/pages"
related_targets: []
---

# Owner screens (spec 006 US2)

Scope: every owner screen of the Inertia + React app (status, plugs and scan, machines, accounts,
shops, events, system, setup, sign-in, errors). Mode: Operate. Phone at the counter first,
desktop in the back office. Task: see every machine is recording, or why not; set up a shop to a
recording plug without help; read and trust the record.

## Direction contract

THESIS: Every statement about a machine sits beside the reading that proves it. Refuses the
category default: a coloured badge grid on a dashboard shell with a sidebar of icons.

OWN-WORLD: One neutral scale, near-white #FAFAF9 to near-black #0B0B0C, and one accent (cobalt
#2F4BD8) rationed to the primary action, focus and the live pulse. Abnormal is not a colour: a
machine in a gap inverts to an ink plate with white type. Geist at 400 and 600, sentence case,
tabular figures for every number; hairline rules, ghost buttons with a 1px border, one filled
accent button per screen. Danger red only for destructive confirms and a broken change history.

STORY: The owner opens Status and reads the room: each machine says Recording, Gap or Relay off
in words, proven by its live watts and a 60-second strip of hairline bars where a blank is a
missed second. A gap says why in plain words and since when. Everything else (setup, plugs,
events, system) is a claim-and-proof list in the same grammar.

FIRST VIEWPORT: Phone 360 x 800, Status. Top: shop name and shop time, a one-line room summary
("7 recording, 1 gap"). Below: machines as full-width rows in floor order, each with name,
state word, watts large in tabular figures, V and A small, age of reading, and the strip. A gap
row is inverted ink with its cause. Bottom bar: Status, Events, Setup, System. No primary button
on Status.

FORM: Monochrome product (declined challenger adopted by the owner, kept line: accent rationed
to the one action that matters); ordered list position: challenger; seed key 1f0776c4.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

## Unresolved

- Mock-ups first (T064), owner approval (T065) before any page is built.
