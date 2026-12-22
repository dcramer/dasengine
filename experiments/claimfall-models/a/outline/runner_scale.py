from _runner import *

with stage("nipper",1.12):
    runner()
with stage("nipper-scale",1.9):
    runner()
    scale_figure((1.166,0,1.05),-42)
