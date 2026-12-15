"""Import the player character and compatible locomotion assets from a local Kenney library."""
import argparse
import json
from pathlib import Path
import shutil
import struct


def read_glb(path):
    data = path.read_bytes()
    magic, version, length = struct.unpack_from("<4sII", data)
    if (magic, version, length) != (b"glTF", 2, len(data)):
        raise ValueError(f"Invalid GLB: {path}")
    size, kind = struct.unpack_from("<I4s", data, 12)
    if kind != b"JSON":
        raise ValueError(f"Missing JSON chunk: {path}")
    return json.loads(data[20:20 + size]), data[20 + size:]


def write_glb(path, document, binary):
    encoded = json.dumps(document, separators=(",", ":")).encode()
    encoded += b" " * (-len(encoded) % 4)
    payload = struct.pack("<I4s", len(encoded), b"JSON") + encoded + binary
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, len(payload) + 12) + payload)


def skeleton_paths(document):
    paths = {}

    def visit(index, path):
        node = document["nodes"][index]
        path = (*path, node["name"])
        paths[index] = path
        for child in node.get("children", []):
            visit(child, path)

    for root in document["scenes"][0]["nodes"]:
        visit(root, ())
    return paths


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Animated Characters Protagonists source directory")
    args = parser.parse_args()
    if "CC0" not in (args.source / "License.txt").read_text():
        raise ValueError("Expected source license to identify CC0")
    destination = Path(__file__).resolve().parent / "characters"
    model, binary = read_glb(args.source / "Models/GLB format/character-medium.glb")
    for node in model["nodes"]:
        if node.get("mesh") is not None:
            node["name"] = "PlayerCharacter"
    for mesh in model["meshes"]:
        mesh["name"] = "PlayerCharacter"
    paths = set(skeleton_paths(model).values())
    model["images"] = [{"uri": "textures/adventurer.png"}]
    model["textures"] = [{"source": 0}]
    model["materials"][0]["pbrMetallicRoughness"] = {
        "baseColorTexture": {"index": 0}, "metallicFactor": 0, "roughnessFactor": 1,
    }
    for mesh in model["meshes"]:
        for primitive in mesh["primitives"]:
            primitive["attributes"].pop("COLOR_1", None)
    write_glb(destination / "player-character.glb", model, binary)
    (destination / "textures").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(args.source / "Skins/adventurer.png", destination / "textures/adventurer.png")
    for name in ("idle", "walk", "run"):
        clip, binary = read_glb(args.source / f"Animations/GLB format/{name}.glb")
        if clip["animations"][1]["name"].lower() != name:
            raise ValueError(f"Expected Animation1 to contain {name}, after the targeting pose")
        clip_paths = skeleton_paths(clip)
        for channel in clip["animations"][1]["channels"]:
            if clip_paths[channel["target"]["node"]] not in paths:
                raise ValueError(f"Animation skeleton does not match player character: {name}")
        # Animation-only runtime files avoid loading duplicate reference meshes/materials.
        for field in ("meshes", "materials", "skins"):
            clip.pop(field, None)
        for node in clip["nodes"]:
            node.pop("mesh", None)
            node.pop("skin", None)
        write_glb(destination / f"animations/{name}.glb", clip, binary)


if __name__ == "__main__":
    main()
