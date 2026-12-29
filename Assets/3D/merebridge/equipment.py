"""Small low-poly work pieces and purpose-built tabletop equipment."""

from scenes import Scene, catalog
from interiors import primitive

INK, PAPER, GOLD, RED, MINT = "233448", "fff4d8", "ffb332", "ed5751", "4ae1b3"
COLORS = ["387fc1","ab569e","dd6939","288671","6872bf","b64e55","269aa9","996339"]


def part(x,y,z,w,h,d,paint):
    return primitive([w,h,d], [x,y,z], [int(paint[i:i+2],16)/255 for i in (0,2,4)])


def model(key, pieces):
    scene = Scene("models.work."+key)
    catalog[scene.key] = dict(behavior="cuboids", primitives=pieces)
    scene.add("mesh", VisualKey=f'("{scene.key}")')
    return scene


def item(name):
    base = {
        "labels":"74bdb4", "forms":"e1d199", "portions":"d86a44", "fasteners":"94a8be",
        "script-case":"904659", "supply-crate":"a77544",
        "satchel":"d78b43", "mic-kit":"3676bd", "parcel":"bc8146", "tagged-parcel":"c3925a",
        "keyboard":"494369","script":"b85266","sign":"29879e","stencil":"e28135","slip":"71b5c5",
        "ticket":"ea7757","proof":"569076","map":"4197ba","folder":"e4a235","mat":"bb668b",
        "radio":"37475c","module":"3c9897","recorder":"59618b","beacon":"1b9f97",
        "produce":"d19a52","tray":"418fad","meal":"b14d39","tape":"333852","film":"9e526f",
        "crown":"eeb129","post":"ee6b3c","microphone":"282f46",
    }[name]
    def b(x,y,z,w,h,d,c=base):
        parts.append(part(x,y,z,w,h,d,c))
    parts = []
    if name in ("script-case","supply-crate"):
        w,h=(.94,.57) if name=="supply-crate" else (.73,.28)
        b(0,h/2,0,w,h,.44)
        for x in [-w*.32,w*.32]:
            b(x,h/2,0,.08,h+.02,.465,INK)
        b(0,h,.0,.18,.045,.16,GOLD)
        b(0,h*.55,.228,.23,.14,.018,PAPER)
    elif name=="fasteners":
        b(0,.055,0,.37,.11,.29,INK)
        for x in [-.1,0,.1]:
            b(x,.145,0,.065,.13,.08)
            b(x,.21,0,.085,.025,.1,GOLD)
    elif name=="portions":
        for x in [-.1,.1]:
            b(x,.1,0,.17,.2,.22)
            b(x,.22,0,.18,.04,.23,MINT)
            b(x,.09,.12,.12,.06,.02,PAPER)
    elif name in ("satchel","mic-kit"):
        b(0,.14,0,.53,.28,.29)
        b(0,.22,.15,.54,.11,.035,INK)
        for x in (-.16,.16):
            b(x,.16,.17,.055,.17,.03,GOLD)
            b(x,.325,0,.04,.09,.05,INK)
        b(0,.38,0,.36,.035,.05,INK)
    elif name in ("parcel","tagged-parcel"):
        b(0,.16,0,.53,.32,.4)
        b(0,.16,0,.09,.33,.41,GOLD if name=="parcel" else MINT)
        b(.14,.33,0,.16,.018,.2,PAPER)
        for z in [-.045,0,.045]:
            b(.14,.343,z,.12,.008,.015,INK)
    elif name in ("produce","tray","meal"):
        b(0,.045,0,.61,.09,.42)
        if name=="meal":
            b(0,.13,0,.56,.1,.39,PAPER)
            b(0,.14,0,.1,.12,.4,RED)
        else:
            for i,c in enumerate([RED,"85b954",GOLD]):
                b((i-1)*.18,.155,0,.15,.14,.23,c)
                if name=="produce":
                    b((i-1)*.18,.245,0,.055,.05,.08,"417048")
    elif name in ("radio","module","recorder","beacon"):
        b(0,.17,0,.29,.34,.21)
        b(0,.235,.11,.2,.11,.015,MINT)
        for x in [-.075,0,.075]:
            b(x,.09,.11,.04,.055,.025,GOLD)
        if name=="beacon":
            b(0,.39,0,.23,.13,.18,GOLD)
        elif name=="module":
            for x in [-.09,0,.09]:
                b(x,.38,0,.04,.08,.08,GOLD)
        else:
            b(-.1,.46,0,.04,.25,.04,INK)
    elif name in ("tape","film"):
        b(0,.07,0,.51,.14,.31)
        for x in [-.125,.125]:
            b(x,.15,0,.17,.03,.17,PAPER)
            b(x,.17,0,.065,.02,.065,INK)
    elif name=="keyboard":
        b(0,.06,0,.66,.12,.29)
        for i in range(8):
            b(i*.08-.28,.135,0,.068,.04,.24,PAPER)
            if i in [0,1,3,4,5]:
                b(i*.08-.24,.17,-.05,.04,.04,.13,INK)
    elif name=="crown":
        b(0,.09,0,.43,.18,.33)
        for x in [-.18,0,.18]:
            b(x,.225,0,.07,.16,.29)
            b(x,.12,.165,.06,.06,.02,RED)
    elif name in ("microphone","post","sign"):
        b(0,.21,0,.1,.42,.1)
        if name=="microphone":
            b(0,.45,0,.22,.2,.21,"bcc9d5")
            b(0,.4,0,.23,.035,.22,GOLD)
        elif name=="post":
            b(0,.045,0,.33,.09,.33,INK)
            b(0,.29,0,.12,.07,.12,PAPER)
        else:
            b(0,.38,0,.54,.25,.07)
            b(0,.38,.04,.35,.05,.02,PAPER)
            b(.15,.38,.04,.06,.14,.02,PAPER)
    else:
        b(0,.055,0,.47,.11,.37)
        b(.02,.12,0,.38,.024,.315,PAPER)
        b(-.18,.125,0,.055,.045,.37,INK)
        for i in range(3):
            b(.02,.14,.08*i-.095,.25,.013,.028,base)
        b(.14,.15,.09,.065,.025,.065,RED)
    return model("items."+name,parts)


