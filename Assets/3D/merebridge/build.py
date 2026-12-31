"""Rebuild the playable city from the authored Merebridge studies (Python + NumPy)."""

import json

from districts import streets
from people import populate
from workplaces import install
from geometry import load
from interiors import furnished, primitive, small_rooms
from scenes import Scene, VISUALS, catalog, import_models, models, scenes, slug, split

SITES = [(-88,0),(-51,-16),(-106,0),(-88,-28),(-96,-56),(-44,-75),(-52,-49),
         (-58,-75),(-112,-54),(-23,-54),(36,-25),(80,-24),(90,-10),(-105,26),
         (-86,47),(-54,75),(-47,47),(118,-12)]
LAYOUTS = {"C": ["Office","Shop"], "I": ["Workshop","Warehouse"], "S": ["Cottage","Flat"]}


def markers():
    for key, color in [("entry",[1,.69,.17]), ("exit",[.22,.93,.8])]:
        parts = [primitive([2.26,.05,1.5], [0,.022,0], [.1,.22,.26]),
                 primitive([2.12,.02,1.36], [0,.056,0], color)]
        for i in range(-3,4):
            parts.append(primitive([.15,.02,.28], [.15*i,.073,-.31+.15*abs(i)], [.1,.22,.26]))
        catalog["doors."+key] = dict(behavior="cuboids", primitives=parts)


def venue(scene, interiors, floors, count, model, x, z, angle, scale):
    if (x,z) in floors:
        title, floor = floors[x,z]
    else:
        kind = LAYOUTS[model[0]][count%2]
        title = f"{kind} {count+1:02}"
        floor = Scene("interiors."+slug(title))
        floor.link("interiors."+kind.lower())
        floor.door(slug(title), title, [0,0,3.5], False)
    direction = 1 if abs(angle) > 90 else -1
    if model:
        _, standard, lo, _ = models[model]
        point = [x, 0, z+direction*(1.48-lo[2]*scale[2]/standard)]
    else:
        point = [-51,0,-2.6]
    if (x,z) == (-47,47):
        point = [-42,0,54]
    scene.door(slug(title), title, point, True, 180 if direction == -1 else 0)
    interiors.link(floor.key, [(count%9-4)*100, 0, 300+count//9*100], name="inside-"+slug(title))


def residents(root):
    plaza = Scene("districts.welcome")
    root.link(plaza.key)
    plaza.link("spawns.player-spawn", [-82,0,-9])
    for name,x,z in [("mara",-79,-9), ("alex",-34,-15), ("sam",-64,-7),
                     ("lina",-60,-17), ("ren",-40,-24), ("noor",-78,4), ("tao",-61,5)]:
        plaza.link("characters."+name, [x,0,z])
    for key,x,z,y in [("display",-79,-4,0), ("desk",-65,-10,0), ("aid",-65,-25,0),
                      ("depot",-53,5,0), ("kitchen",-56,-13,0), ("stage",-29,-26,.8),
                      ("board",-78,-15,0)]:
        interaction = "career.board" if key=="board" else "quest."+key
        plaza.add(key, [x,y,z], InteractionPoint=f'(range: 2.5, dialogue: "{interaction}")')
        if key not in ["kitchen","stage"]:
            if key in ["display","board"]:
                plaza.place("N/sign", [x,0,z])
            elif key == "depot":
                plaza.place("F/cardboardBoxClosed", [x,0,z])
            else:
                plaza.place("F/desk", [x,0,z])
                plaza.place("F/laptop", [x,.77,z])


def build():
    markers()
    city, rooms = load("Merebridge"), load("Interiors")
    for source in (city, rooms):
        import_models(source)
    root = Scene("locations.merebridge")
    interiors = Scene("interiors.merebridge")
    root.link(interiors.key)
    small_rooms()
    floors = {site: furnished(rooms, rooms[0]["nodes"][index])
              for site, index in zip(SITES, rooms[0]["scenes"][0]["nodes"], strict=True)}
    count = 0
    for index in city[0]["scenes"][0]["nodes"]:
        parent = city[0]["nodes"][index]
        number = int(parent["name"][:2])
        district = Scene("districts."+slug(parent["name"].split(" / ")[1]))
        root.link(district.key)
        blocks, items = split(city[0], parent)
        streets(city, district, blocks, number)
        for model, (x,y,z), angle, scale in items:
            if "parasol" in model and x == -88:
                x += 4
            if model == "F/bench" and x == -52:
                x -= 12
            if model.startswith("N/tree") and (x,z) in [(-133,-45),(-83,-65),(-136,-20)]:
                x += 3 if x != -136 else -3
            if "shipping-container" in model and z == 36 and -106 < x < -102:
                x -= 9.5
                z = 34.8
            if district.key == "districts.foundry-row" and "shipping-container" in model:
                positions = {(-22.2, 87): (-17, 77), (-25, 87): (-19.8, 77),
                             (-131, 66): (-139, 68.8), (-128.2, 66): (-136.2, 68.8),
                             (-57.2, 28): (-58.2, 28), (-60, 28): (-61, 28),
                             (-57.2, 37): (-58.2, 37), (-60, 37): (-61, 37)}
                x, z = positions.get((round(x, 2), round(z, 2)), (x, z))
            if model.startswith("N/tree") and x >= 106:
                y -= .1
            components = {}
            if number == 1 and model.startswith("V/"):
                components["LayoutGuide"] = '(role: Permit, group: "road")'
            district.place(model, [x,y,z], angle, scale, **components)
            if "/building" in model and (x,z) != (-37,47):
                venue(district, interiors, floors, count, model, x, z, angle, scale)
                count += 1
        if number == 3:
            venue(district, interiors, floors, count, None, -51,-16,0, None)
            count += 1
    residents(root)
    venues = [floor for _, floor in floors.values()]
    populate(root, venues)
    install(root, venues)
    assert all(any(not exit and key == slug(title) for s in scenes.values()
                   for _, key, exit in s.doors) for title,_ in floors.values())
    return root


if __name__ == "__main__":
    build()
    for scene in scenes.values():
        scene.save()
    VISUALS.write_text(json.dumps(catalog, indent=2)+"\n", encoding="utf8", newline="\n")
    print(f"{len(scenes)} scenes, {sum(len(s.doors) for s in scenes.values())//2} venues")
