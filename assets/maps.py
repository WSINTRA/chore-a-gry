# Renders the "as the game will see it" comparison for shipped models, from the files in
# game/assets/ alone (nothing is rebuilt or baked): left, the colour texture only, as before the
# maps; right, colour + normal map + roughness / metallic. Low sun, sky light. See assets/MAPS.md.
#
#   node harness/blender.mjs run assets/maps.py --port 9877 only=vardo,horse
#   node harness/blender.mjs run assets/maps.py --port 9877 only=horse colour=horse_bay.png label=bay
#   node harness/blender.mjs run assets/maps.py --port 9877 only=player cam=0.6,-1.4,1.4 at=0,0,1.2 lens=85 label=chest
#
# Writes assets/out/<name>_maps.png (or <name>_maps_<label>.png). Arguments: only=a,b (default: every
# model that has a <name>_n.png)  colour=<file in game/assets>  cam=x,y,z at=x,y,z lens=mm (Blender
# space: z up, people face -y; default a three-quarter view fitted to the model)  w= h=  sun=<degrees
# above the horizon>  label=
import sys, os, importlib, glob
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hwm
importlib.reload(hwm)

ARGS = globals().get("ARGS", {})
names = [s for s in str(ARGS.get("only", "")).split(",") if s]
if not names:
    names = sorted(os.path.basename(p)[:-6] for p in glob.glob(os.path.join(hwm.GAME, "*_n.png")) if os.path.exists(p[:-6] + ".hwm"))
view = None
if ARGS.get("cam"):
    xyz = lambda v: tuple(float(c) for c in str(v).split(","))
    view = ("view", xyz(ARGS["cam"]), xyz(ARGS.get("at", "0,0,1")), float(ARGS.get("lens", 50)))
hwm.reset()
result = {}
for n in names:
    grey = n.startswith(("person_", "prop_", "player"))
    result[n] = hwm.maps_preview(n, view, res=(int(ARGS.get("w", 900)), int(ARGS.get("h", 700))), ground=(0.22, 0.22, 0.23) if grey else (0.13, 0.2, 0.07),
                                 sun_elevation=float(ARGS.get("sun", 20)), label=ARGS.get("label") or None, colour=ARGS.get("colour") or None)
