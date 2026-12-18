"""The head of the keeper, sixty years old. Bones and spots are in keeper.model."""

from das_people import *

skeleton("../models/keeper.model")
wear_size(0.6)

with asset("keeper-head", triangles=30000):
    person(hair="../models/keeper.hair")
