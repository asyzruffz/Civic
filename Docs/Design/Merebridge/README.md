# Merebridge atlas

[World and story](../WorldAndStory.md) · [Street map](World.svg) · [Exterior model](Merebridge.glb) · [Interior models](Interiors.glb) · [Character scale](#character-scale) · [Workplaces](#workplaces)

![Merebridge from the southeast, with towers in the northwest, the canal through the middle and Pine Lake to the east](Merebridge.jpg)

Start at **Learning House (01)**. Walk out under the yellow awning, go east past the playhouse square and follow the red roof to **Alder Arcade (02)**. From the outdoor stage you can see three ways into the rest of the city. Blue shelters lead to the public offices, the orange footbridge leads to Eastbank, and the water tower marks the depot.

## Street plan

![North-up map of Merebridge with the 18 entrances, shuttle stops, market walk, delivery lane and forest trails](World.svg)

Use world units with Y up. The midpoint of Alder Walk is **(0, 0)** in X and Z. The ground plane runs from X −144 to 200 and Z −104 to 104. North is decreasing Z. The 24-unit freight canal separates the two banks. Each road reserves eight units for vehicles and two on either side for pedestrians.

| Crossing | Center | What the player uses it for |
| --- | --- | --- |
| North Bridge | (0, −40) | The accessible shuttle calls at Exchange Station, Canalside Hall and Eastbank Library. The stop centers along the road are X −52, −24 and 36. |
| Alder Walk | (0, 0) | A six-unit pedestrian deck connects the arcade’s south entrance to the library walk and lodge approach. The red frames are visible from the courtyard. |
| Freight Bridge | (0, 60) | Trucks reach the depot from the south. A pedestrian coming back from the campsite can reach Foundry Row directly. |

The bridges are shown in their street position. For moving freight, reserve a lift span over the channel and hold the crossing during a boat passage. Keep the basin open between X −56 and −12, Z 24 and 40. The two barrel roofs on its south edge belong to the same depot.

### Routes worth testing

Use these as planning estimates at the [default walking speed](../../../Codes/civic_game/src/movement/settings.rs) of 3.5 units per second. Times cover level plan distances and exclude stops and scene transitions.

| Route | Distance | Walk |
| --- | ---: | ---: |
| Learning House at (−88, −6) via (−88, −12), (−78, −12) and (−78, 0) to the arcade queue at (−51, 0) | 55 u | 16 s |
| Arcade queue along Alder Walk to (36, 0), then north to the library forecourt at (36, −18) | 105 u | 30 s |
| Library junction (36, 0) to the trail fork (118, 0) | 82 u | 23 s |
| Pine Lake circuit from the fork, excluding lookout and jetty branches | 241 u | 69 s |

## Workplaces

Each profession has a home station for introductions, loan equipment and follow-up. Field assignments can take the player elsewhere. The numbers match the map, floor plans and named groups in the [interior GLB](Interiors.glb). Coordinates mark exterior building centers. The last column identifies the source mesh in the Kenney library.

| Site | X, Z | Station and practitioner | Shell |
| --- | --- | --- | --- |
| 01 Learning House | −88, 0 | Welcome room · Student | Commercial A |
| 02 Alder Arcade | −51, −16 | Booking office · Event Planner | Twin canopy, 18 × 24 |
| 03 Lantern Playhouse | −106, 0 | Music room · Musician<br>Rehearsal · Actor<br>Main stage · Entertainer | Commercial E |
| 04 Co-op Kitchen | −88, −28 | Hot line · Cook | Commercial F |
| 05 City Hall | −96, −56 | Public records · Clerk<br>Chamber · Politician | Commercial N |
| 06 Beacon News | −44, −75 | Newsroom · Journalist<br>Edit suite · Producer | Commercial I |
| 07 Exchange Station | −52, −49 | Control · Dispatcher<br>Parcel bay · Courier | Commercial C with platform shelters |
| 08 Enterprise House | −58, −75 | Ledger room · Accountant<br>Venture floor · Entrepreneur | Commercial skyscraper B |
| 09 Ward Station | −112, −54 | Route room · Police Officer | Commercial B |
| 10 Canalside Hall | −23, −54 | Shared assembly space and secondary cooling hub | Commercial K |
| 11 Eastbank Library | 36, −25 | Service lab · Technician | Commercial K |
| 12 Birch Clinic | 80, −24 | Consultation · Doctor<br>Response bay · Paramedic | Commercial E |
| 13 Outreach House | 90, −10 | Advice room · Social Worker | Commercial B |
| 14 Fire Station | −105, 26 | Briefing · Firefighter | Industrial B |
| 15 Public Works | −86, 47 | Plan room · Engineer<br>Power lab · Electrician | Industrial T |
| 16 Pattern Studio | −54, 75 | Drafting · Designer<br>Test lab · Inventor | Industrial Q |
| 17 Old Canal Depot | −42, 47 | Shared project with independently fitted public and tenant bays | Two Industrial J sheds |
| 18 Pinewater Lodge | 118, −12 | Trail maps, gear loans and a lounge for returning walkers | Suburban S |

## Character scale

Use the [playable character](../../../Assets/Data/player.ron) as the measuring reference for every building. The [scale model](Scale.glb) places the player in the first idle pose beside three Kenney entrances and a walk-through frame. All four views share the same camera scale.

![The player beside the doors of Learning House, Public Works and Pinewater Lodge, and inside a dimensioned passage](Scale.jpg)

| Reference | World units | How to use it |
| --- | ---: | --- |
| Player at 0.48× | 1.81 standing, about 1.76 in the pictured idle pose | Ground the feet, then compare handles, counters and windows to the player. |
| Movement volume | 1.70 × 1.70 footprint, 1.81 high | Reserve the [0.85 half-width](../../../Codes/civic_game/src/world.rs) on each side and the full [body height](../../../Codes/civic_game/src/movement/collision.rs) above the feet. Use the same clearance during animation. |
| Standard passage | 2.40 wide × 2.268 high | Allow 0.35 on either side of a centered player and about 0.46 overhead. Keep an unobstructed 2.40 × 2.40 approach at the public entrance. |
| Vehicle bay at 14 | 5.00 wide × 3.60 high | Check the vehicle and crew routes separately. |

**Scale a new shell from a human doorway.** Measure from finished floor to underside of lintel after applying the source node transforms. Divide the target height by that measurement, then apply the result uniformly to the whole shell. The sampled Commercial A, Industrial T and Suburban S doors measure 0.27 in the source. At 8.4× they reach 2.268, about 1.25 times the player's standing height. Check each new kit against the character before assigning a shared multiplier. On a new hero rig, compare its standing height and reach against the same frame and reconcile the movement volume before laying out rooms.

**Choose how the player enters.** A modeled door can mark the interaction point for a separate scene. Pinewater Lodge has a 0.14-wide single door, just 1.176 at building scale. Place its interaction and return point on the clear pad outside the facade. For continuous walking, cut a 2.40-wide opening through the facade and its collision and fit a wider frame. Keep the building’s floor heights and the character’s movement volume consistent across the street.

The [city GLB](Merebridge.glb) already carries the 8.4× transform on all 67 Kenney building placements. Import it at 1×. Apply the kit multiplier once when assembling from individual source meshes. Derive footprints, entrances and occlusion bounds from the scaled geometry.

### Furniture, vehicles and trees

![The playable character beside furniture, a sedan, a van, a fire engine, street fixtures and trees](Props.jpg)

Open the [prop comparison model](Props.glb) to check a new asset beside the player. Each row uses the same character at 0.48×. Compare objects within a row because the camera pulls back for the larger objects.

| Check | Target in world units |
| --- | --- |
| Sitting and working | Seat surface 0.46 high, desktop 0.76, service counter 0.94 |
| Clinic and waiting room | Bed 2.12 long, floor plant 1.37 high |
| Vehicle length | Sedan 3.70 at 1.45×, van 4.35 at 1.58×, fire engine 6.05 at 1.78× |
| Outdoor fixtures | Trail sign 1.54 high, tent peak 1.92, streetlights 4.15 or 5.40 |
| Trees | Street trees about 5–7.25 high, Pinewater trees about 5.5–12.5 |

Measure the working surface after applying the source node transforms. For a chair, measure from the floor to the seat. For a car, measure bumper to bumper with all child meshes in place. Divide the target by the source measurement and scale the entire object uniformly. Place tabletop items relative to the finished surface.

The [prop dimensions table](PropDimensions.csv) covers 2,469 placements of 78 Kenney models across the city and interiors. Each row gives the source file, variant, count, multiplier range and measured feature. The final three columns give the full bounds at the largest multiplier in the model’s local axes. The GLBs already include these multipliers.

## Interior plans

Treat each floor as a separate [scene](../SceneAssets.md) with its origin at floor center. Interiors have their own dimensions so several players can work together behind a narrow shopfront. A colored arrow marks the public door. Face the player into the room on arrival and return them to the same exterior entrance on exit. Gold arrows mark additional doors. Use local +Z toward the bottom of each plan. The street entrance faces north for 01, 03 and 15 and south for the other sites.

The [furnished model](Interiors.glb) groups 61 rooms into 18 sites. The cutaways show where to place equipment and the floor plans identify each room and doorway. Keep a continuous route from the public entrance to the center of every room and every secondary exit.

| Furnished cutaways | Details to inspect |
| --- | --- |
| [01–06 · Arrival and performance](Cutaways-1.jpg) | Produce stalls, piano and music stands, rehearsal marks, kitchen prep stations and newsroom desks |
| [07–12 · Civic services and care](Cutaways-2.jpg) | Parcel handling, community dining, reading tables, screening curtains and treatment carts |
| [13–18 · Workshops and fieldwork](Cutaways-3.jpg) | Family play corner, crew lockers, electronics benches, prototype displays and the lodge’s lake model |

### Alder Arcade and the civic offices

![Plans 01 through 06, including the arcade gates and three profession rooms at the playhouse](Interiors-1.svg)

For [Market Day](../Scenarios/MarketDay.md), the north gate faces the shuttle at (−51, −28). The south gate opens at (−51, −4) onto the public walk. Queue along the central aisle. Unload separately at the west door (−60, −24). Keep the path east to the six outdoor pitches open when the arcade shuts. A reduced set uses the stage at (−29, −26). A vendor-only opening keeps the stage empty and changes the board by the walk.

### Transit and care

![Plans 07 through 12, including the two cooling hubs and separate clinic crew entrance](Interiors-2.svg)

In [A Hot Week in Eastbank](../Scenarios/HotWeekInEastbank.md), the west-bank hall makes a second stop useful to residents who would otherwise cross the canal. The library lobby has room for paper registration beside the service lab. The intake room provides a temporary clinic space. Keep the clinic’s east crew door independent of the waiting room.

### Foundry Row and Pinewater

![Plans 13 through 18, including Public Works, the two depot bays and Pinewater Lodge](Interiors-3.svg)

At the depot, show the project outcome by changing the fittings behind the two foyer doors. A public meeting can continue while a tenant moves equipment through the yard. Keep the water tower and twin roofs recognizable across outcomes.

## Pinewater wilderness

Cross the eastern road at Z 0 for the lodge or Z 60 for the campsite route. The roadway ends at X 104, followed by two units of sidewalk. Dirt starts at X 106. The lake path has a 3.4-unit tread. Leave the shoreline visible between the pines and keep the fork signs clear of the walking line.

| Landmark | X, Z | Play purpose |
| --- | --- | --- |
| Lodge fork | 118, 0 | Pick up a loan kit, then choose the ridge or the short path to the jetty. |
| Ridge lookout | 157, −65 | Climb seven units through the northern trees. Use the platform for a Journalist’s field report or a Student observation. |
| Jetty | 142, 8 | End a supply run at the water and look back toward the lodge. |
| Campsite | 152, 38 | Deliver a meal order or check a small gathering. The southern spur returns to Freight Bridge. |

![Close views of the market and lake, with cutaways of the playhouse, clinic and design studio](Studies.jpg)

## Building from the studies

Open the GLBs in Blender with glTF import. The exterior has six groups for the canal, four districts and Pinewater. The interior file lays the 18 cutaways out in three columns in site order. Select a numbered parent and move it to the origin to work on that site. The walls are cut away at 1.51 units for visibility. Door frames show the full clear height. The SVG plans are editable at any zoom.

The models are design studies. Use the [scene editor](../SceneEditor.md) to author individual locations, entry sockets, collision, camera fading and interaction points. Preserve the room paths and sightlines during that pass. Start with the welcome room, arcade and outdoor court, then check the walk across the canal before dressing the outer blocks.

The studies use [Kenney](https://kenney.nl) CC0 meshes from the [external collection](../../Implementations/Art.md#external-kenney-library) and a static pose of the [bundled character](../../../Assets/3D/NOTICE.md). Commercial and Industrial letters stand for `building-<letter>.glb`, the tower uses `building-skyscraper-b.glb` and the lodge uses `building-type-s.glb`. Align each model by the bottom center of its bounds after applying source transforms. Keep these corrections in the visual catalog.

Use City Kit – Roads for lamps, City Kit – Commercial for parasols, City Kit – Industrial for freight props, Nature Kit for trees, rocks, tents and signs, and Furniture Kit for indoor dressing. The study uses simple geometry for surfaces, crossings, canopies, barges and cutaway walls. District colors, foliage and stone finishes are art direction for the model pass.
