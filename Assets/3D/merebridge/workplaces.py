"""Mount equipment on existing furniture, then export matched rules and scenes."""

import json
import math
import re

from equipment import item, locker, station, part
from jobs import JOBS, DISPATCH
from scenes import ASSETS, Scene, catalog, models, scenes, slug


def bench(floor, x, z):
    tables = {"desk", "table", "table-coffee", "kitchen-cabinet-drawer", "kitchen-bar", "side-table"}
    candidates = [r for r in floor.refs if r[0].split(".")[-1] in tables]
    key, (u,y,v), _, scale = min(candidates, key=lambda r: math.hypot(r[1][0]-x,r[1][2]-z))
    assert math.hypot(u-x,v-z) < .16, (floor.key,x,z)
    top = next(hi[1] for model,_,_,hi in models.values() if model==key)
    # Clear decorative tabletop objects within the device footprint.
    for name, props in list(floor.items.items()):
        if "SceneRef" not in props or not name.rsplit("-",1)[-1].isdigit():
            continue
        _, (a,b,c), _, _ = floor.refs[int(name.rsplit("-",1)[-1])-1]
        if b>.3 and abs(a-u)<.8 and abs(c-v)<.54:
            del floor.items[name]
    return [u, y+top*scale[1], v]


def install(root, floors):
    for name,color in [("ready","56e1ad"),("goal","ffbb32"),("piece","41c9ff"),
                       ("blocked","ed503e"),("empty","3c465f")]:
        catalog["work."+name] = dict(behavior="cuboids",primitives=[part(0,0,0,1,1,1,color)])
    cabinet = locker()
    street = Scene("districts.workplaces")
    root.link(street.key)
    definitions, routes, pieces = [], [], set()
    for number, (_, _, route) in enumerate([*JOBS, (None, None, DISPATCH)]):
        held = ""
        keys = []
        for where, task, label, instruction, result, output in route:
            key = slug(label)
            name = "work."+key
            keys.append(name)
            if output:
                pieces.add(output)
            npc = isinstance(where,str)
            point = f'(range: {2.25 if npc else 2.6}, dialogue: "{name}")'
            if npc:
                actor = next(s for k,s in scenes.items() if k.startswith("characters.") and k.endswith("."+where))
                actor.items["resident"]["InteractionPoint"] = point
            else:
                outside = len(where)==2 or not 1 <= where[0] <= 18
                if outside:
                    x,z,*h = where
                    floor = street
                    pos = [x, (h[0] if h else 0)+.85, z]
                else:
                    i,x,z = where
                    floor = floors[i-1]
                    pos = bench(floor,x,z)
                device = station(key, task, number, outside)
                if len(keys) == 1 and route is not DISPATCH:
                    left = {"booking-desk","field-radio","outbound-shelf","instrument-case","parts-bin"}
                    device.link(cabinet.key, [-.83 if key in left else .83,.045,0], name="locker")
                    device.items["locker"]["InteractionPoint"] = f'(range: 2.35, dialogue: "locker.{name}")'
                floor.link(device.key,pos,name=key)
                floor.items[key]["InteractionPoint"] = point
                if task == "Take" and route is not DISPATCH:
                    device.link("models.work.items."+output,[0,.15,0],name="stock")
            text = dict(key=name,name=label,instruction=instruction,result=result,needs=held,produces=output)
            fields = ", ".join(f"{k}: {json.dumps(v)}" for k,v in text.items() if v)
            definitions.append(f"        ({fields}, task: {task}),")
            held = output
        assert not held
        routes.append(keys)
    pieces.update(("labels", "forms", "portions", "fasteners", "script-case", "supply-crate"))
    for name in sorted(pieces):
        item(name)
    equipment = [json.dumps(v) for k, v in catalog.items() if k.startswith("models.work.")]
    assert len(equipment) == len(set(equipment)), "Give each piece of equipment a distinct design"
    data = ASSETS / "Data"
    path = data/"merebridge.ron"
    base = path.read_text(encoding="utf8").removesuffix("    ],\n)\n")
    rules = re.sub(r'(?m)^        \(key: "work\..*task: \w+\),\n', "", base).rstrip()
    path.write_text(rules+"\n"+"\n".join(definitions)+"\n    ],\n)\n",encoding="utf8",newline="\n")
    path = data/"professions.ron"
    text = path.read_text(encoding="utf8")
    for i,(title,job,_) in enumerate(JOBS):
        text, n = re.subn(r'(id: '+str(i)+r', icon: [^\n]*\n        contact: "[^"]+", route: )\[[^\n]*\n        placement: [^\n]+',
            lambda m:m[1]+json.dumps(routes[i])+',\n        placement: "'+title+'", job: "'+job+'",',text)
        assert n==1,i
    text = re.sub(r'(?m)^        dispatch: .*\n', "", text)
    start = text.index("        output:", text.index('        id: 6, icon:'))
    text = text[:start]+f"        dispatch: Some((2, {json.dumps(routes[-1])})),\n"+text[start:]
    path.write_text(text,encoding="utf8",newline="\n")
