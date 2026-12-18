"""The woman in the hall, a bust in a dark jersey. Bones are in woman.model."""

from das_people import *

skeleton("../models/woman.model")
wear_size(0.6)

WOOL = cloth((0.030, 0.045, 0.062), rough=0.92, dirt=0.05, thread=0.0030, folds=0.0015)

with asset("woman", triangles=34000):
    person(tone=(0.50, 0.290, 0.200), red=0.55, iris=(0.060, 0.105, 0.050), hair_color=(0.060, 0.026, 0.013), mouth=(0.40, 0.105, 0.100), strong=0.0,
           age=0.12, nose=0.80, lips=1.25, stubble=0.0, brows=0.75, lashes=1.0, hair="../models/woman.hair", hairs=8000, grows=full_hair, seed=4)
    with skin("cloth"), bone("chest"):
        forms = [
            limb((-0.145, 1.425, 0.030), (0.145, 1.425, 0.030), 0.050, 0.050),
            ball((0.300, 0.330, 0.200), at=(0, 1.370, 0.020)),
            ball((0.360, 0.200, 0.170), at=(0, 1.395, 0.028)),
            limb((0, 1.440, 0.030), (0, 1.570, 0.022), 0.062, 0.051),
            *(limb((x * 0.030, 1.520, 0.030), (x * 0.140, 1.440, 0.030), 0.034, 0.040) for x in (1, -1)),
        ]
        jersey = merge(forms, soft=0.045, voxel=0.004, stuff=WOOL)
        # Flat below, where it stands.
        cut(jersey, box((0.60, 0.20, 0.40), at=(0, 1.215, 0.02), round=0), round=0.003, steps=2)
    with skin("cloth"), bone("neck"):
        # A rolled collar, higher behind.
        for y, wide in ((1.585, 0.0535), (1.598, 0.0545), (1.611, 0.0530)):
            ring_ = [(wide * math.sin(i * math.pi / 12), y + 0.006 * math.cos(i * math.pi / 12), 0.021 + wide * 1.02 * math.cos(i * math.pi / 12)) for i in range(25)]
            join([limb(a, b, 0.0082, 0.0082, sides=14, stuff=WOOL) for a, b in zip(ring_, ring_[1:])])
