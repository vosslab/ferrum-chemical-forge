# Glycolysis in ten animations

[All galleries](README.md) &middot; [Make your own figures](../../README.md#quick-start) &middot; [Editor tour](../GUI_TOUR.md)

Start with six carbons in one glucose. Follow the bond that breaks between
carbons 3 and 4, then see why **one glucose gives two pyruvates**. Each loop
pauses on the reactants and products. Watch the highlighted atoms through the change.
The names below the molecules switch when their bonds change.
In steps with bond accents, an orange burst marks a broken bond and a blue
helix tightens into a new bond.
These cues show which atoms change partners. They carry no information about reaction energy.

| Phase | Reactions | Per glucose |
| --- | --- | --- |
| Invest | [1](#1-hexokinase) &middot; [2](#2-phosphoglucose-isomerase) &middot; [3](#3-phosphofructokinase-1) | Spend 2 ATP |
| Split | [4](#4-aldolase) &middot; [5](#5-triose-phosphate-isomerase) | Obtain 2 glyceraldehyde 3-phosphates |
| Collect | [6](#6-glyceraldehyde-3-phosphate-dehydrogenase) &middot; [7](#7-phosphoglycerate-kinase) &middot; [8](#8-phosphoglycerate-mutase) &middot; [9](#9-enolase) &middot; [10](#10-pyruvate-kinase) | Make 4 ATP and 2 NADH |

In steps 1, 3 and 4 the heavy edge of a Haworth ring faces you.
Step 2 stays on the open chain. In step 4 the ring opens in place.

**AMP** includes the phosphate closest to adenosine. Count two more
phosphates in ATP and one more in ADP. The superscript minus on **AMP**
shows the charge of the abbreviated group in this drawing.
In step 6, **NAD** stands for the rest of the cofactor attached to the
nicotinamide nitrogen. Watch the ring gain a hydrogen and the nitrogen lose
its positive charge.

The paths of hydrogen atoms illustrate the net exchange.
Enzymes, solvent relays and short-lived intermediates are omitted.

<!-- screenshots:begin (managed by screenshot-docs) -->

## 1. Hexokinase

**Glucose + ATP &rarr; glucose 6-phosphate + ADP + H<sup>+</sup>**

Find carbon 6 just outside the six-membered ring of alpha-D-glucopyranose.
Its oxygen keeps its bond to carbon and gains a bond to the terminal phosphorus of ATP.
In both kinase reactions, follow the teal phosphorus and the departing hydrogen in red.

![The terminal phosphoryl group of ATP transfers to the oxygen at glucose C6.](../screenshots/glycolysis/glycolysis_01_hexokinase.webp)

## 2. Phosphoglucose isomerase

**Glucose 6-phosphate &rarr; fructose 6-phosphate**

Watch the two carbons at the left. The C=O double bond shifts from C1
(gold) to C2 (teal). C1 becomes an alcohol, ready for the next phosphate.
The phosphate at C6 stays on the right.

![The carbonyl changes from an aldehyde on C1 to a ketone on C2.](../screenshots/glycolysis/glycolysis_02_isomerase.webp)

The loop starts after the six-membered ring opens and ends before the
five-membered ring forms. Compare the ring drawings in [step 1](#1-hexokinase)
and [step 3](#3-phosphofructokinase-1), or render the
[full reaction script](../../examples/reactions/glycolysis/02_isomerase.json)
to see both changes of view.

## 3. Phosphofructokinase-1

**Fructose 6-phosphate + ATP &rarr; fructose 1,6-bisphosphate + ADP + H<sup>+</sup>**

Both C1 and C6 lie outside the ring of beta-D-fructofuranose. Find the
phosphate already attached at C6. ATP supplies the second phosphate at C1,
on the other side of the bond that will break.

![A second ATP contributes a phosphoryl group to the oxygen at fructose C1.](../screenshots/glycolysis/glycolysis_03_pfk.webp)

## 4. Aldolase

**Fructose 1,6-bisphosphate &rarr; dihydroxyacetone phosphate (DHAP) + glyceraldehyde 3-phosphate (GAP)**

Follow the six highlighted carbons. First the ring opens smoothly at the
top right as the bond from the ring oxygen (O5) to C2 breaks. The ring's
depth cues disappear and the six carbons remain connected. Later, the
central orange burst marks the C3-C4 split. The other burst marks O4-H4
breaking as part of the simplified hydrogen transfer to C3. These cues show
the animation's simplified representation, not the enzyme mechanism. Gold
C1-C3 go into DHAP on the right, and teal C4-C6 go into GAP
on the left. Each product keeps one phosphate.

![The O5-C2 bond opens the ring. Then C3-C4 cleavage separates gold C1-C3 in DHAP from teal C4-C6 in GAP.](../screenshots/glycolysis/glycolysis_04_aldolase.webp)

Fructose 1,6-bisphosphate is mostly cyclic in solution. Kinetic measurements
support a role for aldolase in opening the ring. A structure of rabbit muscle
aldolase shows an open-chain intermediate attached to the enzyme before
C3-C4 cleavage. [Kinetic study](https://pubmed.ncbi.nlm.nih.gov/15025449/),
[rabbit muscle aldolase structure](https://www.rcsb.org/structure/1ZAI).

## 5. Triose phosphate isomerase

**DHAP &rarr; GAP**

Follow DHAP from step 4, redrawn with its phosphate still on the right.
Follow the C=O bond from the gold middle carbon to the teal end carbon.
The product now matches the GAP made directly by aldolase.

![The ketone in DHAP becomes the aldehyde in D-glyceraldehyde 3-phosphate.](../screenshots/glycolysis/glycolysis_05_triose_isomerase.webp)

**From here on, each loop runs twice per glucose.** Each shows just one
three-carbon molecule so you can follow its bonds.

## 6. Glyceraldehyde 3-phosphate dehydrogenase

**GAP + inorganic phosphate + NAD<sup>+</sup> &rarr; 1,3-bisphosphoglycerate + NADH + H<sup>+</sup>**

Watch two events at the aldehyde carbon. A hydride transfers to the
nicotinamide ring, and an oxygen from inorganic phosphate bonds to C1.
The new acyl phosphate provides the phosphoryl group for the first ATP payoff.

![GAP transfers a hydride to nicotinamide while inorganic phosphate attaches at C1.](../screenshots/glycolysis/glycolysis_06_gapdh.webp)

## 7. Phosphoglycerate kinase

**1,3-Bisphosphoglycerate + ADP &rarr; 3-phosphoglycerate + ATP**

Follow the phosphorus at C1 to ADP. The oxygen that linked it to the carbonyl
stays with the carboxylate. The other phosphate remains on C3.

![The acyl phosphate donates its phosphoryl group to ADP, leaving 3-phosphoglycerate.](../screenshots/glycolysis/glycolysis_07_pgk.webp)

## 8. Phosphoglycerate mutase

**3-Phosphoglycerate &rarr; 2-phosphoglycerate**

Compare the oxygen attached to the middle carbon with the one at the end.
They exchange which one carries phosphate. The loop tracks the net change in
position. In the [cofactor-dependent enzyme](https://www.ebi.ac.uk/thornton-srv/m-csa/entry/504/),
an active-site histidine donates a phosphate to C2 before accepting one from C3.

![The phosphate attachment changes from the terminal C3 oxygen to the C2 oxygen.](../screenshots/glycolysis/glycolysis_08_mutase.webp)

## 9. Enolase

**2-Phosphoglycerate &rarr; phosphoenolpyruvate (PEP) + water**

Find the hydrogen on C2 and the OH on C3. They leave as one molecule of
water. A second stroke appears between C2 and C3. The phosphate remains
attached through the oxygen on C2.

![Water separates from 2-phosphoglycerate as the C2-C3 double bond forms.](../screenshots/glycolysis/glycolysis_09_enolase.webp)

## 10. Pyruvate kinase

**PEP + ADP + H<sup>+</sup> &rarr; pyruvate + ATP**

Follow the phosphoryl group to ADP. Watch C2 lose its double bond to C3
and form one to oxygen. C3 gains a proton and becomes a methyl group.

![PEP transfers its phosphoryl group to ADP and the three-carbon chain becomes pyruvate.](../screenshots/glycolysis/glycolysis_10_pyruvate_kinase.webp)

<!-- screenshots:end -->

## Where the carbons finish

No carbon leaves as carbon dioxide during glycolysis. [Trace the split](#4-aldolase)
from the middle outward. The two carbons on either side of the break become
the carboxylate carbons in the two pyruvates.

| Glucose carbon | Position in pyruvate |
| --- | --- |
| C3 or C4 | C1, carboxylate |
| C2 or C5 | C2, ketone |
| C1 or C6 | C3, methyl |

The two ATP-producing steps each run twice. Subtract the two ATP used at
the start for a net gain of **2 ATP, 2 NADH and 2 pyruvates per glucose**.

See the [glycolysis reactions](https://www.ncbi.nlm.nih.gov/books/NBK470170/)
and [carbon tracing diagrams](https://www.bu.edu/aldolase/biochemistry2/7_Glycolysis.pdf#page=9).
The gallery capture checks that products carry through to the next reaction,
checks bond-to-label ratios in the authored poses, and compares decoded WebP
frames with Ferrum's SVG samples. See
[how to render the gallery](../USAGE.md#refresh-the-biochemistry-galleries).
For a single loop that follows both trioses, see
[animate the two trioses together](../REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5).
