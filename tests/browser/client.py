"""Small data-only Java 1.21 archive for the synthetic 3D browser tests."""

import json
import struct
import sys
import zlib
from zipfile import ZipFile


def checks(color):
    """Draw an 8 × 8 checkerboard with two shades and an optional alpha."""
    rgba = bytes.fromhex(color)
    if len(rgba) == 3:
        rgba += b"\xff"
    dark = bytes(c * 2 // 3 for c in rgba[:3]) + rgba[3:]
    rows = (b"\x00" + (rgba + dark) * 4 + b"\x00" + (dark + rgba) * 4) * 4

    def chunk(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

    header = struct.pack(">2I5B", 8, 8, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def box(low=(0, 0, 0), high=(16, 16, 16)):
    faces = {}
    for i, side in enumerate(("west", "east", "down", "up", "north", "south")):
        faces[side] = {"texture": "#all"}
        axis, positive = divmod(i, 2)
        if (positive and high[axis] == 16) or (not positive and low[axis] == 0):
            faces[side]["cullface"] = side
    return {"from": low, "to": high, "faces": faces}


def write_client(path):
    with ZipFile(path, "x") as jar:
        def put(key, value):
            jar.writestr(key + ".json", json.dumps(value))

        def asset(key, value):
            put("assets/minecraft/" + key, value)

        def texture(key, color):
            jar.writestr("assets/minecraft/textures/" + key + ".png", checks(color))

        put("version", {"id": "1.21", "world_version": 3953})
        put("data/minecraft/recipe/stone", {
            "type": "minecraft:smelting", "ingredient": {"item": "minecraft:cobblestone"},
            "result": {"id": "minecraft:stone", "count": 1},
        })
        blocks = {
            "stone": "89919a", "gold_block": "faca35", "oak_planks": "d89238",
            "cobblestone": "655e97", "stone_bricks": "af6460", "glass": "97dcf3a0",
            "stone_brick_slab": "dd7684", "stone_brick_stairs": "d88861",
            "stone_brick_wall": "ae4c43", "short_grass": "78bb46",
        }
        shapes = {
            "stone_brick_slab": [box(high=(16, 8, 16))],
            "stone_brick_wall": [box((4, 0, 4), (12, 16, 12)), box((0, 0, 6), (16, 10, 10))],
            "short_grass": [box((4, 0, 4), (12, 7, 12))],
        }
        language = {}
        for name, color in blocks.items():
            language["block.minecraft." + name] = name.replace("_", " ").title()
            model = "block/" + name
            texture(model, color)
            parts = shapes.get(name, [box()])
            variants = {"": {"model": model}}
            if name == "stone_brick_stairs":
                # The picker hits the lower half in Wand and the upper half in Saves.
                parts = [box(high=(16, 8, 16)), box((8, 8, 0))]
                variants = {
                    f"half={half},facing={facing}": {"model": model, "x": x, "y": i * 90}
                    for half, x in (("bottom", 0), ("top", 180))
                    for i, facing in enumerate(("east", "south", "west", "north"))
                }
            asset("blockstates/" + name, {"variants": variants})
            asset("models/" + model, {"textures": {"all": model}, "elements": parts})
            asset("models/item/" + name, {"parent": model})

        texture("block/water_still", "b6c6e8ac")
        texture("block/birch_planks", "eab283")
        texture("block/item_frame", "7c3522")
        for name, color in (("item_frame", "ce7341"), ("diamond", "60c1c8")):
            language["item.minecraft." + name] = name.replace("_", " ").title()
            texture("item/" + name, color)
            asset("models/item/" + name, {"textures": {"layer0": "item/" + name}})
        asset("lang/en_us", language)


if __name__ == "__main__":
    write_client(sys.argv[1])
