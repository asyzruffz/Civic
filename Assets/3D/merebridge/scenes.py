"""Author reusable model scenes and local, independently editable collision boxes."""

import json
import re
from collections import defaultdict

import numpy as np

from geometry import ASSETS, extract, yaw

SCENES = ASSETS / "Scenes"
VISUALS = SCENES / "visuals.json"
catalog = {k: v for k, v in json.loads(VISUALS.read_text(encoding="utf-8-sig")).items()
           if v["behavior"] == "character"}
models = {}
scenes = {}


def slug(s):
    return re.sub("[^a-z0-9]+", "-", re.sub("([a-z])([A-Z])", r"\1-\2", s).lower()).strip("-")


def vec(v):
    return "(" + ", ".join(str(round(float(x), 5)) for x in v) + ")"


def bounds(center, size):
    return f"(offset: {vec(center)}, half_size: {vec(np.array(size)/2)})"


class Scene:
    def __init__(self, key):
        assert key not in scenes, key
        scenes[key] = self
        self.key = key
        self.items = {}
        self.refs = []
        self.boxes = []
        self.doors = []
        self.imported_model = False

    def add(self, name, pos=(0, 0, 0), angle=0, scale=(1, 1, 1), **components):
        assert name not in self.items, (self.key, name)
        placement = f"(translation: {vec(pos)}, rotation_degrees: {vec((0, angle, 0))}, scale: {vec(scale)})"
        self.items[name] = dict(LocalId=f'("{name}")', Placement=placement, **components)

    def link(self, key, pos=(0, 0, 0), angle=0, scale=(1, 1, 1), name=None, **components):
        self.refs.append((key, pos, angle, scale))
        self.add(name or f"{key.split('.')[-1]}-{len(self.refs)}", pos, angle, scale,
                 SceneRef=f'(key: "{key}")', **components)

    def place(self, model, pos, angle=0, scale=None, **components):
        key, standard, _, _ = models[model]
        self.link(key, pos, angle, np.array(scale)/standard if scale is not None else [1]*3, **components)

    def box(self, center, size, angle=0, name=None):
        self.boxes.append((center, size, angle))
        self.add(name or f"solid-{len(self.boxes)}", center, angle, SolidBox=bounds([0]*3, size))

    def model(self, path, scale, vertices, fade=False):
        lo, hi = vertices.min(0), vertices.max(0)
        catalog[self.key] = dict(behavior="model", model=dict(
            path=path.relative_to(ASSETS).as_posix(), scale=round(scale, 6), occluder=bool(fade)))
        extra = {"OcclusionBounds": bounds((hi+lo)*.5, hi-lo)} if fade else {}
        self.add("mesh", VisualKey=f'("{self.key}")', **extra)

    def door(self, key, title, pos, outside, angle=0):
        self.doors.append((pos, key, outside))
        kind = "entry" if outside else "exit"
        self.add(kind+"-"+key, pos, angle if outside else 180, VisualKey=f'("doors.{kind}")',
                 Doorway=f'(pair: "{key}", name: "{title}", exit: {str(not outside).lower()})')

    def save(self):
        pieces = self.key.split(".")
        file = SCENES / pieces[0].capitalize() / "/".join(pieces[1:])
        # The editor owns subsequent collider and street plan edits.
        if (self.imported_model or self.key in ("districts.street-plan", "models.street.zebra-crossing")) and file.with_suffix(".scn.ron").exists():
            return
        file.parent.mkdir(parents=True, exist_ok=True)
        lines = ["(", "  resources: {},", "  entities: {"]
        info = dict(SceneInfo=f'(key: "{self.key}", version: 1)')
        for i, components in enumerate([info, *self.items.values()]):
            lines.append(f"    {4294967295-i}: (components: {{")
            lines.extend(f'      "civic::scene::{k}": {v},' for k, v in components.items())
            lines.append("    }),")
        lines.extend(["  },", ")", ""])
        file.with_suffix(".scn.ron").write_text("\n".join(lines), encoding="utf8", newline="\n")


def category(name):
    kit, item = name.split("/")
    if item.startswith("building"):
        return "buildings/" + {"C": "commercial", "I": "industrial", "S": "residential"}[kit]
    if kit == "N":
        return "nature/" + ("trees" if item.startswith("tree") else
                            "rocks" if item.startswith("rock") else "outdoors")
    return {"F": "furniture", "V": "vehicles", "I": "freight", "C": "street", "R": "street"}[kit]


