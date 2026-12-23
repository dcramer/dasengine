"""Small synthetic probes for the shared sculpt tools. No pack or Blender needed."""

import unittest
from types import SimpleNamespace
from unittest.mock import patch

import numpy as np
from PIL import Image
from wear import binding, contract, dry, fracture, notch, scar
from wear_maps import sheet, tile_uv, transfer


class TestWear(unittest.TestCase):
    def test_cut_after_loft_reaches_export(self):
        import graft

        with (
            patch.object(graft, "parts", []),
            patch.object(graft, "bones", {"hat": None}),
        ):
            brim = graft.oval("hat", "ochre", (0, 0, 0), (0.16, 0.013, 0.116))
            brim[:, :, 2] += 0.04
            np.testing.assert_array_equal(graft.parts[0][2], brim)

    def test_tooth_marks(self):
        offsets = np.array([-0.1, -0.025, 0, 0.025, 0.1])
        lip = notch(offsets, 0.05, 0.04, skew=0.19)
        self.assertTrue(lip[0] == lip[-1] == 0)
        self.assertTrue(0 < lip[1] < lip[3] < lip[2] < 0.04)
        pull, sink = contract(offsets, 0.025, 0.012)
        np.testing.assert_allclose(pull, -pull[::-1])
        self.assertTrue(sink[2] < sink[1] and pull[1] > 0)

    def test_preserve_fracture_root(self):
        base = np.array([[0.01, 0, 0], [0.2, 0, 0], [0.3, 0, 0.21]])
        fracture(base, [0.1, 0, 0], [3, 0, 0], 0.02, 0.1)
        np.testing.assert_allclose(
            base, [[0.01, 0, 0], [0.128, 0, 0], [0.138, 0, 0.21]]
        )

    def test_bank_and_wire(self):
        paths = []

        def draw(_bone, _mat, path, radii, *args):
            self.assertTrue(np.all(np.isfinite(path)) and np.all(np.array(radii) > 0))
            paths.append(np.array(path))

        x, y, z = np.eye(3)
        scar(draw, "arm", np.linspace(x, y, 7), 0.02, z, x)
        self.assertLess(paths[0][3, 2], 0)
        self.assertGreater(paths[1][3, 2], 0)
        binding(draw, "arm", x, 0.01 * z, 0.1 * x, 0.1 * y, 4, 0.002)
        np.testing.assert_allclose(paths[-4][-1] - paths[-4][0], 0.04 * z, atol=1e-9)

    def test_healing_follows_both_sides_of_uv_seam(self):
        # Two neighbouring triangles occupy separate halves of a chart.
        points = np.array(
            [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0]]
        )
        uv = np.array(
            [[0.1, 0.1], [0.4, 0.1], [0.1, 0.9], [0.9, 0.1], [0.6, 0.9], [0.9, 0.9]]
        )
        model = SimpleNamespace(
            data={
                "accessors": [{"componentType": 5123, "count": 6, "bufferView": 0}],
                "bufferViews": [{"byteOffset": 0}],
                "materials": [{}],
            },
            binary=np.arange(6, dtype="<u2").tobytes(),
            array=lambda i: uv,
        )
        primitive = {"attributes": {"TEXCOORD_0": 0}, "material": 0, "indices": 0}

        def mask(p):
            return np.clip((p[:, 1] - 0.25) * 3, 0, 1)

        with (
            patch("wear_maps.maps", return_value=[0]),
            patch("wear_maps.image", return_value=Image.new("RGB", (100, 100))),
            patch("wear_maps.replace") as write,
        ):
            transfer(model, primitive, points, mask, (200, 60, 40))
        out = np.array(write.call_args.args[2])
        self.assertEqual(out[70, 13, 0], 144)
        self.assertEqual(out[70, 85, 0], 144)
        self.assertFalse(out[15].any())
        self.assertFalse(out[:, 50].any())

    def test_gutter_and_film(self):
        colours = [(15, 45, 60), (48, 3, 0), (2, 8, 81), (17, 91, 28)]
        atlas = np.asarray(sheet([Image.new("RGB", (8, 8), rgb) for rgb in colours]))
        for i, c in enumerate(colours):
            pixels = tile_uv(np.array([[0, 0], [1, 1]]), i) * 1024
            for x, y in pixels.astype(int):
                np.testing.assert_array_equal(atlas[y - 10, x - 10], c)
                np.testing.assert_array_equal(atlas[y + 10, x + 10], c)
        r = np.linspace(0, 1, 256)
        np.testing.assert_array_equal(r, dry(r, 0))
        self.assertTrue(np.all(np.diff(dry(r)) >= 0))
        self.assertGreater(dry(0.32), 0.62)


if __name__ == "__main__":
    unittest.main()
