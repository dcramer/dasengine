"""Select authored roots from the plain equipment exports before running cargo das import."""
import json
from pathlib import Path
import struct
import sys


def extract(folder, library, name, omit=()):
    data = (folder / f"{library}.glb").read_bytes()
    size, kind = struct.unpack_from("<II", data, 12)
    if kind != 0x4E4F534A:
        raise ValueError(f"Expected JSON first in {library}.glb. Use the plain export.")
    scene = json.loads(data[20:20 + size])
    nodes = scene["nodes"]
    roots = {node["name"]: i for i, node in enumerate(nodes)}
    # Preserve local transforms beneath each moving joint. Empty nodes are
    # attachment frames. The Rust rig uses those frames from gear.json.
    scene["scenes"] = [{"nodes": [roots[name]]}]
    scene["scene"] = 0
    for node in nodes:
        if "children" in node:
            node["children"] = [i for i in node["children"] if nodes[i]["name"] not in omit]
    chunk = json.dumps(scene, separators=(",", ":")).encode()
    chunk += b" " * (-len(chunk) % 4)
    payload = struct.pack("<II", len(chunk), kind) + chunk + data[20+size:]
    Path(name + ".glb").write_bytes(struct.pack("<4sII", b"glTF", 2, 12+len(payload)) + payload)


if __name__ == "__main__":
    source = Path(sys.argv[1])
    extract(source, "mounts", "dobBase", ["dobBase_ra"])
    extract(source, "mounts", "dobBase_ra")
    extract(source, "tubes", "dob", ["dob_cap"])
    extract(source, "optics", "finder850")
    extract(source, "optics", "e32")
