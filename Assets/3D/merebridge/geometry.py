"""Read the two design studies and export self-contained glTF models."""

from copy import deepcopy
import json
import math
from pathlib import Path
import struct

import numpy as np

ASSETS = Path(__file__).resolve().parents[2]
STUDIES = ASSETS.parent / "Docs/Design/Merebridge"


def load(name):
    data = (STUDIES / (name + ".glb")).read_bytes()
    n = struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20:20+n]), data[28+n:]


def write(path, doc, data):
    doc.update(asset={"version": "2.0"}, scene=0,
               scenes=[{"nodes": list(range(len(doc["nodes"])))}],
               buffers=[{"byteLength": len(data)}])
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    data += bytes(-len(data) % 4)
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, 28+len(header)+len(data),
                                 len(header), b"JSON") + header +
                     struct.pack("<I4s", len(data), b"BIN\0") + data)


def array(source, index):
    doc, data = source
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    assert "byteStride" not in view
    dtype = {5126: "<f4", 5123: "<u2", 5125: "<u4", 5121: "u1"}[a["componentType"]]
    dim = {"SCALAR": 1, "VEC3": 3}[a["type"]]
    return np.frombuffer(data, dtype, a["count"]*dim, view.get("byteOffset", 0) +
                         a.get("byteOffset", 0)).reshape(-1, dim)


def extract(source, meshes, path):
    """Preserve all submeshes (including wheels), UVs and embedded textures."""
    doc, data = source
    out, seen, binary = {"nodes": []}, {}, bytearray()

    def copy(table, old):
        key = table, old
        if key in seen:
            return seen[key]
        new = deepcopy(doc[table][old])
        entries = out.setdefault(table, [])
        seen[key] = len(entries)
        entries.append(new)
        if table == "meshes":
            for p in new["primitives"]:
                p["attributes"] = {k: copy("accessors", v) for k, v in p["attributes"].items()}
                p["indices"] = copy("accessors", p["indices"])
                p["material"] = copy("materials", p["material"])
        elif table == "materials":
            texture = new["pbrMetallicRoughness"].get("baseColorTexture")
            if texture:
                texture["index"] = copy("textures", texture["index"])
        elif table == "textures":
            new["source"] = copy("images", new["source"])
            new["sampler"] = copy("samplers", new["sampler"])
        elif table in ("images", "accessors"):
            new["bufferView"] = copy("bufferViews", new["bufferView"])
        elif table == "bufferViews":
            start = new.get("byteOffset", 0)
            binary.extend(bytes(-len(binary) % 4))
            new["byteOffset"] = len(binary)
            binary.extend(data[start:start+new["byteLength"]])
        return seen[key]

    for i in sorted(meshes):
        out["nodes"].append({"mesh": copy("meshes", i)})
    write(path, out, binary)
    return np.vstack([array(source, p["attributes"]["POSITION"]) for i in meshes
                      for p in doc["meshes"][i]["primitives"]])


def transform(node):
    x, y, z, w = node.get("rotation", [0, 0, 0, 1])
    cross = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return (np.eye(3) + 2*w*cross + 2*cross@cross) * node.get("scale", [1]*3)


def yaw(node):
    x, y, z, w = node.get("rotation", [0, 0, 0, 1])
    assert abs(x)+abs(z) < .001
    return math.degrees(2 * math.atan2(y, w))


def color(doc, node):
    p = doc["meshes"][node["mesh"]]["primitives"][0]
    return doc["materials"][p["material"]]["name"].split(".")[0]


def architecture(source, blocks, path):
    """Batch the study's static masonry and paving into one vertex-coloured mesh."""
    doc, _ = source
    vertices, normals, colors, indices = [], [], [], []
    count = 0
    for node in blocks:
        matrix = transform(node)
        for p in doc["meshes"][node["mesh"]]["primitives"]:
            attrs = p["attributes"]
            v = array(source, attrs["POSITION"]) @ matrix.T + node.get("translation", [0]*3)
            n = array(source, attrs["NORMAL"]) @ np.linalg.inv(matrix)
            if color(doc, node) == "e5bc78":
                # Conform the edges as well as the centre of each bend to the hillside.
                top = array(source, attrs["POSITION"])[:, 1] > 0
                v[:, 1] = np.clip((-30-v[:, 2])*.28, 0, 7) + np.where(top, .016, -.18)
                n[top & (n[:, 1] > .5)] = [0, 1, .28 if -55 < v[:, 2].mean() < -30 else 0]
            vertices.append(v)
            normals.append(n/np.linalg.norm(n, axis=1)[:, None])
            rgb = doc["materials"][p["material"]]["pbrMetallicRoughness"]["baseColorFactor"]
            colors.append(np.tile(rgb, (len(v), 1)))
            indices.append(array(source, p["indices"]).astype("uint32")+count)
            count += len(v)
    binary = bytearray()
    views, accessors = [], []
    for i, (parts, kind) in enumerate(zip([vertices, normals, colors, indices],
                                          ["VEC3", "VEC3", "VEC4", "SCALAR"])):
        data = np.vstack(parts).astype("<u4" if i == 3 else "<f4")
        views.append(dict(buffer=0, byteOffset=len(binary), byteLength=data.nbytes))
        binary.extend(data.tobytes())
        a = dict(bufferView=i, componentType=5125 if i == 3 else 5126, count=len(data), type=kind)
        if i == 0:
            a.update(min=data.min(0).tolist(), max=data.max(0).tolist())
        accessors.append(a)
    primitive = dict(attributes=dict(POSITION=0, NORMAL=1, COLOR_0=2), indices=3, material=0)
    write(path, dict(nodes=[dict(mesh=0)], meshes=[dict(primitives=[primitive])],
                     materials=[dict(doubleSided=True, pbrMetallicRoughness=dict(metallicFactor=0))],
                     accessors=accessors, bufferViews=views), binary)
    return np.vstack(vertices)
