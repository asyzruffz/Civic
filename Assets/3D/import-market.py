"""Import the models used by the market courtyard from a local Kenney library."""
import argparse
import json
from pathlib import Path
import shutil
import struct


FILES = {
    "shop-corner.glb": ("City Kit - Commercial", "GLB format", "building-a.glb", "shops.png"),
    "shop-front.glb": ("City Kit - Commercial", "GLB format", "building-b.glb", "shops.png"),
    "shop-low.glb": ("City Kit - Commercial", "GLB format", "building-c.glb", "shops.png"),
    "workshop.glb": ("City Kit - Industrial", "GLB format", "building-d.glb", "industry.png"),
    "townhouse.glb": ("City Kit - Suburban", "GLB format", "building-type-r.glb", "homes.png"),
    "parked-sedan.glb": ("Car Kit", "GLB format", "sedan.glb", "vehicles.png"),
    "delivery-van.glb": ("Car Kit", "GLB format", "van.glb", "vehicles.png"),
    "market-parasol.glb": ("City Kit - Commercial", "GLB format", "detail-parasol-a.glb", "shops.png"),
    "street-lamp.glb": ("City Kit - Roads", "GLB format", "light-curved.glb", "street.png"),
    "park-bench.glb": ("Furniture Kit", "GLTF format", "bench.glb", None),
    "shade-tree.glb": ("Nature Kit", "GLTF format", "tree_default.glb", None),
    "market-sign.glb": ("Nature Kit", "GLTF format", "sign.glb", None),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Kenney library root")
    args = parser.parse_args()
    destination = Path(__file__).resolve().parent / "market"
    (destination / "textures").mkdir(parents=True, exist_ok=True)
    for output, (kit, folder, source, texture) in FILES.items():
        root = args.source / kit
        if "CC0" not in (root / "License.txt").read_text():
            raise ValueError(f"Expected CC0 license: {kit}")
        path = root / "Models" / folder / source
        data = path.read_bytes()
        magic, version, total = struct.unpack_from("<4sII", data)
        if (magic, version, total) != (b"glTF", 2, len(data)):
            raise ValueError(f"Invalid GLB: {path}")
        size, kind = struct.unpack_from("<I4s", data, 12)
        if kind != b"JSON":
            raise ValueError(f"Missing JSON chunk: {path}")
        model = json.loads(data[20:20 + size])
        for image in model.get("images", []):
            if "uri" in image:
                if not texture or image["uri"] != "Textures/colormap.png":
                    raise ValueError(f"Unexpected image dependency: {path}")
                shutil.copyfile(path.parent / image["uri"], destination / "textures" / texture)
                image["uri"] = f"textures/{texture}"
        encoded = json.dumps(model, separators=(",", ":")).encode()
        encoded += b" " * (-len(encoded) % 4)
        payload = struct.pack("<I4s", len(encoded), b"JSON") + encoded + data[20 + size:]
        (destination / output).write_bytes(struct.pack("<4sII", b"glTF", 2, len(payload) + 12) + payload)


if __name__ == "__main__":
    main()
