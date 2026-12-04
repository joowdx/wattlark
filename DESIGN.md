---
name: Wattlark
description: Owner screens for a laundromat's tamper-evident power record; monochrome, one cobalt voice.
colors:
  background: "#fafaf9"
  foreground: "#0b0b0c"
  popover: "#ffffff"
  primary: "#2f4bd8"
  primary-foreground: "#ffffff"
  muted: "#f5f5f4"
  muted-foreground: "#57534e"
  border: "#e7e5e4"
  input: "#d6d3d1"
  ring: "#2f4bd8"
  destructive: "#b42318"
  destructive-foreground: "#ffffff"
  plate: "#0b0b0c"
  plate-foreground: "#fafaf9"
  plate-muted: "#d6d3d1"
  rule: "#0b0b0c"
  live: "#2f4bd8"
  background-dark: "#0b0b0c"
  foreground-dark: "#fafaf9"
  popover-dark: "#1c1917"
  muted-dark: "#1c1917"
  muted-foreground-dark: "#a8a29e"
  border-dark: "#292524"
  input-dark: "#44403c"
  ring-dark: "#6b83f0"
  destructive-dark: "#f97066"
  destructive-foreground-dark: "#0b0b0c"
  plate-dark: "#fafaf9"
  plate-foreground-dark: "#0b0b0c"
  plate-muted-dark: "#57534e"
  rule-dark: "#fafaf9"
  live-dark: "#6b83f0"
typography:
  display:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "36px"
    fontWeight: 600
    lineHeight: 1.05
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  headline:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "-0.01em"
    fontFeature: "tnum"
  reading:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  reading-desktop:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "32px"
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  title:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    lineHeight: 1.4
    fontFeature: "tnum"
  title-desktop:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 600
    lineHeight: 1.4
    fontFeature: "tnum"
  body:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.4
    fontFeature: "tnum"
  meta:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.4
    fontFeature: "tnum"
  label:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.4
  input:
    fontFamily: "Geist, ui-sans-serif, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.4
rounded:
  sm: "2px"
  md: "4px"
  lg: "6px"
  full: "9999px"
spacing:
  hair: "2px"
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
  2xl: "32px"
  3xl: "48px"
  touch: "44px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-foreground}"
    typography: "{typography.title}"
    rounded: "{rounded.lg}"
    height: "44px"
    width: "100%"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.foreground}"
    typography: "{typography.body}"
    rounded: "{rounded.lg}"
    padding: "0 14px"
    height: "44px"
  button-ghost-strong:
    backgroundColor: "transparent"
    textColor: "{colors.foreground}"
    typography: "{typography.body}"
    rounded: "{rounded.lg}"
    padding: "0 16px"
    height: "44px"
  input-field:
    backgroundColor: "{colors.popover}"
    textColor: "{colors.foreground}"
    typography: "{typography.input}"
    rounded: "{rounded.lg}"
    padding: "0 12px"
    height: "48px"
  select-field:
    backgroundColor: "{colors.popover}"
    textColor: "{colors.foreground}"
    typography: "{typography.input}"
    rounded: "{rounded.lg}"
    padding: "0 10px"
    height: "44px"
  machine-row:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    padding: "10px 16px"
  gap-plate:
    backgroundColor: "{colors.plate}"
    textColor: "{colors.plate-foreground}"
    padding: "10px 16px"
  nav-bottom-item:
    backgroundColor: "{colors.background}"
    textColor: "{colors.muted-foreground}"
    typography: "{typography.label}"
    padding: "10px 0 12px"
    height: "44px"
  nav-bottom-item-active:
    textColor: "{colors.foreground}"
  live-dot:
    backgroundColor: "{colors.live}"
    rounded: "{rounded.full}"
    size: "8px"
---

# Design System: Wattlark

## Overview

**Creative North Star: "The Meter Ledger"**

Every statement about a machine sits beside the reading that proves it. The screens are a ledger of claims and proofs set in one neutral ink on near-white paper: a state word, the live watts in large tabular figures, the small volts and amps, the age of the reading, and a 60-second strip of hairline bars where a blank is a missed second. Nothing is decorated; hierarchy comes from weight, size and rules.

