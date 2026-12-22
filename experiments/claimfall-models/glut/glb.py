"""Read a local Blender export and add data without resampling its mesh or images."""

import json
import struct
import numpy as np


class Model:
    def __init__(self, path):
        with path.open("rb") as f:
            f.seek(12)
            n, tag = struct.unpack("<I4s", f.read(8))
            assert tag == b"JSON"
            self.data = json.loads(f.read(n))
            n, tag = struct.unpack("<I4s", f.read(8))
            assert tag == b"BIN\0"
            self.binary = bytearray(f.read(n))

    def view(self, data):
        buffers = self.data["bufferViews"]
        buffers.append(dict(buffer=0, byteOffset=len(self.binary), byteLength=len(data)))
        self.binary.extend(data)
        self.binary.extend(bytes(-len(data) % 4))
        return len(buffers) - 1

    def array(self, id):
        a = self.data["accessors"][id]
        v = self.data["bufferViews"][a["bufferView"]]
        assert a["componentType"] == 5126 and "byteStride" not in v
        width = {"VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]
        return np.frombuffer(
            self.binary, "<f4", a["count"] * width, v.get("byteOffset", 0) + a.get("byteOffset", 0)
        ).reshape(-1, width)

    def channel(self, values, kind):
        acc = self.data["accessors"]
        data = np.asarray(values, "<f4")
        entry = dict(bufferView=self.view(data.tobytes()), componentType=5126, count=len(values), type=kind)
        if kind == "SCALAR":
            entry.update(min=[float(data.min())], max=[float(data.max())])
        acc.append(entry)
        return len(acc) - 1

    def save(self, path):
        self.data["buffers"][0]["byteLength"] = len(self.binary)
        encoded = json.dumps(self.data, separators=(",", ":")).encode()
        encoded += b" " * (-len(encoded) % 4)
        tmp = path.with_suffix(".tmp")
        with tmp.open("wb") as f:
            f.write(struct.pack("<4sIII4s", b"glTF", 2, 28 + len(encoded) + len(self.binary), len(encoded), b"JSON"))
            f.write(encoded)
            f.write(struct.pack("<I4s", len(self.binary), b"BIN\0"))
            f.write(self.binary)
        tmp.replace(path)
