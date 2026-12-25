# 3D asset notices

The 3D assets originate from [Kenney](https://kenney.nl). They are dedicated to the public domain under [CC0](https://creativecommons.org/publicdomain/zero/1.0/), permitting commercial use and modification without required attribution.

The [import script](import-protagonist.py) assigns the adventurer skin, renames the model and mesh, removes an unsupported secondary color attribute, and removes duplicate reference meshes/materials/skins from the animation files. Animation channels and skeleton paths are preserved. The original source files remain unchanged in the external collection.

The [Civic skin generator](skins/render.mjs) draws the player wardrobe, profession NPCs and residents for the Animated Characters Protagonists `character-medium` UV layout. The [roster](skins/roster.mjs) supplies the face and outfit combinations. The bundled adventurer texture and the shared rig come from Kenney.

Merebridge uses City Kit - Commercial, City Kit - Industrial, City Kit - Suburban, City Kit - Roads, Car Kit, Furniture Kit and Nature Kit. The [scene builder](merebridge/build.py) extracts the embedded Kenney meshes and textures from the [city and interior studies](../../Docs/Design/Merebridge/) and batches the custom architecture by location.
