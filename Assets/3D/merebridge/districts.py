"""Exterior paving, canopies, waterfront and walkable raised surfaces."""

from math import atan2, degrees, dist

from geometry import ASSETS, architecture, color, yaw
from scenes import Scene, catalog, scenes


def waterfront(scene):
    for x in [-144, 200]:
        scene.box([x, 5, 0], [.1, 14, 208])
    for z in [-104, 104]:
        scene.box([28, 5, z], [344, 14, .1])
    for a, b in [(-104,-46), (-34,-3), (3,54), (66,104)]:
        scene.box([0, 0, (a+b)/2], [24, 4, b-a])
    scene.box([-34, 0, 32], [44, 4, 16], name="basin")


def pinewater(scene):
    scene.add("ridge", [153,0,0], SceneLanding="(half_width:47., back_z:-104., platform_front_z:-55., ramp_end_z:-30., height:7.)")
    scene.box([106, 4, -67], [.14, 10, 74], name="cliff")
    # Follow the bank, detouring along the edges and end of the timber pier.
    shore = [(142,-19),(153,-28),(170,-25),(180,-13),(175,-3),(181,7),(174,17),
             (154,21),(151,15),(141.5,12.1),(146.6,7.95),(144.3,4.75),
             (137.65,9.6),(134,-2),(142,-19)]
    for p, q in zip(shore, shore[1:]):
        x, z = p
        u, v = q
        scene.box([(x+u)/2,0,(z+v)/2], [dist(p,q)+.1,3,.1], degrees(atan2(z-v,u-x)))


def stage(scene):
    catalog["street.stage"] = dict(behavior="landing", color=[.73,.48,.29])
    scene.add("stage", [-29,0,-26], VisualKey='("street.stage")',
              SceneLanding="(half_width:6.5, back_z:-3., platform_front_z:3., ramp_end_z:6., height:.8)")
    for x in [-35.5, -22.5]:
        scene.box([x,.4,-24.6], [.1,.8,8.8])
    scene.box([-29,.4,-29], [13,.8,.1])


def shelters(source, district, blocks):
    """Extract each distinct canopy with all four legs into a local model."""
    roofs = {(-52,-46): "bus-stop", (-24,-46): "bus-stop", (36,-34): "bus-stop",
             (-102,-47): "exchange-awning", (-90,-47): "exchange-awning",
             (-59,-57): "platform", (-46,-57): "platform", (-88,-5): "learning-awning",
             (-106,-5): "shop-awning", (-88,-23): "shop-awning", (-111,-23): "shop-awning",
             (-29,-26): "stage-roof", (30,-19): "library-awning", (42,-19): "library-awning",
             (118,-6): "lodge-awning"}
    for (x,z), name in roofs.items():
        roof = next((n for n in blocks if n.get("translation",[0])[0]==x and
                     n["translation"][2]==z and abs(n.get("scale",[0,0])[1]-.35)<.001), None)
        if not roof:
            continue
        w, _, d = roof["scale"]
        legs = [n for n in blocks if color(source[0], n) == "35485b"
                and abs(n["translation"][0]-x)<w/2+.1 and abs(n["translation"][2]-z)<d/2]
        assert len(legs)==4, (name, legs)
        for node in [roof, *legs]:
            blocks.remove(node)
            node["translation"][0] -= x
            node["translation"][2] -= z
        key = "models.street."+name
        if key not in scenes:
            model = Scene(key)
            path = ASSETS / "3D/street" / (name+".glb")
            vertices = architecture(source, [roof, *legs], path)
            model.model(path, 1, vertices, True)
            for part in [roof, *legs]:
                model.box(part["translation"], part["scale"])
        district.link(key, [-64 if (x,z)==(-52,-46) else x,0,z])


