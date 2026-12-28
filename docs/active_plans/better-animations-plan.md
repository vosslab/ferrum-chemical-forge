# Stronger bond break and join animations

The glycolysis clips need a break that reads as a sudden release and a join that reads as a
distinct event. The original break accent shrinks around lettering. Simply enlarging that spark
would leave the nearby bonds and labels competing with it. The revised treatment coordinates the
timing, fragment motion, effect, and molecule placement around the changing bond.

## User direction

- Exaggerate the visual impact and motion. Keep the intensity control on its existing scale.
- Review the animation references, revise the plan, and implement the improvement.
- Judge the result from the chemistry and the animation. Use checks grounded in the behavior
  the viewer or author relies on.

## Animation references

Page numbers refer to the local PDF page indices.

- Frank Thomas and Ollie Johnston, *The Illusion of Life: Disney Animation*, pp. 66-67.
  Exaggeration makes the intention of the action clearer. Push the wind-up, release, and recoil
  together so the cleavage reads even when the animation is small.
- *The Illusion of Life*, p. 253. Jack Boyd's account shows how a secondary effect can overwhelm
  its subject. Use the strongest accent at the main event and keep the molecular lettering and
  strokes legible over it.
- *The Illusion of Life*, pp. 260 and 523. The *Rite of Spring* example uses forked lightning
  against a backdrop, and the explosion example uses brief camera motion to convey force. Use
  branches with changing silhouettes and convey the jolt through the fragments near the break.
- John Lasseter, *Principles of Traditional Animation Applied to 3D Computer Animation*,
  PDF pp. 3-4, secs. 2.2-2.4. Timing, anticipation, and staging make fast action legible. Let
  the eye find the bond during the wind-up, then place the strongest beat at the visible split or
  join.
- Lasseter, PDF p. 7, sec. 2.9. Exaggerate related elements in concert. Give the fragments a
  clear follow-through with the visual effect and let the scene settle into the next teaching
  pose.

## Animation settings and timing

- Keep `animation.intensity` at 0 to 1 and default it to 1. Add `animation.blast` with
  `burst` (default), `lightning`, and `tnt`. The author selects the appearance independently
  of the strength. A step that resolves to energetic with positive intensity and an explicit
  lightning or TNT selection gets the larger treatment. Zero suppresses accents and energetic
  fragment offsets while keeping the underlying stroke transition.
- Carry the blast style through the bond accent while preserving the phase names. Choose a
  principal break and a principal join independently. Favor a bond between non-hydrogen atoms
  when several bonds change in one direction, while retaining the small cues for secondary
  changes.
- Attach the large accents to the rendered split and contact, including cases where the stroke
  changes after or before the graph commit. Give the release and the join distinct beats when
  both occur in one step.
- Keep smooth position-only motion continuous. Preserve authored waypoints, endpoints, and
  the graph commit. Use the local break motion for anticipation, separation, and decaying
  recoil, then carry the fragments into the authored product pose.

## Effects and molecular ink

- Animate lightning as a bright discharge with branching bolts, changing silhouettes, and a
  fading trail. Give TNT a sharp initial flash, expanding fireball, and dispersing debris and
  smoke. The effect should read in motion from the first visible break.
- Make the formation helix and contact glint clear enough to read at the same display scale.
  The helix follows the converging atoms and resolves into the connection.
- Layer effects beneath the molecular ink, protect lettering and bond strokes in crowded
  moments, and clip the effect to the canvas. Keep the effect local to the reaction.
- Describe the effects as teaching cues for bond changes. Their strength and appearance carry
  no quantitative chemical meaning.

## Authoring and examples

- Use lightning in hexokinase, phosphofructokinase-1, and pyruvate kinase. Use TNT on the
  C3-C4 break in aldolase, after its ring opening.
- Refine the four layouts with the native Rust `refine_reaction_layout` authoring tool. Seed
  its simulated annealer to reproduce a search over rigid molecular placements and selected
  substituent swings. Score room near the break, clearance along the travel path, compactness,
  and departure from the existing drawing. Keep the graph, maps, bond lengths, stereo, and
  Haworth ring shapes. Preview first and use `--write` to apply an accepted layout. Review the
  resulting poses in Ferrum. Playback uses the authored coordinates. See
  [DEVEL_README.md](../../devel/DEVEL_README.md#refine-a-reaction-layout) for the command.
- Add a runnable HCl TNT example. Render both aldolase styles for comparison and refresh the
  affected clips through the glycolysis capture workflow.
- Document the settings, defaults, and examples in [REACTION_API.md](../REACTION_API.md),
  [REACTION_COOKBOOK.md](../REACTION_COOKBOOK.md), and
  [GLYCOLYSIS_GALLERY.md](../galleries/GLYCOLYSIS_GALLERY.md). Refresh the generated protocol
  schema and record the changes in [CHANGELOG.md](../CHANGELOG.md).

## Verification

- Exercise the normal CLI, API, and renderer paths. Check that a script that omits the new
  field still uses the default burst, zero intensity suppresses accents, and the two new styles
  follow the energetic step's bond events. Cover simultaneous changes with hydrogen and
  non-hydrogen participants.
- Run the existing Rust and repository checks. Use the gallery playback audit to check
  chemistry, stable labels, and bond-to-glyph alignment through motion. Compare graph and stereo
  data, bond lengths within each rigid body, authored waypoints, and key poses around each
  refined layout. Re-run the layout with the same seed to check reproducibility.
- Inspect the before and after clips at the gallery display scale. Review the anticipation,
  split, expansion, recoil, contact, and settling in sequence. Check that the main break is
  easy to locate, that lightning and TNT read as different effects, and that the helix and
  molecular lettering stay clear.