Colour is almost absent on purpose. A single cobalt is rationed to the one action that matters on a screen, to keyboard focus and to the live pulse. Abnormal is not a colour: a machine in a gap inverts to an ink plate with light type and says why in plain words. Red exists only for destructive confirmations and a broken change history.

The phone at the counter comes first (360px, full-width rows, a bottom bar of four). The desktop in the back office gets more room, not more features: a top bar, a wider grid of the same rows and a real table for events. Light and dark follow the system setting; there is no in-app switch. Everything ships from the server: Geist is self-hosted, and no font, image or script is fetched from outside the shop network.

The system refuses the category default: a coloured badge grid on a dashboard shell with a sidebar of icons.

**Key Characteristics:**
- One neutral scale (#fafaf9 to #0b0b0c) and one cobalt accent.
- State in words, never in colour chips; a gap is an inverted plate.
- Geist at 400 and 600 only, sentence case, tabular figures everywhere.
- Hairline rules between rows, a strong ink rule under page headers and above the bottom bar.
- Flat: no shadows, no cards, no gradients.
- 44px minimum touch target on every control.

## Colors

A stone-tinted monochrome with a single cobalt voice and a reserved red.

### Primary
- **Cobalt** (`primary`, `ring`, `live`): the one filled action per screen (Add machine, Scan the network, Sign in), the 2px focus outline, the live pulse dot, link hover and text selection. In dark mode focus and the live dot step up to **Light Cobalt** (`ring-dark`, `live-dark`) to keep 3:1 against the near-black background; the filled button keeps the base cobalt with white text.

### Tertiary
- **Record Red** (`destructive`; `destructive-dark` in dark): only on the confirm step of an irreversible action and on a broken change-history result. A wrong password, a plug error or a gap is not red.

### Neutral
- **Paper** (`background`): the page in light mode, and the surface of every row. Dark mode inverts it to **Ink** (`background-dark`).
- **Ink** (`foreground`, `rule`): body text, headings, strip bars, the strong 1px rule under headers and above the bottom bar, the active-tab bar, and the border of a ghost button that needs the owner.
- **Stone Grey** (`muted-foreground`): meta text, units (W), volts and amps, reading age, inactive nav items, field labels in filters.
- **Hairline** (`border`): the 1px rule between rows and the baseline of the 60-second strip.
- **Field Stone** (`input`): the 1px border of quiet ghost buttons (Edit) and of selects.
- **White** (`popover`): the fill of inputs and selects, and popovers. In dark this is `popover-dark`.
- **Wash** (`muted`): the surface of a list row that needs the owner's action (a machine with no plug).
- **The Plate** (`plate`, `plate-foreground`, `plate-muted`): the inverted surface of a gap. Ink plate with paper type and a stone secondary line in light; in dark it flips to a paper plate with ink type, so a gap is always the one inverted thing on the screen.

### Named Rules
**The One Cobalt Rule.** At most one filled cobalt button per screen. Status has none. Everything else is a ghost button.

**The Abnormal Is Not A Colour Rule.** A machine, event or table row in a gap inverts to the plate and states its cause in words. Never signal state with green, amber or red chips.

**The Reserved Red Rule.** Red appears only on a destructive confirm and a broken change history. Validation errors are ink: a heavier border and an ink sentence.

## Typography

**Display Font:** Geist (self-hosted variable woff2, with ui-sans-serif, system-ui fallback)
**Body Font:** Geist
**Label/Mono Font:** none distinct; figures use Geist's tabular numerals.

**Character:** One grotesque at two weights. Size and 600 weight carry hierarchy; there is no italic, no uppercase label style and no letter-spaced small caps.

### Hierarchy
- **Display** (600, 36px, 1.05, -0.02em): desktop page title (shop name on Status, Events). Sign-in title uses the same treatment at 32px.
- **Headline** (600, 24px, -0.01em): phone page title (Machines, Plugs, Events). The Status phone header carries the shop name at 20px.
- **Reading** (600, 28px phone / 32px desktop, 1.1, -0.02em): the live watts. The unit sits beside it in Meta, Stone Grey.
- **Title** (600, 15px phone / 17px desktop): machine and plug names, section headings, event titles ("Gap · Dryer 2").
- **Body** (400, 15px, 1.4): plain-word causes and descriptions.
- **Meta** (400, 13px): state words, volts and amps, reading age, IPs and MACs, field labels, table headers (600), date group headings (600, Stone Grey).
- **Label** (400, 12px; 600 when active): bottom-bar item names only.
- **Input** (400, 16px on phone, 15px allowed on desktop): text in inputs and selects; 16px stops phone browsers zooming on focus.

### Named Rules
**The Tabular Rule.** Every number is set in tabular figures (`font-variant-numeric: tabular-nums` on body), so watts, times and counts never jitter as they update.

**The Two Weights Rule.** Geist 400 and 600 only. Emphasis is weight, never colour.

## Layout

Phone first at 360px with no horizontal scroll. Content runs full width with a 16px side gutter; rows are full-bleed bands separated by hairlines, not cards. The page header sits on an ink rule; the bottom bar (fixed, four equal columns) sits on another, and main content reserves 72px below for it.

Machine rows on phone pad 10px 16px; setup list rows 12px 16px; event rows 12px 16px. Inside a row, name and reading align on a shared baseline with a 12px gap; the meta line follows 2px below and the strip 6px below that. Section headings pad 16-18px top, 6px bottom.

Desktop caps content at 1240px with a 32px gutter, 32px top and 48px bottom padding. Status lays rows in an auto-fit grid of columns at least 520px wide with a 40px column gap; desktop rows pad 16px 0 (the gap plate pads 16px on all sides so its inverted edge has room). Events becomes a table, scrolling horizontally inside its own container below 860px rather than the page.

Spacing steps observed: 2, 4, 8, 12, 16, 24, 32, 48px, with 10px and 14px used for compact row and control padding.

## Elevation & Depth

Flat. There are no shadows, no cards and no layered surfaces; depth is conveyed only by rules (hairline between rows, ink under headers) and by the one inversion, the gap plate. The only box-shadow in the system is the live pulse ring, which is motion, not elevation, and the inset 2px bars that mark the active tab.

### Named Rules
**The Rule Not Card Rule.** Group with rules and whitespace. Never wrap a row in a bordered or shadowed card.

## Shapes

Corners are square on every band, row, plate and table. Only interactive controls round, gently (6px, `rounded.lg`, the `--radius` base). The live dot is the one circle. Borders are 1px; the only 2px strokes are the active-tab bar, the focus outline and an invalid field.

## Components

### Buttons
Quiet and outlined, with one exception per screen.
- **Shape:** gently rounded (6px), at least 44px tall (48px on sign-in), Geist 15px.
- **Primary:** cobalt fill, white 600 text, no border. On phone it spans the full width of its block. One per screen at most; none on Status.
- **Ghost:** transparent with a 1px Field Stone border, ink 400 text, 0 14px padding, at least 64px wide in list rows (Edit).
- **Ghost, strong:** the same with a 1px ink border, for the action that resolves something needing the owner (Assign, Assign to a machine, Older events).
- **Focus:** 2px cobalt outline, 2px offset. **Hover:** links shift to cobalt; buttons keep their fill.
- **Destructive:** only inside a confirm step, filled with Record Red.

### Inputs / Fields
- **Style:** white fill, 1px Field Stone border, 6px radius, 0 12px padding (selects 0 10px), 48px tall for text inputs, 44px for selects. Label above in Meta (600 on forms, 400 Stone Grey on filters), 4-6px gap.
- **Focus:** 2px cobalt outline, 2px offset; cobalt caret.
- **Error:** 2px ink border, `aria-invalid`, and an ink sentence below in Meta saying what to do. Not red.

### Navigation
- **Phone bottom bar:** fixed, four equal items (Status, Events, Setup, System), paper background on a 1px ink top rule. Each item stacks a 20px outline SVG (1.6 stroke, currentColor) over a 12px label, 10px 0 12px padding, 44px minimum. Inactive items are Stone Grey; the active item is ink, 600, with a 2px ink bar along its top edge.
- **Desktop top bar:** the Wattlark wordmark (600), then Status, Events, Setup, System as text links 24px apart, each 44px tall; the active link is ink 600 with a 2px ink bar along its bottom edge, inactive links Stone Grey. Shop name, shop time and zone sit at the far right in Meta.
- **Setup sub-nav:** inside the Setup header, a row of text tabs (Machines, Plugs, Accounts, Shop), 15px, 20px apart, 44px tall, same active treatment as the desktop bar. The header above carries shop name and shop time.

### Machine Row (signature)
The claim and its proof on one band. Name (Title) over its state word (Meta: "Recording"); the watts (Reading) and unit on the right, baseline-aligned. Below: volts · amps on the left, reading age on the right, Meta Stone Grey. Below that, the 60-second strip: 60 equal columns, bars bottom-aligned and scaled to power, in ink, 2px apart and 18px tall on phone (3px and 28px on desktop), on a 1px hairline baseline. A missed second is a zero-height column, so a blank is visible as a gap in the ink. The strip is `aria-hidden`; its meaning is stated in words in the row and in a note under the list.

### Gap Plate (signature)
The same row, inverted to the plate. Name, then the state word "Gap" in 600; where the watts would be, "No reading" in plate-muted. The cause in plain words with the start time and running length ("Since 14:02:11, 5 min 21 s") in plate-muted Meta. The strip continues in paper-coloured bars on a Stone Grey baseline, so the moment the readings stopped is visible. In the events list and table the open gap uses the same plate.

### Live Indicator
An 8px cobalt dot beside the room summary ("7 recording, 1 gap", the count in 600), inside a `role="status"` region. It pulses once a second: a ring grows from 0 to 7px while fading from 45% cobalt to transparent, easing `cubic-bezier(.16,1,.3,1)`. Under `prefers-reduced-motion: reduce` the dot is still.

### Events List and Table
- **Phone:** rows grouped under date headings (Meta 600, Stone Grey: "Today, Thursday 4 December"). Each row: "Kind · Machine" in 600 left, time or range right; the plain cause in Body; the detail in Meta. Paging is a strong ghost button ("Older events") beside a "7 of 64 events" count.
- **Desktop:** a full-width table with columns When, Machine, Event, Cause and detail, Length (right-aligned). Headers in Meta 600 Stone Grey; rows separated by hairlines; an open gap is a plate row. Filters (Machine, Kind, Day) are labelled selects above, right of the page title.

### Setup Lists (Machines, Plugs)
Rows of name (Title) with the kind in Stone Grey, the plug model · IP · MAC on one truncating Meta line, and the state in words; a ghost Edit button on the right. A row that needs the owner uses the Wash surface, a 600 cause line ("Not recording: no plug assigned") and a strong ghost button. Plugs groups "Needs you" first, closed by an ink rule, then "Assigned" with a right-aligned state word ("Answering"; "Not answering" in 600).

## Do's and Don'ts

### Do:
- **Do** put the proof beside every claim: a state word always sits with its reading, age or cause.
- **Do** keep every control at least 44px tall (`spacing.touch`), including nav items and inline buttons.
- **Do** set every number in tabular figures and keep units in Stone Grey Meta beside the value.
- **Do** show times in the shop's time zone and name the zone (e.g. "14:07:32 Asia/Manila").
- **Do** use the theme tokens (`bg-plate`, `text-plate-foreground`, `border-rule`, `bg-live`) so light and dark both follow the system setting.
- **Do** load Geist only from resources/fonts via the bundled @font-face; every asset ships with the server.
- **Do** stop the live pulse under `prefers-reduced-motion: reduce`.

### Don't:
- **Don't** use more than one filled cobalt button on a screen, and none on Status.
- **Don't** colour a state: no green "OK", amber "warning" or red badges. A gap is the plate.
- **Don't** use red for validation, gaps or plug errors.
- **Don't** wrap rows in cards, add drop shadows or use gradients.
- **Don't** add weights other than 400 and 600, uppercase labels or letter-spaced eyebrows above headings.
- **Don't** link a web font, CDN, icon font or remote image; icons are inline outline SVG.
- **Don't** use a sidebar of icons; navigation is the four-item bottom bar on phone and the top bar on desktop.