def street_plan(blocks):
    """Keep lane clearances and independently placeable crossings in the road layer."""
    plan = Scene("districts.street-plan")
    crossing = Scene("models.street.zebra-crossing")
    crossing.add("stripes", VisualKey='("street.zebra-crossing")', LayoutGuide='(role: Across, group: "road")')
    # The bars run parallel to traffic. Pedestrians walk along local Z.
    catalog["street.zebra-crossing"] = dict(behavior="cuboids", primitives=[
        dict(size=[5.4,.014,.44], position=[0,.049,.85*i], color=[1,.95,.86])
        for i in range(-4,5)])
    road_names = iter(["north-bridge", "freight-bridge", "exchange-west", "market",
                       "foundry", "exchange-east", "west", "market-spine", "exchange",
                       "eastbank", "pinewater", "eastbank-central", "eastbank-north", "eastbank-south"])
    for node in blocks:
        w,h,d = node.get("scale", [1]*3)
        if abs(h-.14)<.001 and d==8 and w>30:
            x,_,z = node["translation"]
            plan.add("road-"+next(road_names), [x,0,z], round(yaw(node)), [round(w),4,d],
                     LayoutGuide='(role: Reserve, group: "road")')
    stripes = [n for n in blocks if abs(max(n.get("scale",[1]*3))-7.7)<.001
               and abs(min(n["scale"])-.02)<.001 and abs(n["scale"][0]+n["scale"][2]-8.14)<.001]
    names = ["exchange", "market", "central", "station", "library", "eastbank", "lodge",
             "pinewater", "depot", "foundry", "eastbank-south"]
    assert len(stripes) == len(names)*7 and next(road_names, None) is None
    for name, node in zip(names, stripes[3::7], strict=True):
        x,_,z = node["translation"]
        if (x,z) == (100,60):
            z = 51  # Clear the Freight Bridge junction.
        plan.link(crossing.key, [x,0,z], 90 if node["scale"][0]>7 else 0, name="crossing-"+name)
    for node in stripes:
        blocks.remove(node)


def streets(source, district, blocks, number):
    if not blocks:
        return
    shelters(source, district, blocks)
    prefix = district.key.split(".")[-1]
    scene = Scene("models.districts."+prefix+"-ground")
    district.link(scene.key)
    if number == 1:
        waterfront(scene)
        street_plan(blocks)
    if number == 3:
        stage(scene)
    if number == 6:
        pinewater(scene)
    ground, arcade = [], []
    for node in blocks:
        paint = color(source[0], node)
        pos = node.setdefault("translation", [0,0,0])
        size = node.get("scale", [1,1,1])
        x, y, z = pos
        w, h, d = size
        top = y+h/2
        if number == 1 and -56 < x < -47 and -48 < z < -44 and top > 1:
            pos[0] -= 12
        if number == 3 and x == -88 and z in [-7,-11] and paint == "ad6445":
            pos[0] += 4
        if paint == "ad7855":
            continue
        if paint == "986437" and z == -24:
            pos[1] += .8
        if number == 6:
            if paint == "82b863" or node["name"].startswith("Ridge"):
                pos[1] += .10 if top > 1 else 0
            elif paint in ["a67549","cf945e","bb8355"]:
                pos[1] += {"a67549":7.018, "cf945e":7.024, "bb8355":7.03}[paint]-top
            elif paint == "bf8046":
                pos[1] += .025-top
                node["scale"][0] = 1.13
            elif paint == "774735":
                pos[1] -= .2
            elif paint in ["2cabbe","9de8d9"]:
                pos[1] -= .022 if paint == "2cabbe" else .042
        elif -.09 < top < -.03:
            pos[1] += -.012 - top if h > 1 else -.007 - top
        elif -.015 < top < -.003:
            pos[1] += .008
        elif .035 < top < .08:
            pos[1] -= .018
        if number == 3 and -61 < x < -41 and top > 6:
            pos[0] += 51
            pos[2] += 16
            arcade.append(node)
            continue
        if number == 6 and paint == "774735":
            scene.box(pos, size)
        elif number != 6 and top > .085 and y-h/2 < 1.85:
            scene.box(pos, size, yaw(node))
        ground.append(node)
    path = ASSETS / "3D/districts" / (prefix+"-ground.glb")
    scene.model(path, 1, architecture(source, ground, path))
    if number == 1:
        scene.link("districts.street-plan", name="street-plan")
    if arcade:
        model = Scene("models.street.arcade")
        path = ASSETS / "3D/street/arcade.glb"
        model.model(path, 1, architecture(source, arcade, path), True)
        for node in arcade:
            if node["scale"][1]>6:
                model.box(node["translation"], node["scale"])
        district.link(model.key, [-51,0,-16])

