"""Asteroids. Each is about one metre in radius, and the game makes it as large as it wants. Their round form is what one bumps
into, so craters go in and nothing sticks out far."""

from das_art import *
import random


def rock(name, seed, size, tone, craters):
    chance = random.Random(seed)

    def way():
        while True:
            v = Vector([chance.uniform(-1, 1) for _ in range(3)])
            if 0.1 < v.length < 1:
                return v.normalized()

    with asset(name, triangles=26000):
        lumps = [ball([s * 1.86 for s in size])]
        for _ in range(9):
            at, big = way(), chance.uniform(0.75, 1.25)
            lumps.append(ball([big * chance.uniform(0.8, 1.2) for _ in range(3)],
                              at=[at[i] * size[i] * (0.93 - big * 0.42) for i in range(3)]))
        body = merge(lumps, soft=0.05, voxel=0.016, stuff=up_close(stone(tone, seed=seed), "rock"))
        # Old hits, from large to small. Each is a bowl with a rim that was thrown up around it.
        for i in range(craters):
            wide = 0.50 * (1 - i / craters) ** 2.2 + 0.05
            crater(body, way(), wide, deep=chance.uniform(0.20, 0.34), worn=chance.uniform(0.0, 0.7))
        rough_up(body, 0.050, 0.55, seed=seed, detail=8)
        rough_up(body, 0.012, 0.09, seed=seed + 1, detail=8)


wear_size(20)
rock("rock1", 3, (1.00, 0.88, 0.94), (0.34, 0.31, 0.28), 46)
rock("rock2", 8, (1.02, 0.80, 0.86), (0.27, 0.26, 0.26), 60)
rock("rock3", 21, (0.96, 0.92, 0.82), (0.40, 0.32, 0.25), 38)
