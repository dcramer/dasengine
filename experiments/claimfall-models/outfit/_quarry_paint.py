"""Paint the panels in their own local coordinates and tile the common metals
in metres. A pair of adjacent doors share a press, not a wear pattern."""
from _quarry import *
from _paint import read, unwrap_stock, tile, finish, stamp


def pigment(mat,key):
    w=art.SKIN
    v,u=(np.mgrid[:w,:w].astype(np.float32)+.5)/w
    rng=np.random.default_rng(sum((1+i)*ord(c) for i,c in enumerate(key)))
    sand=rng.random(u.shape,dtype=np.float32)

    def cloud(nx,ny=None):
        ny=ny or nx
        g=rng.random((ny,nx),dtype=np.float32)
        x,y=u*nx,v*ny
        i,j=x.astype(int),y.astype(int)
        t,s=x-i,y-j
        return ((g[j,i]*(1-t)+g[j,(i+1)%nx]*t)*(1-s)+
                (g[(j+1)%ny,i]*(1-t)+g[(j+1)%ny,(i+1)%nx]*t)*s).astype(np.float32)
    a,b,c,runs=cloud(6),cloud(37),cloud(151),cloud(113,6)
    value=.715+.32*a+.174*b+.051*sand+.079*c+.052*runs
    color=value[:,:,None]*np.asarray(mat["tint"],np.float32)
    rough=mat["finish"]+.12*(b-.5)+.113*(a-.5)+.042*(sand-.5)
    h=.036*sand+.018*c
    metal=np.full_like(h,mat["alloy"])
    def layer(rgb,k):
        t=k.clip(0,1)[:,:,None]
        color[:]=color*(1-t)+np.asarray(rgb)*t
    def scratch(angle,count):
        cuts=np.zeros_like(h)
        for i in range(count):
            x,y=rng.uniform(.04,.96,2)
            d=y-v+(u-x)*(angle+rng.uniform(-.06,.06))+.001*(c-.5)
            cuts=np.maximum(cuts,(1-abs(d)*456-abs(u-x)*rng.uniform(6,39)+.36*sand).clip(0,1))
        return cuts
    if key.startswith("swing-"):
        # The upper bearing weeps oil across the pin and the lower
        # shoulder of the arm traps thrown shale.
        rh=(v-.5)*.72
        edge=np.minimum(abs(rh-.152),abs(rh+.151))
        rub=np.exp(-edge*112)*(.22+c)*(.24+a)
        soil=((-.03-rh)*4+.75*b+.53*c+.16*sand-.66).clip(0,1)
        leak=np.exp(-abs(u-.234+.008*(c-.5))*10)*np.exp(-abs(rh-.122)*4)
        leak*=np.maximum(0,1.18*runs+.63*b+.31*c-.37)
        metal[:]=((rub-.34)*3).clip(0,1)
        layer([.49,.49,.47],rub*.78)
        layer([.155,.093,.048],soil*.94)
        layer([.022,.017,.012],leak)
        rough[:]=(.47+.34*soil-.25*leak-.19*rub+.129*(b-.5)).clip(.17,.84)
        h+=soil*(.71*sand+.56*c)+.081*b
        for k in range(17):
            start=rng.uniform(.181,.54)
            dx=u-start
            line=rng.uniform(.306,.712)+dx*rng.uniform(-.37,.16)+.013*np.sin(dx*29+k)+.011*b+.005*c
            score=(1-abs(v-line)*421-abs(dx)*rng.uniform(9,36)+.41*sand).clip(0,1)
            score*=.25+.61*c
            layer([.493,.468,.392],score)
            h-=.58*score
    elif key in ("casting","petrol","apron","forging","enamel","oil"):
        # Zinc-rich matt shop coat on the weather faces. Polished edges,
        # hardware, rams and the cuts through the film remain bare steel.
        rub=((a*.84+b*.47+c*.28-1.064)*6).clip(0,1)
        metal[:]=rub
        layer([.311,.326,.332],rub*.44)
        if key=="casting":
            h+=.184*(c+.55*sand)
        rough[:]=.46+.13*(a-.5)+.079*(sand-.5)-.108*rub
    elif key.startswith(("flank","truck")):
        side=key.startswith("flank")
        x,y=abs(u-.5),abs(v-.5)
        edge=np.minimum(.448-x,.409-y)
        if side:
            edge=np.minimum(edge,.764-x-y)
        else:
            edge=np.minimum(edge,.781-x-y)
        bosses=np.hypot(x-.316,y-.273) if side else np.ones_like(x)
        edge=np.minimum(edge,bosses-.029)
        # A little overspray, two cuts in the fleet number.
        if "fleet" in key:
            ink=stamp((u-.333)*3.48,(v-.321)*2.91,sand)
            if not side:
                ink=stamp((u-.484)*3.77,(v-.264)*2.16,sand)
            layer([.026,.026,.025],ink*(.974-.108*c))
        elif side:
            bars=((u>.23)&(u<.37)&(v>.39)&(v<.62)&(((u-.23)*18%1)<.48))
            layer([.04,.038,.031],bars*(.82-.17*c))
        loss=.026*(a-.43)+.038*(b-.47)+.023*(c-.5)+.015*(sand-.57)-abs(edge)
        etch=scratch(-.095 if side else .013,17)
        scar=np.maximum((loss*307).clip(0,1),etch*(.63+.42*c))
        layer([.18,.074,.03],((loss+.0024)*360).clip(0,1))
        layer([.142,.093,.056],scar)
        layer([.57,.574,.536],scar*(.27+a))
        metal[:]=scar
        h-=.33*scar
        rough+=.122*(b-.6)*scar
        grime=(.44*np.exp(-abs(edge)*26)+.85*np.exp(-abs(bosses)*37)+
               ((.39-v)*1.7).clip(0,.5)*(.26+runs))*b
        layer([.06,.045,.026],grime)
        rough+=.24*grime
    elif key in ("journal","lid"):
        # Scuffs by the swing handle, circular tool marks in the turned
        # bearing and a trail from the grease nipple below its centre.
        x,y=(u-.5),(v-.5)
        if key=="lid":
            rim=np.minimum(.432-abs(x),.336-abs(y))
            bosses=np.hypot(abs(x)-.242,y+.095)
            scuff=((.153-bosses)*7).clip(0,1)
            rubbed=np.maximum(scuff,(.11-abs(rim))*5)*(b+.29)
            mark=stamp((u-.44)*10.6,(v-.612)*13.9,sand)
            layer([.62,.589,.527],mark*(.74+.27*c))
            metal*=1-mark
            scar=scratch(.12,29)*(.27+rubbed)
            grime=np.exp(-abs(bosses-.041)*33)*(.6+b)
            layer([.056,.035,.027],grime)
        else:
            d=np.hypot(x,y)
            rim=abs(d-.365)
            rubbed=(np.sin(tau*141*d)*.5+.5)**4
            scar=scratch(-.22,31)*b
            h+=.048*rubbed
            stain=(np.exp(-abs(d-.302)*71)+np.exp(-abs(d-.446)*61)+
                   (v<.246)*np.exp(-abs(x)*22)*(.4+runs))*(b+.64)
            layer([.052,.037,.023],stain)
            rough-=stain*.273
        layer([.512,.517,.521],rubbed*.24+scar)
        rough-=rubbed*.115
        h-=scar*.48
    elif key=="grease":
        # Wet streaks collect in the cut around the hub and drain down.
        distance=np.hypot(u-.5,v-.5)
        edge=abs(distance-.199)
        stain=np.exp(-edge*19)*(.48+.64*runs)+np.exp(-abs(distance-.373)*114)*b
        stain+=(v<.325)*np.exp(-abs(u-.501)*16)*(.38+runs)*(.4+c)
        layer([.031,.018,.012],stain)
        rough[:]=np.clip(rough-.31*stain,.172,.66)
        layer([.56,.55,.53],(np.sin(distance*tau*187)> .92)*.09)
        h+=.136*c+.031*np.sin(distance*tau*193)
    elif key=="warning":
        mask=((u*6+v*3)%1>.48)
        layer([.018,.016,.013],mask*(.97-.11*c))
        layer([.345,.34,.326],((c+sand*.4-1.12)*4).clip(0,1))
    elif key=="flue":
        soot=np.maximum(0,(.39-v)*2.86+.22*(b-.5)+.12*(c-.5))
        layer([.009,.008,.007],soot)
        rough+=.21*soot
    elif key in ("track","silt","pads","dipper"):
        grain=.061
        h+=grain*(c+.57*sand)
        if key in ("silt","pads","track"):
            grit=((a+b*.66+c*.59+sand*.31-1.28)*1.86).clip(0,1)
            layer([.104,.067,.04],grit)
            metal*=1-grit
            rough+=.123*grit
            h+=grit*.63
            if key=="silt":
                color*=((.35+b*.27+.62*c+.39*sand)*(.73+a*.41))[:,:,None]
                h+=c*.42+sand*.36
                rough[:]=.59+.23*a+.15*sand
        else:
            scar=scratch(-.26,13)*(.29+b)
            layer([.373,.357,.329],scar)
            h-=.23*scar
    return finish("pit-"+key,color,rough,metal,h)