def fit(scene, name, vertices, triangles):
    lo, hi = vertices.min(0), vertices.max(0)
    if name.startswith(("N/tree", "R/light")):
        base = vertices[vertices[:, 1] < hi[1]*.07]
        lo, upper = base.min(0), base.max(0)
        hi[[0, 2]] = upper[[0, 2]]
    if name == "I/water-tower":
        for x in [-1, 1]:
            for z in [-1, 1]:
                scene.box([2.65*x, 3, 2.35*z], [1.9, 6, 1.7])
        scene.box([0, 11.5, 0], [7, 13, 7], name="tank")
        return
    if name.startswith(("N/rock", "S/building", "I/building", "C/building", "V/")):
        # Clip the low part of each triangle against X slices. Adjacent slices
        # merge when the facade is flat. This keeps recessed wings walkable.
        limit = hi[1] if name.startswith("N/rock") else 1.84
        faces = triangles[triangles[:, :, 1].min(1) <= limit]
        a, b = faces.reshape(-1, 3), np.roll(faces, 1, axis=1).reshape(-1, 3)
        cross = (a[:, 1] <= limit) != (b[:, 1] <= limit)
        u, v = a[cross], b[cross]
        cut = u + (v-u)*((limit-u[:, 1])/(v[:, 1]-u[:, 1]))[:, None]
        a = np.vstack([a[a[:, 1] <= limit], cut])
        lines = np.vstack([faces, cut.reshape(-1, 2, 3)[:, [0, 1, 0]]])
        u, v = lines.reshape(-1, 3), np.roll(lines, 1, axis=1).reshape(-1, 3)
        slices = np.linspace(a[:, 0].min(), a[:, 0].max(), 8 if name.startswith("N/rock") else 6)
        bands = []
        for left, right in zip(slices, slices[1:]):
            pts = [a[(a[:, 0] >= left) & (a[:, 0] <= right), 2]]
            for bound in [left, right]:
                mask = (u[:, 0] <= bound) != (v[:, 0] <= bound)
                p, q = u[mask], v[mask]
                t = (bound-p[:, 0])/(q[:, 0]-p[:, 0])
                edge = p+(q-p)*t[:, None]
                pts.append(edge[edge[:, 1] <= limit+.0001, 2])
            z = np.concatenate(pts)
            if not len(z):
                continue
            near, far = z.min(), z.max()
            if bands and max(abs(near-bands[-1][2]), abs(far-bands[-1][3])) < .12:
                left, _, prev, end = bands.pop()
                near, far = min(near, prev), max(far, end)
            bands.append((left, right, near, far))
        for x, X, z, Z in bands:
            scene.box([(x+X)/2, (lo[1]+hi[1])/2, (z+Z)/2],
                      [X-x, hi[1]-lo[1], max(.01, Z-z)])
        return
    scene.box((lo+hi)/2, hi-lo, name="body")


def import_models(source):
    from geometry import array
    doc, _ = source
    parts = defaultdict(set)
    scales = {}
    for node in doc["nodes"]:
        name = node["name"].split(".")[0]
        if "/" in name and "mesh" in node and name not in models:
            parts[name].add(node["mesh"])
            scales.setdefault(name, node.get("scale", [1])[0])
    for name, meshes in sorted(parts.items()):
        relative = category(name)+"/"+slug(name.split("/")[1])
        scene = Scene("models."+relative.replace("/", "."))
        scene.imported_model = True
        path = ASSETS / "3D" / (relative+".glb")
        scale = scales[name]
        vertices = extract(source, meshes, path)*scale
        triangles = np.vstack([array(source, p["attributes"]["POSITION"])[
            array(source, p["indices"]).reshape(-1, 3)] for m in sorted(meshes)
            for p in doc["meshes"][m]["primitives"]])*scale
        scene.model(path, scale, vertices, vertices[:, 1].max() > 2.1)
        fit(scene, name, vertices, triangles)
        if len(scene.boxes) == 1:
            pos, size, _ = scene.boxes[0]
            scene.items.popitem()
            scene.items["mesh"]["SolidBox"] = bounds(pos, size)
        models[name] = scene.key, scale, vertices.min(0), vertices.max(0)


def split(doc, parent):
    blocks, placements = [], {}
    for index in parent["children"]:
        n = doc["nodes"][index]
        name = n["name"].split(".")[0]
        if "/" not in name:
            blocks.append(n)
        else:
            pos = tuple(n.get("translation", [0]*3))
            scale = tuple(n.get("scale", [1]*3))
            placements[name, pos, yaw(n), scale] = None
    return blocks, list(placements)
