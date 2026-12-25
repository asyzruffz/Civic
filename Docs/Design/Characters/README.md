# Characters of Merebridge

[Design overview](../Overview.md) · [Workplaces](../Merebridge/README.md#workplaces) · [Profession graph](../Professions/Index.md) · [Making skins](../../Implementations/Art.md#character-skins)

All three sheets show the same Kenney character in the idle pose at the game's 0.48 scale. The textures carry the hair, faces, clothing, badges and accessories. The shared silhouette keeps reach, animation and clearance consistent across the cast.

## Residents

Mara welcomes visitors in a berry jacket and staff badge. Look for Alex’s headphones by the stage, Lina’s apron near the kitchen, Ren’s reflective jacket on safety rounds, Noor’s tool pockets by the kiosks and Tao’s satchel along the delivery route. Sam wears sailor stripes. The remaining seventeen looks are available for additional scene placements.

![Seven named residents and seventeen additional neighborhood looks](Residents.jpg)

Use `characters.resident.<name>` as the scene visual key. Convert the label to lowercase and join words with hyphens. For example, use `characters.resident.mara` or `characters.resident.pine-trail`. The [resident atlases](../../../Assets/3D/characters/textures/residents) use the same filenames.

## Profession NPCs

Use `characters.profession.<name>` for a practitioner, such as `characters.profession.event-planner`. Each [profession skin](../../../Assets/3D/characters/textures/professions) pairs a face with workwear. Visual keys control appearance. The profession and dialogue definitions determine what the character does.

![All 24 practitioners in profession order from Student to Politician](Professions.jpg)

## Player wardrobe

The [player outfits](../../../Assets/3D/characters/textures/player) keep the protagonist’s face, hair and skin tone consistent. The player starts in the Student outfit with a backpack. The outfit follows the active profession confirmed by the game session. Browsing a career leaves the current outfit in place.

![The same protagonist wearing each of the 24 outfits](Player.jpg)
