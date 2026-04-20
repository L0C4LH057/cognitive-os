# Design System Document: Beautiful Dark Intelligence

## 1. Overview & Creative North Star
The Creative North Star for this design system is **"The Obsidian Oracle."** 

This system is not a utility tool; it is a premium cognitive partner. It moves away from the "flat dashboard" aesthetic toward a multi-dimensional, celestial environment. We achieve this through "Atmospheric Depth"—a technique where information isn't just displayed, it's discovered within a deep, obsidian space. 

By utilizing high-contrast typography scales (large editorial headlines vs. microscopic data) and intentional asymmetry, we create a layout that feels curated and authoritative. The interface should feel like a high-end telescope lens: sharp, focused, and revealing clarity within the vastness of the dark.

---

## 2. Colors: The Depth of the Abyss

The palette is anchored in deep, dark tonalities to reduce cognitive load, punctuated by the "SACRED" domain colors which act as semantic anchors.

### Base Pallette (Material-Derived)
- **Surface/Backgrounds**: 
  - `surface-dim`: #080810 (The Abyss - base layer)
  - `surface`: #0d0d16 (Primary application layer)
  - `surface-bright`: #2b2b38 (Elevated contextual layer)
- **Accents & Signals**:
  - `primary`: #aba3ff (The "Cognitive Glow")
  - `secondary`: #5aa7fc (Deep Insight)
  - `tertiary`: #ff89ac (Emotional/Human connection)

### The SACRED Domains (Semantic Palette)
These colors are used exclusively for domain identification. They should never be used for generic UI elements.
- **Goals**: #7F77DD (Soft Violet)
- **Finance**: #1D9E75 (Deep Emerald)
- **Projects**: #D85A30 (Burnt Sienna)
- **People**: #D4537E (Muted Rose)
- **Personal**: #EF9F27 (Amber)
- **Knowledge**: #378ADD (Celestial Blue)

### The "No-Line" Rule
Standard 1px borders are strictly prohibited for structural sectioning. Boundaries must be defined by:
1. **Background Shifts**: Placing a `surface-container-low` card on a `surface-dim` background.
2. **Hairline Luminescence**: Cards use a 0.5px white border at 10-20% opacity (`outline-variant`) to simulate light catching the edge of a glass pane.

### The Glass & Gradient Rule
To provide "soul" to the digital intelligence, use **Glassmorphism**:
- Floating elements must use `rgba(255, 255, 255, 0.04)` with a `backdrop-blur` of 12px to 20px.
- Hero backgrounds should utilize a subtle radial gradient: `radial-gradient(circle at top left, #12121f, #080810)`.

---

## 3. Typography: Editorial Authority

We use a dual-font strategy to balance human warmth with technical precision.

- **The Voice (Plus Jakarta Sans)**: Used for `display` and `headline` roles. These should be large, expressive, and carry the "calm intelligence" of the system. Use negative letter-spacing (-0.02em) on display sizes to create a bespoke, high-end feel.
- **The Data (Inter)**: Used for `title`, `body`, and `label`. For dense data (stats/nodes), use `label-sm` (11px) or `label-md` (12-13px) with increased letter-spacing (+0.05em) to maintain legibility in dark environments.

**Hierarchy Strategy**: 
Insights are presented in `display-sm` or `headline-lg` to create an "Editorial Moment." Supporting data is kept small and monochromatic, ensuring the user's eye is led by importance, not just volume of content.

---

## 4. Elevation & Depth: Tonal Layering

Traditional drop shadows are replaced by **Ambient Depth**.

- **The Layering Principle**:
  - `surface-container-lowest`: Background abyss.
  - `surface-container-low`: Main workspace.
  - `surface-container-highest`: Active focus cards or modals.
- **Ambient Shadows**: When a floating effect is required, use a large, diffused shadow: `0 20px 40px rgba(0, 0, 0, 0.4)`. The shadow should feel like a soft occlusion of light, not a hard "drop."
- **Ghost Borders**: As per the aesthetic request, cards feature a 0.5px border. This is not a structural divider but a "light-trap." 
  - *CSS Reference*: `border: 0.5px solid rgba(255, 255, 255, 0.15);`

---

## 5. Components: The Cognitive Elements

### Domain Badges
Small, pill-shaped markers (`rounded-full`) using the SACRED domain colors. The background should be a 15% opacity tint of the domain color with a 100% opacity dot for status.

### Insight Cards
- **Surface**: `rgba(255,255,255,0.04)` 
- **Backdrop**: 12px blur.
- **Edge**: 0.5px white border (`outline-variant` @ 20%).
- **Rule**: No dividers. Use 24px vertical spacing (`xl`) to separate the headline from the body.

### Node Chips
Interactive data points. They feature a `secondary` glow when hovered. Use `label-md` for internal text. For connections, use **Tunnel Connections**: `rgba(200,200,255,0.2)` dashed lines that animate subtly to show data flow.

### Brain Stats Bar
A horizontal visualization tool. Use `surface-container-high` for the track and a gradient of `primary` to `secondary` for the fill. This represents the "intelligence" currently being processed.

---

## 6. Do’s and Don’ts

### Do:
- **Embrace Negative Space**: Treat the dark background as "breathing room," not empty space.
- **Use Micro-Interactions**: Elements should fade in or slide subtly (200ms ease-out) to maintain the "calm" tone.
- **Prioritize Legibility**: In dark mode, white text on obsidian backgrounds can "bleed." Ensure `body-md` text is never pure white; use `on-surface-variant` (#acaab5).

### Don’t:
- **Don't Use Solid Dividers**: Never use a 1px solid line to separate content. Use a background tone shift.
- **Don't Use Saturated Gradients**: Avoid aggressive, multi-color gradients. Stick to tonal shifts within the same hue (e.g., `primary` to `primary-container`).
- **Don't Over-Glow**: Neon accents are for "intelligence pulses," not for every button. Keep the "glowing" effects reserved for active connections or critical insights.

---
**Director's Note**: 
Always remember that we are designing for "intelligence." Every pixel must feel intentional. If an element doesn't serve to clarify or deepen the user's understanding of their own data, remove it. Keep it obsidian, keep it sharp, keep it sacred.