"""Contact paths for the two lighter Halcyon bodies, in world space."""

from math import pi, sin, cos, degrees, asin
from mathutils import Vector
from march import translated, pivot, solve


def swing(phase, duty, stride):
    u = max(0, (phase - duty) / (1 - duty))
    smooth = u * u * (3 - 2 * u)
    return stride * (phase - 0.5 * duty - smooth), sin(pi * u) ** 2, u


def charge(clip, frame, duration, rest):
    run = clip == "run"
    t = frame / duration
    a = 2 * pi * t
    distance = (6.5 if run else 1.24) * duration / 30
    duty = (4 if run else 17) / duration
    root = translated(z=-distance * t)
    bob = cos(2 * (a - pi * duty))
    low = -0.144 - 0.052 * bob if run else -0.048 - 0.024 * bob
    hip = root @ translated(0.034 * cos(a - pi * duty), low, 0)
    spine = hip @ pivot(rest["spine"], -28 if run else -5, "X")
    chest = spine @ pivot(rest["chest"], 7 * sin(a), "Y")
    pose = {
        "stage": root,
        "base": root,
        "hips": hip,
        "spine": spine,
        "chest": chest,
        "neck": chest @ pivot(rest["neck"], 17 if run else 5, "X"),
    }
    for i, tag in enumerate((".r", ".l")):
        sign = 1 - 2 * i
        phase = (t + 0.5 * i) % 1
        z, lift, u = swing(phase, duty, distance)
        h, k, heel, foot = [rest[name + tag] for name in ("thigh", "shin", "heel", "foot")]
        at = root @ translated(-0.07 * sign, lift * (0.331 if run else 0.222), z - foot.z)
        # Fold the rear ankle beneath the hock on the recovery stroke.
        pitch = degrees(asin((0.056 - 0.32 * z) / 0.294)) - 27
        rear = at @ pivot(foot, pitch, "X")
        pose["thigh" + tag], pose["shin" + tag] = solve(
            h, k, heel, hip @ h, rear @ heel, Vector((0.13 * sign, 0, -1))
        )
        pose["heel" + tag] = rear
        pose["foot" + tag] = at @ pivot(foot, -lift * (27 if run else 12), "X")
        arm = "arm" + tag
        fore = "fore" + tag
        pose[arm] = chest @ pivot(rest[arm], (-40 + 9 * sign * sin(a)) if run else -6 - 19 * sign * cos(a), "X")
        pose[fore] = pose[arm] @ pivot(rest[fore], -59 if run else 5 + 6 * sign * sin(a), "X")
    prev = hip
    for j in range(3):
        key = f"sash{j}"
        prev = (
            prev
            @ pivot(rest[key], (-24 if run else -6) + 7 * sin(2 * a - 0.7 * j), "X")
            @ pivot(rest[key], 6 * sin(a - 0.8 * j), "Z")
        )
        pose[key] = prev
    return pose


def scuttle(clip, frame, duration, rest):
    run = clip == "run"
    t = frame / duration
    a = 2 * pi * t
    distance = (8.5 if run else 1.38) * duration / 30
    root = translated(z=-distance * t)
    body = root @ translated(0.036 * sin(a), 0.059 * cos(2 * a + 0.51) if run else 0.029 * cos(4 * a), 0)
    hood = body @ pivot(rest["hood"], -12 + 3 * sin(2 * a) if run else 4 * sin(a), "X")
    pose = {
        "stage": root,
        "base": root,
        "body": body,
        "hood": hood,
        "plume": hood @ pivot(rest["plume"], 28 + 9 * sin(2 * a) if run else 7 * sin(a), "X"),
    }
    pose["pennon"] = pose["plume"] @ pivot(rest["pennon"], 10 * sin(2 * a - 0.8), "X")
    for i, tag in enumerate((".fore.r", ".aft.l", ".fore.l", ".aft.r")):
        phase = (t + (0.5 * (i // 2) if run else i * 0.25)) % 1
        z, lift, u = swing(phase, (4 if run else 27) / duration, distance)
        hip, elbow, knee = [rest[name + tag] for name in ("hip", "elbow", "knee")]
        toe = knee.normalized()
        toe.y = 0
        toe = toe.normalized() * (1.65 if "fore" in tag else 1.81)
        target = root @ (toe + Vector((0, lift * (0.433 if run else 0.295), z)))
        upper = body @ pivot(hip, -z * 26 * (1 if tag.endswith(".r") else -1), "Y")
        pose["hip" + tag] = upper
        pose["elbow" + tag], pose["knee" + tag] = solve(elbow, knee, toe, upper @ elbow, target)
    return pose