def panel(key,obj,p):
    sign=np.sign(p[:,0])
    if key.startswith('flank'):
        return np.column_stack((.5-sign*(p[:,2]-.404-(.564 if "fleet" in key else -.564))/1.174,
                                .5+(p[:,1]-TABLE-.659)/.755))
    if key=="truck-return":
        return np.column_stack((.5+(np.abs(p[:,2]-.293)-.525)/1.106,.5+(abs(p[:,0])-1.483)/.369))
    e=-1 if obj['bone'].endswith('f') else 1
    offset=.714 if 'fleet' in key else -.515
    return np.column_stack((.5+(p[:,2]*e-Z-offset)/1.26,.5+(p[:,0]*sign*e-e*X-.018)/.697))


def coat(parts):
    art.SKIN=int(os.getenv("MAP_SIZE","1024"))
    stock={}
    for obj in parts:
        if obj["skin"]=="yoke":
            # The same die makes the port and starboard metalwork, while
            # the two doors get separate paint histories.
            m=obj.data
            x=read(m.polygons,"center",3)[:,0]
            indices=read(m.polygons,"material_index",1,np.int32).ravel()
            for slot,base in enumerate(list(m.materials)):
                if base.name.split(".")[0] in ("fleet","livery"):
                    pick=(x<0)&(indices==slot)
                    indices[pick]=len(m.materials)
                    duplicate=base.copy()
                    duplicate.name=base.name.split(".")[0]+"-left"
                    m.materials.append(duplicate)
            m.polygons.foreach_set("material_index",indices)
        unwrap_stock(obj,1.85 if obj["skin"] in ("drive","idler","mantlet","yoke","knuckle","swing","crosshead") else 1.052)
        mesh=obj.data
        for i,mat in enumerate(mesh.materials):
            key=mat.name.split(".")[0]
            if obj["skin"] in ("swing","crosshead") and key in ("casting","petrol","oil"):
                key="swing-"+obj["bone"].split(".")[1]
            if key=="return":
                key="truck-return"
            elif key.startswith(("livery","fleet")):
                key=("flank-" if obj["skin"]=="yoke" else "truck-")+key
                if ".l" in obj["bone"]:
                    key+="-left"
            if key not in stock:
                print("ART coating",key,flush=True)
                if key.startswith(("flank","truck")):
                    stock[key]=art.up_close(pigment(mat,key),"brushed")
                elif key in ("bulb","block","running","bushing","chalk","bright"):
                    n=bpy.data.images.new("flat-"+key,4,4,alpha=False)
                    n.colorspace_settings.name="Non-Color"
                    n.pixels[:]=[.5,.5,1,1]*16
                    n.update()
                    n.pack()
                    tree=mat.node_tree
                    normal=tree.nodes.new("ShaderNodeNormalMap")
                    tex=tree.nodes.new("ShaderNodeTexImage")
                    tex.image=n
                    tree.links.new(tex.outputs[0],normal.inputs["Color"])
                    tree.links.new(normal.outputs[0],tree.nodes.get("Principled BSDF").inputs["Normal"])
                    stock[key]=art.keeps(mat)
                elif key.startswith("swing-") or key in ("petrol","oil","enamel","forging","lid","journal","grease","warning","flue","casting","track","silt","pads","dipper","apron"):
                    stock[key]=art.keeps(pigment(mat,key))
                else:
                    stock[key]=art.keeps(tile(mat))
            mesh.materials[i]=stock[key]
            if key.startswith(("flank","truck")) or key.startswith("swing-") or key in ("lid","journal","flue","grease"):
                pick=read(mesh.polygons,"material_index",1,np.int32).ravel()==i
                take=np.repeat(pick,read(mesh.polygons,"loop_total",1,np.int32).ravel())
                ids=read(mesh.loops,"vertex_index",1,np.int32).ravel()[take]
                p=read(mesh.vertices,"co",3)[ids]
                uv=mesh.uv_layers.active.data
                xy=read(uv,"uv",2)
                if key.startswith("swing-"):
                    offset=np.abs(p[:,2])-.944
                    xy[take]=np.column_stack((.23+.798*offset+.72*(abs(p[:,0])-.803),
                                               .5+(p[:,1]-.764)/.72))
                elif key=="lid":
                    xy[take]=np.column_stack((.5+(abs(p[:,0])-1.038)/.473,.5+(p[:,2]-.634)/.452))
                elif key=="journal":
                    xy[take]=np.column_stack((.5+(p[:,2]+1.65)/.672,.5+(p[:,1]-PIVOT[1])/.672))
                elif key=="grease":
                    xy[take]=np.column_stack((.5+(abs(p[:,2])-Z-SPAN)/1.01,.5+(p[:,1]-HEIGHT)/1.01))
                elif key=="flue":
                    # The end face needs its own planar projection.
                    front=np.repeat(abs(read(mesh.polygons,"normal",3)[:,2])>.75,
                                    read(mesh.polygons,"loop_total",1,np.int32).ravel())[take]
                    along=(p[:,2]+(3.908 if obj["skin"]=="recoil" else 2.902))*1.56
                    xy[take,1]=np.where(front,xy[take,1],along)
                else:
                    xy[take]=panel(key,obj,p)
                uv.foreach_set("uv",xy.ravel())
        mesh.update()