def fittings(key, parts, tint):
    """Keep the control surface visible from above. Put identifying props on the back rail."""
    def add(x, y, z, w, h, d, color):
        parts.append(part(x, y, z, w, h, d, color))

    if key == "outreach-calendar":
        add(.03,.42,-.29,.78,.64,.055,PAPER)
        add(.03,.72,-.25,.79,.13,.04,RED)
        for i in range(12):
            add(-.22+.17*(i%4),.56-.15*(i//4),-.25,.1,.085,.025,RED if i==6 else INK)
    elif key == "access-map":
        for x in [-.52,.52]:
            add(x,.34,-.34,.065,.46,.06,INK)
            add(x,.57,-.34,.17,.13,.06,MINT)
        add(0,.45,-.375,1,.035,.045,GOLD)
    elif key == "host-stand":
        add(.39,.5,-.25,.05,.68,.055,INK)
        add(.39,.81,-.25,.26,.18,.17,"cdd7e1")
        add(.24,.81,-.25,.08,.23,.21,INK)
    elif key == "footage-rack":
        for j in range(5):
            x=-.19+j*.13
            add(x,.42,-.28,.1,.52,.13,INK)
            add(x,.5,-.208,.077,.27,.02,[MINT,PAPER,GOLD,RED,PAPER][j])
    elif key == "bulletin-press":
        add(0,.85,-.31,.69,.35,.04,PAPER)
        add(-.17,.88,-.28,.24,.18,.02,RED)
        for i in range(4):
            add(.15,.95-.055*i,-.28,.26,.026,.02,INK)
    elif key == "receipt-tray":
        add(.1,.33,-.29,.62,.42,.17,INK)
        add(.1,.52,-.17,.37,.23,.09,PAPER)
        for i in range(3):
            add(.1,.58-.06*i,-.12,.22,.02,.015,tint)
    elif key == "crowd-test":
        for i in range(5):
            x=.17*(i-2)
            add(x,.28,-.36,.115,.25,.09,[GOLD,MINT,RED,MINT,GOLD][i])
            add(x,.47,-.36,.115,.12,.115,PAPER)
    elif key in ("departure-board", "library-kiosk", "show-controller", "reporter-desk", "room-board"):
        add(.08,.43,-.37,.08,.54,.09,INK)
        add(.08,.71,-.37,.83,.48,.08,INK)
        add(.08,.71,-.32,.75,.4,.03,"26546b")
        for i in range(3):
            add(-.21,.82-i*.11,-.292,.06,.06,.03,(GOLD,RED,MINT)[i])
            add(.05,.82-i*.11,-.292,.37+i*.06,.035,.03,PAPER)
    elif key in ("trail-fork", "crossing-sign", "lane-divider", "queue-post"):
        add(-.47,.55,-.31,.07,.91,.07,INK)
        add(-.2,.93,-.31,.72,.26,.09,tint)
        add(-.22,.93,-.25,.42,.055,.04,PAPER)
        for side in [-1,1]:
            add(-.065,.93+.049*side,-.25,.07,.06,.04,PAPER)
        add(-.52,.69,-.31,.1,.08,.1,GOLD)
    elif key in ("instrument-case", "drill-kit", "field-radio"):
        add(.03,.455,-.34,.84,.58,.06,tint)
        add(.03,.46,-.304,.76,.5,.035,INK)
        if key == "drill-kit":
            for j in range(4):
                add(-.235+.18*j,.47,-.27,.09,.37,.035,RED if j%2 else PAPER)
        else:
            for j in range(6):
                add(-.25+.11*j,.46,-.27,.055,.1+.07*(j%4),.04,MINT)
    elif key in ("parts-bin", "sample-crate", "pantry", "outbound-shelf"):
        for z in [-.35,.35]:
            for y in [.2,.31]:
                add(0,y,z,.95,.075,.042,"b27c48" if key!="parts-bin" else INK)
        add(.32,.26,.382,.22,.15,.02,PAPER)
    elif key in ("lookout-mount", "prototype-rig"):
        for x in [-.45,.45]:
            add(x,.35,-.31,.095,.49,.09,INK)
            add(x,.63,-.31,.14,.15,.13,GOLD)
            add(x,.75,-.31,.12,.075,.11,MINT)
    elif key in ("loan-cart", "stencil-rack", "case-folio", "intake-tray", "script-stand"):
        for i,color in enumerate([PAPER,RED,MINT,GOLD]):
            add(-.23+.17*i,.3+i*.034,-.3,.15,.32+i*.068,.1,color)
            add(-.23+.17*i,.39+i*.05,-.24,.1,.03,.02,INK)
    elif key in ("drill-layout", "depot-map", "square-model", "pitch-model"):
        for i,h in enumerate([.24,.37,.49,.24,.41]):
            x=(i-2)*.18
            add(x,.13+h/2,-.39,.14,h,.08,"7e9eb1")
            add(x,.15+h,-.39,.17,.055,.105,tint)
            add(x,.28,-.34,.065,.07,.024,PAPER)


def locker():
    # A lockbox mounted on the edge of a home counter.
    pieces = [part(0,.30,0,.48,.60,.53,INK),
              part(0,.01,0,.56,.06,.57,INK),
              part(0,.60,0,.5,.04,.55,MINT)]
    for side in (-1,1):
        pieces += [part(0,.31,side*.27,.415,.49,.035,"228579"),
                   part(.12,.295,side*.305,.065,.12,.05,GOLD),
                   part(-.055,.435,side*.294,.18,.067,.022,PAPER)]
        for y in (.135,.18):
            pieces.append(part(-.05,y,side*.295,.20,.02,.018,INK))
    scene = model("locker", pieces)
    scene.box([0,.30,0],[.50,.62,.59])
    return scene


def station(key, task, index, street):
    tint = COLORS[index%len(COLORS)]
    parts = [part(0,.055,0,1.13,.11,.78,INK),part(0,.12,0,1.08,.045,.74,tint)]
    if street:
        parts.extend([part(0,-.42,0,.48,.84,.36,tint),part(0,-.8,0,.92,.1,.65,INK),
                      part(0,-.18,0,.93,.14,.65,INK)])
    if task=="Take":
        for x in [-.5,.5]:
            parts.append(part(x,.215,0,.07,.15,.76,tint))
        parts.extend([part(-.46,.42,-.31,.04,.55,.04,INK),
                      part(-.34,.64,-.31,.26,.15,.04,GOLD)])
    elif task=="Play":
        for j,c in enumerate(["ed7958","ffcb50","4edabe","808de4"]):
            parts.append(part((j-1.5)*.255,.18,0,.22,.09,.54,c))
            parts.append(part((j-1.5)*.255,.26,-.29,.19,.25,.085,INK))
    elif task=="Pair":
        for i in range(4):
            x=(i-1.5)*.26
            parts.append(part(x,.16,0,.24,.05,.64,PAPER))
            for j in range(4):
                parts.append(part(x,.193,.12*j-.21,.17,.02,.022,INK))
    elif task=="Route":
        for i in range(9):
            parts.append(part((i%3-1)*.33,.168,(i//3-1)*.23,.295,.05,.2,"475870"))
    elif task=="Balance":
        for i in range(10):
            parts.append(part((i-4.5)*.1,.18,0,.075,.08,.42,INK))
        for x in [-.37,.37]:
            parts.extend([part(x,.305,-.3,.055,.32,.045,INK),
                          part(x,.47,-.3,.29,.06,.18,PAPER)])
    elif task=="Fit":
        for x,z in [(-.38,0),(.38,0),(0,-.25),(0,.25)]:
            parts.append(part(x,.19,z,.18,.1,.15,INK))
        parts.extend([part(0,.22,0,.31,.15,.27,PAPER),part(0,.32,0,.15,.08,.15,tint)])
    if key in ("outgoing-rack","library-locker","record-drawers","prop-wardrobe"):
        for x in [-.53,.53]:
            parts.append(part(x,.47,-.1,.065,.73,.58,INK))
        parts.append(part(0,.83,-.1,1.12,.08,.6,tint))
        parts.append(part(0,.51,-.36,1,.63,.05,INK))
        parts.append(part(.29,.7,-.32,.28,.08,.04,GOLD))
    if key in ("stage-piano","edit-deck","projector"):
        for x in [-.64,.64]:
            parts.extend([part(x,.26,0,.17,.52,.48,INK),part(x,.3,.25,.12,.15,.03,GOLD)])
    if key in ("tray-sealer","bulletin-press","sign-press","test-printer"):
        for x in [-.48,.48]:
            parts.append(part(x,.4,-.265,.085,.56,.105,INK))
        parts.append(part(0,.67,-.26,1.06,.12,.16,tint))
    if key in ("grid-simulator","circuit-tester","response-channel","lodge-test-rig"):
        for j in range(5):
            parts.append(part((j-2)*.16,.3,-.36,.09,.13+.09*(j%3),.08,GOLD if j%2 else MINT))
    fittings(key, parts, tint)
    scene = model("stations."+key,parts)
    if street:
        scene.box([0,-.34,0],[1.1,1,.76])
    return scene
