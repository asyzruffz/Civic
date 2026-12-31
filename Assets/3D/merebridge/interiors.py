"""Furnished floor scenes and return thresholds, local to their own origin."""

from geometry import ASSETS, architecture, yaw
from scenes import Scene, catalog, slug, split


def seal(scene, w, d):
    for side in (-1, 1):
        scene.box([side*(w/2+.1), 1, 0], [.2, 2, d])
        scene.box([0, 1, side*(d/2+.1)], [w, 2, .2])
    scene.add("backdrop", VisualKey='("rooms.backdrop")')


def furnished(source, parent):
    title = parent["name"].split(" / ")[1]
    number = int(parent["name"][:2])
    key = slug(title)
    floor = Scene("interiors."+key)
    shell = Scene("models.architecture."+key)
    blocks, items = split(source[0], parent)
    path = ASSETS / "3D/architecture" / (key+".glb")
    shell.model(path, 1, architecture(source, blocks, path))
    # Keep editor-authored collision when rebuilding the generated mesh.
    shell.imported_model = True
    w, _, d = max((b.get("scale", [1]*3) for b in blocks), key=lambda s: s[0]*s[2])
    for b in blocks:
        size = b.get("scale", [1]*3)
        pos = b.get("translation", [0]*3)
        if pos[1]+size[1]/2 > .08 and pos[1]-size[1]/2 < 1.81:
            shell.box(pos, size, yaw(b))
    seal(shell, w, d)
    floor.link(shell.key)
    for name, pos, angle, scale in items:
        floor.place(name, pos, angle, scale)
    x = -4.5 if number in [1, 8, 9, 10, 14, 18] else 0
    floor.door(key, title, [x, 0, d/2-1.5], False)
    return title, floor


def primitive(size, pos, color):
    return dict(size=size, position=pos, color=color)


def small_rooms():
    catalog["rooms.backdrop"] = dict(behavior="cuboids", primitives=[
        primitive([84, .1, 84], [0, -.37, 0], [.12, .19, .23])])
    layouts = {
        "flat": ["bedSingle", "sideTable", "kitchenSink", "kitchenFridge", "loungeSofa", "tableCoffee"],
        "cottage": ["bedSingle", "lampRoundFloor", "kitchenStove", "kitchenSink", "loungeChair", "sideTable"],
        "office": ["desk", "chairDesk", "bookcaseOpen", "bookcaseClosed", "loungeSofa", "tableCoffee"],
        "shop": ["kitchenBar", "stoolBar", "bookcaseOpen", "bookcaseOpenLow", "table", "chair"],
        "workshop": ["table", "stoolBar", "bookcaseClosed", "cardboardBoxOpen", "desk", "chairDesk"],
        "warehouse": ["cardboardBoxClosed", "cardboardBoxOpen", "bookcaseClosed", "bookcaseClosed", "table", "stoolBar"],
    }
    for i, (key, names) in enumerate(layouts.items()):
        scene = Scene("interiors."+key)
        wall = [[.67,.84,.79], [.95,.72,.50], [.57,.75,.83]][i//2]
        wood = [.43,.28,.21]
        catalog[scene.key] = dict(behavior="cuboids", primitives=[
            primitive([12,.22,10], [0,-.11,0], [.85,.77,.62]),
            primitive([4,.01,3], [-2.8,.005,1.8], wall),
            primitive([3,.01,2], [2.9,.005,-3.1], [.92,.88,.76]),
            primitive([2.6,.05,.35], [0,.03,4.8], wood),
        ])
        scene.add("floor", VisualKey=f'("{scene.key}")')
        for x, z, w, d in [(0,-4.9,12,.2), (-5.9,0,.2,10), (5.9,0,.2,10),
                           (-3.65,4.9,4.7,.2), (3.65,4.9,4.7,.2), (.1,-3.4,.2,3)]:
            scene.box([x,.8,z], [w,1.6,d])
            catalog[scene.key]["primitives"].extend([
                primitive([w,1.6,d], [x,.8,z], wall),
                primitive([w,.09,d], [x,1.64,z], wood)])
        seal(scene, 12, 10)
        for name, (x, z, a) in zip(names, [(-3.6,-3.4,180),(-3.6,-1.6,0),(2.6,-4,180),
                                          (4,-4,180),(-3,2.9,0),(-3,1.6,180)]):
            if name in ["sideTable","lampRoundFloor"] and z < 0:
                x,z = -2,-3.9
            scene.place("F/"+name, [x,.015,z], a)
        for name,x,z,a in [("pottedPlant",4.8,3.7,0), ("bench",4.8,1.6,90),
                           ("coatRackStanding",2.1,4,0), ("lampSquareFloor",-5,3.7,0)]:
            scene.place("F/"+name, [x,.015,z], a)
