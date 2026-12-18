-- VibeForge Sync 2 managed plugin
local HttpService = game:GetService("HttpService")
local ChangeHistoryService = game:GetService("ChangeHistoryService")
local RunService = game:GetService("RunService")
local toolbar = plugin:CreateToolbar("VibeForge Sync")
local button = toolbar:CreateButton("Sync V2", "Connecter VibeForge", "")
local widgetInfo = DockWidgetPluginGuiInfo.new(Enum.InitialDockState.Right, false, false, 320, 390, 250, 370)
local widget = plugin:CreateDockWidgetPluginGui("VibeForgeSyncV2", widgetInfo)
widget.Title = "VibeForge • Studio"
local function create(class, props, parent)
    local obj = Instance.new(class)
    for k,v in pairs(props) do obj[k] = v end
    obj.Parent = parent
    return obj
end
local theme = {bg=Color3.fromRGB(20,25,32), input=Color3.fromRGB(34,42,52), text=Color3.fromRGB(235,240,240), accent=Color3.fromRGB(130,236,190)}
local frame = create("Frame",{Size=UDim2.fromScale(1,1),BackgroundColor3=theme.bg,BorderSizePixel=0},widget)
create("UIPadding",{PaddingTop=UDim.new(0,14),PaddingBottom=UDim.new(0,14),PaddingLeft=UDim.new(0,14),PaddingRight=UDim.new(0,14)},frame)
create("UIListLayout",{Padding=UDim.new(0,10),SortOrder=Enum.SortOrder.LayoutOrder},frame)
local function label(txt,height,order)
    return create("TextLabel",{Text=txt,TextColor3=theme.text,BackgroundTransparency=1,TextXAlignment=Enum.TextXAlignment.Left,TextYAlignment=Enum.TextYAlignment.Center,TextWrapped=true,Font=Enum.Font.Gotham,TextSize=13,Size=UDim2.new(1,0,0,height),LayoutOrder=order},frame)
end
local function action(txt,order)
    return create("TextButton",{Text=txt,TextColor3=theme.text,BackgroundColor3=theme.input,BorderSizePixel=0,Font=Enum.Font.GothamMedium,TextSize=13,Size=UDim2.new(1,0,0,36),LayoutOrder=order},frame)
end
label("VibeForge Sync",26,1)
label("Connexion automatique en lecture seule. Les erreurs restent en mémoire pendant la connexion.",62,2)
local connectButton = action("Reprendre la connexion",3)
local writeButton = action("Modifications : désactivées",4)
local profileButton = action("Associer mon profil",5)
local statusLabel = label("Hors ligne",74,6)
local active = false
local linking=false
profileButton.MouseButton1Click:Connect(function()
    if linking then return end
    linking=true
    profileButton.Text="Association…"
    local ok,message=pcall(function()
        local userId=game:GetService("StudioService"):GetUserId()
        if userId<=0 then return "Connecte-toi à Roblox dans Studio." end
        local function send(path)
            local res=HttpService:RequestAsync({
                Url="http://127.0.0.1:49174/"..path,Method="POST",Body="{}",
                Headers={["Content-Type"]="application/json",["X-VibeForge-Profile"]="__VF_PROFILE__"}
            })
            assert(res.Success and res.Body=="__VF_PROFILE_PROOF__","Application non reconnue")
        end
        send("ready")
        send("profile/"..tostring(userId))
        return "Identifiant transmis. Vérifie ton profil dans VibeForge."
    end)
    profileButton.Text=if ok then "Profil Roblox" else "Réessayer l’association"
    statusLabel.Text=ok and message or "Dans VibeForge, ouvre ton compte et choisis « Associer via Studio ». Autorise la requête HTTP locale."
    task.delay(4,function()
        linking=false
        profileButton.Text="Associer mon profil"
        if not active then statusLabel.Text="En pause pour cette scène" end
    end)
end)
local allowWrites = false
local studioId = ""
local generation = 0
local function updateStatus(text)
    if not linking then statusLabel.Text = text end
end
local function getRoot()
    local root = workspace:FindFirstChild("VibeForge")
    if root and (not root:IsA("Folder") or not root:GetAttribute("VibeForgeManaged")) then error("Le nom VibeForge est occupé par un objet non géré") end
    if not root then
        root = Instance.new("Folder")
        root.Name = "VibeForge"
        root:SetAttribute("VibeForgeManaged", true)
        root.Parent = workspace
    end
    return root
end
local function vec(t, fallback)
    if type(t)~="table" or #t~=3 then return fallback or Vector3.zero end
    for _,v in ipairs(t) do if type(v)~="number" or v~=v or math.abs(v)>10000 then error("Vecteur invalide") end end
    return Vector3.new(t[1],t[2],t[3])
end
local function color(t)
    local v=vec(t,Vector3.new(0.7,0.7,0.7))
    return Color3.new(math.clamp(v.X,0,1),math.clamp(v.Y,0,1),math.clamp(v.Z,0,1))
end
local function angle(t)
    local v=vec(t)
    return CFrame.Angles(math.rad(v.X),math.rad(v.Y),math.rad(v.Z))
end
local function scene()
    local items={}
    for i,child in ipairs(workspace:GetChildren()) do
        if i>100 then break end
        table.insert(items,{name=child.Name,class=child.ClassName,children=#child:GetChildren()})
    end
    return {placeId=game.PlaceId,objects=items}
end
-- Narrow phase for visible planar faces of oriented blocks. Opposite normals
-- describe a seam, not two outward faces competing for the same pixels.
local function axes(p)
    local f=p.CFrame
    return {f.RightVector, f.UpVector, -f.LookVector}, {p.Size.X/2,p.Size.Y/2,p.Size.Z/2}
end
local function sameFace(a,b)
    if a.Transparency>=1 or b.Transparency>=1 or not a:IsA("Part") or not b:IsA("Part")
        or a.Shape~=Enum.PartType.Block or b.Shape~=Enum.PartType.Block then return false end
    local x,u=axes(a)
    local y,v=axes(b)
    local delta=b.Position-a.Position
    for i,n in ipairs(x) do
        for j,m in ipairs(y) do
            if math.abs(n:Dot(m))>0.999999 and math.abs(math.abs(delta:Dot(n))-math.abs(u[i]-v[j]))<=0.003 then
                local ai,aj=i%3+1,(i+1)%3+1
                local bi,bj=j%3+1,(j+1)%3+1
                local overlap=true
                for _,axis in ipairs({x[ai],x[aj],y[bi],y[bj]}) do
                    local ra=math.abs(axis:Dot(x[ai]))*u[ai]+math.abs(axis:Dot(x[aj]))*u[aj]
                    local rb=math.abs(axis:Dot(y[bi]))*v[bi]+math.abs(axis:Dot(y[bj]))*v[bj]
                    if math.abs(delta:Dot(axis))>=ra+rb-0.003 then overlap=false break end
                end
                if overlap then return true end
            end
        end
    end
    return false
end

local function unsupported(p)
    local params=RaycastParams.new()
    params.FilterType=Enum.RaycastFilterType.Exclude
    params.FilterDescendantsInstances={p}
    params.RespectCanCollide=true
    params.CollisionGroup=p.CollisionGroup
    local ab,half=axes(p)
    local bottom=p.Position.Y
    for i,n in ipairs(ab) do bottom-=math.abs(n.Y)*half[i] end
    local function supported(x,z)
        return workspace:Raycast(Vector3.new(x,bottom+0.06,z),Vector3.new(0,-0.21,0),params)~=nil
    end
    if supported(p.Position.X,p.Position.Z) then return false end
    for _,x in ipairs({-1,1}) do
        for _,y in ipairs({-1,1}) do
            for _,z in ipairs({-1,1}) do
                local corner=p.CFrame:PointToWorldSpace(Vector3.new(x*half[1],y*half[2],z*half[3]))
                if corner.Y<=bottom+0.05 then
                    local q=corner:Lerp(p.Position,0.02)
                    if supported(q.X,q.Z) then return false end
                end
            end
        end
    end
    return true
end
local function shortPath(p)
    local name=p:GetFullName()
    if #name<=180 then return name end
    return name:sub(1,180):gsub("[\194-\244][\128-\191]*$","").."…"
end
local function audit(root)
    local report={generatedDescendants=0,classes={},checked=0,unanchoredParts=0,
        floatingCandidates=0,collisionPairs=0,zFightingCandidates=0,issues={},partial=false}
    if not root then return report end
    local seen={}
    local function flag(kind,p,other)
        report[kind]+=1
        if #report.issues>=48 then report.partial=true return end
        local pos=p.Position
        table.insert(report.issues,{kind=kind,path=shortPath(p),
            other=other and shortPath(other),position={pos.X,pos.Y,pos.Z}})
    end
    local params=OverlapParams.new()
    params.FilterType=Enum.RaycastFilterType.Exclude
    params.MaxParts=48
    for i,p in ipairs(root:GetDescendants()) do
        if i>5000 or report.checked>=400 then report.partial=true break end
        report.generatedDescendants+=1
        report.classes[p.ClassName]=(report.classes[p.ClassName] or 0)+1
        if not p:IsA("BasePart") then continue end
        report.checked+=1
        seen[p]=true
        if not p.Anchored then flag("unanchoredParts",p) end
        params.FilterDescendantsInstances={p}
        params.CollisionGroup=p.CollisionGroup
        params.RespectCanCollide=false
        local nearby=workspace:GetPartBoundsInBox(p.CFrame,p.Size+Vector3.new(0.01,0.01,0.01),params)
        if #nearby==params.MaxParts then report.partial=true end
        for _,other in ipairs(nearby) do
            if not seen[other] and sameFace(p,other) then flag("zFightingCandidates",p,other) end
        end
        if p.CanCollide then
            params.RespectCanCollide=true
            local hits=workspace:GetPartsInPart(p,params)
            if #hits==params.MaxParts then report.partial=true end
            for _,other in ipairs(hits) do
                if not seen[other] and other.CanCollide then flag("collisionPairs",p,other) end
            end
            if #hits==0 and unsupported(p) then flag("floatingCandidates",p) end
        end
        if report.checked%40==0 then task.wait() end
    end
    return report
end

-- Keep only the connected session's recent diagnostics in plugin memory.
local events,sequence,listener={},0,nil
local function clearOutput()
    if listener then listener:Disconnect() listener=nil end
    events={}
    sequence=0
end
local function captureOutput()
    clearOutput()
    listener=game:GetService("LogService").MessageOut:Connect(function(message,kind)
        if kind~=Enum.MessageType.MessageError and kind~=Enum.MessageType.MessageWarning then return end
        local lower=string.lower(message)
        for _,word in ipairs({"cookie","token","authorization","password","secret","api-key","apikey","api_key","roblosecurity","bearer ","https://","http://"}) do
            if string.find(lower,word,1,true) then message="[contenu potentiellement sensible retiré]" break end
        end
        message=message:gsub("%c"," ")
        if #message>512 then message=message:sub(1,512):gsub("[\194-\244][\128-\191]*$","").."…" end
        sequence+=1
        if #events==80 then table.remove(events,1) end
        table.insert(events,{seq=sequence,level=kind==Enum.MessageType.MessageError and "error" or "warning",
            time=os.time(),message=message})
    end)
end
local function output(args)
    local cursor=tonumber(args.after) or 0
    local rows={}
    if not args.mark then
        for _,item in ipairs(events) do
            if item.seq>cursor then table.insert(rows,item) end
        end
    end
    return {session=studioId,placeId=game.PlaceId,cursor=sequence,count=#rows,entries=rows,
        truncated=cursor<sequence-#events or cursor>sequence}
end
local handlers={}
handlers.inspect_scene=scene
handlers.audit_scene=function() return audit(workspace:FindFirstChild("VibeForge")) end
handlers.studio_output=output
handlers.create_parts=function(a)
    if type(a.parts)~="table" or #a.parts<1 or #a.parts>400 then error("1 à 400 pièces attendues") end
    local model=Instance.new("Model")
    model.Name=tostring(a.name or "Modèle Forge"):sub(1,70)
    for _,p in ipairs(a.parts) do
        local size=vec(p.size)
        if math.min(size.X,size.Y,size.Z)<0.035 or math.max(size.X,size.Y,size.Z)>500 then error("Dimensions invalides") end
        local part=Instance.new(p.shape=="Wedge" and "WedgePart" or "Part")
        part.Name=tostring(p.name or "Pièce"):sub(1,70)
        part.Size=size
        part.CFrame=CFrame.new(vec(p.position))*angle(p.rotation)
        part.Color=color(p.color)
        if p.material then
            local ok,mat=pcall(function() return Enum.Material[p.material] end)
            if ok and mat then part.Material=mat end
        end
        if part:IsA("Part") and (p.shape=="Ball" or p.shape=="Cylinder") then part.Shape=Enum.PartType[p.shape] end
        part.Transparency=math.clamp(tonumber(p.transparency) or 0,0,1)
        part.CanCollide=p.collidable~=false
        part.Anchored=true
        part.TopSurface=Enum.SurfaceType.Smooth
        part.BottomSurface=Enum.SurfaceType.Smooth
        part.Parent=model
    end
    model.Parent=getRoot()
    game:GetService("Selection"):Set({model})
    local ok,report=pcall(audit,model)
    return {model=model.Name,parts=#a.parts,path=model:GetFullName(),audit=ok and report or {partial=true,error="Audit indisponible"}}
end
handlers.create_animation=function(a)
    if type(a.frames)~="table" or #a.frames<1 or #a.frames>50 then error("Frames invalides") end
    local seq=Instance.new("KeyframeSequence")
    seq.Name=tostring(a.name or "Animation Forge"):sub(1,70)
    seq.Loop=a.loop==true
    for _,f in ipairs(a.frames) do
        local time=tonumber(f.time)
        if not time or time<0 or time>120 or #f.poses>30 then error("Frame invalide") end
        local k=Instance.new("Keyframe")
        k.Time=time
        k.Parent=seq
        for _,marker in ipairs(f.markers or {}) do
            local cue=Instance.new("KeyframeMarker")
            cue.Name=tostring(marker):sub(1,80)
            cue.Parent=k
        end
        local poses={}
        for _,p in ipairs(f.poses) do
            if type(p.name)~="string" or poses[p.name] then error("Pose dupliquée ou invalide") end
            local pose=Instance.new("Pose")
            pose.Name=p.name:sub(1,70)
            pose.CFrame=CFrame.new(vec(p.position))*angle(p.rotation)
            poses[p.name]=pose
        end
        -- A hierarchy of poses follows the rig's supplied joint names.
        for _,p in ipairs(f.poses) do
            if p.parent and p.parent==p.name then error("Parent de pose invalide") end
            local target=p.parent and poses[p.parent] or k
            if p.parent and not poses[p.parent] then error("Pose parente manquante") end
            poses[p.name].Parent=target
        end
    end
    seq.Parent=getRoot()
    return {name=seq.Name,frames=#a.frames,note="Brouillon KeyframeSequence : importer dans l’éditeur d’animation, vérifier le rig et publier."}
end
local function anchor(a)
    local p=Instance.new("Part")
    p.Name=tostring(a.name or "Effet Forge"):sub(1,70)
    p.Size=Vector3.new(0.2,0.2,0.2)
    p.Position=vec(a.position)
    p.Anchored=true
    p.CanCollide=false
    p.Transparency=1
    return p
end
local function emit(p,a)
    local emitter=Instance.new("ParticleEmitter")
    emitter.Rate=math.clamp(tonumber(a.rate) or 20,0,100)
    emitter.Color=ColorSequence.new(color(a.color or {0.52,0.94,0.75}))
    emitter.LightEmission=0.35
    emitter.SpreadAngle=Vector2.new(35,35)
    emitter.Speed=NumberRange.new(2,5)
    emitter.Lifetime=NumberRange.new(0.6,1.3)
    if a.preset=="smoke" then
        emitter.Speed=NumberRange.new(1,2)
        emitter.Lifetime=NumberRange.new(2,4)
        emitter.Size=NumberSequence.new({NumberSequenceKeypoint.new(0,0.8),NumberSequenceKeypoint.new(1,4)})
        emitter.Transparency=NumberSequence.new({NumberSequenceKeypoint.new(0,0.35),NumberSequenceKeypoint.new(1,1)})
        emitter.LightEmission=0
    elseif a.preset=="sparks" then
        emitter.Speed=NumberRange.new(4,11)
        emitter.Acceleration=Vector3.new(0,-12,0)
        emitter.Lifetime=NumberRange.new(0.2,0.7)
        emitter.Size=NumberSequence.new(0.15)
        emitter.LightEmission=1
    elseif a.preset=="magic" then
        emitter.RotSpeed=NumberRange.new(-90,90)
        emitter.Size=NumberSequence.new(0.5)
    else error("Preset inconnu") end
    if a.speed then emitter.Speed=NumberRange.new(math.clamp(a.speed,0.2,15)) end
    if a.lifetime then emitter.Lifetime=NumberRange.new(math.clamp(a.lifetime,0.2,5)) end
    if a.endColor then
        emitter.Color=ColorSequence.new(color(a.color),color(a.endColor))
        emitter.Size=NumberSequence.new(a.size,a.endSize)
        emitter.SpreadAngle=Vector2.new(a.spread,a.spread)
        emitter.LightEmission=a.light
        emitter.Drag=a.drag
        emitter.Acceleration=vec(a.acceleration)
        local opacity=math.clamp(tonumber(a.opacity) or (a.preset=="smoke" and 0.4 or 1),0,1)
        local fade=math.clamp(tonumber(a.fadeIn) or 0,0,0.9)
        if fade>0 then
            emitter.Transparency=NumberSequence.new({NumberSequenceKeypoint.new(0,1),NumberSequenceKeypoint.new(fade,1-opacity),NumberSequenceKeypoint.new(1,1)})
        else
            emitter.Transparency=NumberSequence.new(1-opacity,1)
        end
    end
    if a.curve then
        local colors,sizes,alpha={},{},{}
        for i,k in ipairs(a.curve) do
            colors[i]=ColorSequenceKeypoint.new(k.time,color(k.color))
            sizes[i]=NumberSequenceKeypoint.new(k.time,k.size)
            alpha[i]=NumberSequenceKeypoint.new(k.time,1-k.opacity)
        end
        emitter.Color=ColorSequence.new(colors)
        emitter.Size=NumberSequence.new(sizes)
        emitter.Transparency=NumberSequence.new(alpha)
    end
    if a.spin then emitter.RotSpeed=NumberRange.new(a.spin) end
    if a.stretch then emitter.Squash=NumberSequence.new(a.stretch) end
    local offset=tonumber(a.offset) or 0
    local burst=math.clamp(math.floor(tonumber(a.burst) or 0),0,100)
    if burst>0 or offset>0 then
        emitter.Enabled=false
        task.delay(offset,function()
            if emitter:IsDescendantOf(workspace) then
                if burst>0 then emitter:Emit(burst) else emitter.Enabled=true end
            end
        end)
    end
    if tonumber(a.flash) and a.flash>0 then
        local light=Instance.new("PointLight")
        light.Color=color(a.color)
        light.Brightness=a.flash
        light.Enabled=false
        light.Parent=p
        task.delay(offset,function()
            if light.Parent then
                light.Enabled=true
                game:GetService("TweenService"):Create(light,TweenInfo.new(0.35),{Brightness=0}):Play()
            end
        end)
    end
    emitter.Parent=p
end
handlers.create_vfx=function(a)
    local p=anchor(a)
    if a.emitters then
        assert(#a.emitters>=1 and #a.emitters<=6,"Nombre de couches invalide")
        for _,layer in ipairs(a.emitters) do emit(p,layer) end
    else
        emit(p,a)
    end
    p.Parent=getRoot()
    return {name=p.Name,preset=a.preset}
end
handlers.create_sound=function(a)
    if type(a.assetId)~="string" or not string.match(a.assetId,"^%d+$") then error("ID audio numérique requis") end
    local p=anchor(a)
    local sound=Instance.new("Sound")
    sound.SoundId="rbxassetid://"..a.assetId
    sound.Volume=math.clamp(tonumber(a.volume) or 0.5,0,2)
    sound.Looped=a.loop==true
    sound.Parent=p
    p.Parent=getRoot()
    return {name=p.Name,assetId=a.assetId,note="Audio ajouté, vérifier droits et lecture dans Studio."}
end
-- Fingerprint local editor contents to catch conflicting Studio changes.
local function fingerprint(code)
    local x,y=1,7
    for i=1,#code do
        local c=string.byte(code,i)
        x=(x*257+c)%2147483647
        y=(y*263+c)%2147483629
    end
    return tostring(#code).."-"..tostring(x).."-"..tostring(y)
end
handlers.sync_script=function(a)
    local path,source=a.path,a.source
    assert(type(path)=="string" and #path<=512 and type(source)=="string" and #source<=100000,"Fichier incorrect")
    assert(a.session==studioId,"La scène a changé")
    local name=path:match("([^/]+)%.luau?$")
    assert(name,"Extension invalide")
    local class="ModuleScript"
    local parent=game:GetService("ReplicatedStorage")
    if name:match("%.server$") then class="Script" parent=game:GetService("ServerScriptService")
    elseif name:match("%.client$") then class="LocalScript" parent=game:GetService("StarterPlayer").StarterPlayerScripts end
    name=name:gsub("%.server$",""):gsub("%.client$","")
    local function folder(at,key)
        local item=at:FindFirstChild(key)
        if item then assert(item:IsA("Folder") and item:GetAttribute("VibeForgeCode")==true,"Dossier existant non géré") return item end
        local f=Instance.new("Folder")
        f.Name=key
        f:SetAttribute("VibeForgeCode",true)
        f.Parent=at
        return f
    end
    parent=folder(parent,"VibeForge")
    for step in path:gmatch("([^/]+)/") do parent=folder(parent,step) end
    local obj=parent:FindFirstChild(name)
    local editor=game:GetService("ScriptEditorService")
    if obj then
        assert(obj.ClassName==class and obj:GetAttribute("VibeForgePath")==path and obj:GetAttribute("VibeForgeProject")==a.projectKey,"Autre script déjà présent")
        local current=editor:GetEditorSource(obj)
        if current==source then return {path=obj:GetFullName()} end
        assert(fingerprint(current)==obj:GetAttribute("VibeForgeHash"),"Conflit avec Studio. Compare les deux versions.")
        local updated=false
        editor:UpdateSourceAsync(obj,function(old)
            updated=old==current
            if updated then return source end
            return nil
        end)
        assert(updated,"Le fichier Studio a changé")
    else
        obj=Instance.new(class)
        obj.Name=name
        obj.Source=source
        obj:SetAttribute("VibeForgePath",path)
        obj:SetAttribute("VibeForgeProject",a.projectKey)
        obj.Parent=parent
    end
    obj:SetAttribute("VibeForgeHash",fingerprint(source))
    return {path=obj:GetFullName()}
end
handlers.create_script=function(a)
    if a.kind~="Script" and a.kind~="LocalScript" and a.kind~="ModuleScript" then error("Type script interdit") end
    if type(a.source)~="string" or #a.source>20000 then error("Source invalide") end
    local obj=Instance.new(a.kind)
    obj.Name=tostring(a.name or "Script Forge"):sub(1,70)
    if obj:IsA("BaseScript") then obj.Disabled=true end
    -- Scripts are written but not executed or auto-required.
    obj.Source=a.source
    obj.Parent=getRoot()
    return {name=obj.Name,kind=a.kind,note="Relire et placer le script au bon emplacement avant de l’activer."}
end
handlers.create_ui=function(a)
    assert(type(a.elements)=="table" and #a.elements>0 and #a.elements<=150, "Éléments d’interface invalides")
    local gui=Instance.new("ScreenGui")
    gui.Name=tostring(a.name or "Forge HUD"):sub(1,70)
    gui.ResetOnSpawn=false
    gui:SetAttribute("VibeForgeManaged",true)
    local function fraction(x) return math.clamp(tonumber(x) or 0,0,1) end
    for i,item in ipairs(a.elements) do
        local kind=item.type
        local class=kind=="button" and "TextButton" or kind=="label" and "TextLabel" or "Frame"
        local box=Instance.new(class)
        box.Name=tostring(item.name or kind):sub(1,64)
        box.Position=UDim2.fromScale(fraction(item.x),fraction(item.y))
        box.Size=UDim2.fromScale(fraction(item.w),fraction(item.h))
        box.BorderSizePixel=0
        box.Rotation=math.clamp(tonumber(item.rotation) or 0,-180,180)
        box.ZIndex=i
        local fill=Color3.fromHex(item.color or "#90EDC2")
        box.BackgroundColor3=fill
        if (item.outline or 0)>0 then
            create("UIStroke",{ApplyStrokeMode=Enum.ApplyStrokeMode.Border,Thickness=item.outline,Color=Color3.new(1,1,1),Transparency=0.55},box)
        end
        if item.gradient then
            create("UIGradient",{Color=ColorSequence.new(Color3.new(1,1,1),color(item.gradient)),Rotation=90},box)
        end
        if class~="Frame" then
            box.Font=Enum.Font.GothamMedium
            box.Text=tostring(item.text or ""):sub(1,150)
            box.TextWrapped=true
            if item.autoFit then
                box.TextScaled=true
                create("UITextSizeConstraint",{MinTextSize=8,MaxTextSize=math.clamp(item.fontSize,8,90)},box)
            end
            box.TextXAlignment=item.align=="left" and Enum.TextXAlignment.Left or item.align=="right" and Enum.TextXAlignment.Right or Enum.TextXAlignment.Center
            box.TextSize=math.clamp(tonumber(item.fontSize) or 16,8,90)
            if kind=="label" then
                box.BackgroundTransparency=1
                box.TextColor3=fill
            else
                box.TextColor3=fill.G>0.6 and Color3.fromRGB(17,29,25) or Color3.new(1,1,1)
            end
        end
        if kind=="bar" then
            box.BackgroundColor3=Color3.fromRGB(45,63,69)
            create("Frame",{Name="Fill",Size=UDim2.fromScale(fraction(item.value),1),BackgroundColor3=fill,BorderSizePixel=0,ZIndex=i+1},box)
        end
        if item.radius or kind=="button" then create("UICorner",{CornerRadius=UDim.new(0,math.clamp(tonumber(item.radius) or 8,0,100))},box) end
        box.Parent=gui
    end
    local links=false
    for i,item in ipairs(a.elements) do
        local el=gui:GetChildren()[i]
        el.Visible=not item.hidden
        if item.type=="button" and item.toggle and item.toggle~="" then
            el:SetAttribute("ToggleTarget",item.toggle)
            links=true
        end
    end
    if links then
        local behavior=Instance.new("LocalScript")
        behavior.Name="ToggleLayers"
        behavior.Source=[=[
for _,button in ipairs(script.Parent:GetChildren()) do
    local name=button:GetAttribute("ToggleTarget")
    if name and button:IsA("GuiButton") then
        local layer=script.Parent:FindFirstChild(name)
        if layer and layer:IsA("GuiObject") then
            button.Activated:Connect(function() layer.Visible=not layer.Visible end)
        end
    end
end
]=]
        behavior.Parent=gui
    end
    gui.Parent=game:GetService("StarterGui")
    return {path=gui:GetFullName(),elements=#a.elements}
end
local function geometry(a,road)
    local parts={}
    local origin=vec(a.origin)
    local function add(name,x,y,z,w,h,d,c,mat,opacity)
        table.insert(parts,{name=name,position={x+origin.X,y+origin.Y,z+origin.Z},size={w,h,d},color=c,material=mat or "Concrete",transparency=opacity or 0})
    end
    local w=math.clamp(tonumber(a.width) or (road and 20 or 40),12,120)
    local grey={0.6,0.63,0.65}
    if road then
        local length=math.clamp(tonumber(a.length) or 80,12,400)
        add("Asphalte",0,0.15,0,w,0.3,length,{0.18,0.19,0.2},"Asphalt")
        for _,sign in ipairs({-1,1}) do
            add("Trottoir",sign*(w/2+2),0.3,0,4,0.6,length,grey)
            add("Bordure",sign*w/2,0.4,0,0.25,0.5,length,{0.8,0.8,0.8})
            add("Rive",sign*(w/2-0.6),0.33,0,0.15,0.05,length,{1,1,1},"SmoothPlastic")
        end
        for z=-length/2+3,length/2-3,7 do add("Axe",0,0.33,z,0.22,0.05,3,{1,0.84,0.2},"SmoothPlastic") end
    else
        local d=math.clamp(tonumber(a.depth) or 28,12,120)
        local h=math.clamp(tonumber(a.floorHeight) or 11,8,18)
        local floors=math.clamp(math.floor(tonumber(a.floors) or 2),1,6)
        local bays=math.floor(w/9)*2+1
        bays=math.clamp(bays,3,13)
        local wall=a.style=="tropical" and {0.91,0.80,0.67} or a.style=="industrial" and grey or {0.8,0.82,0.8}
        local trim={0.2,0.25,0.26}
        for f=0,floors-1 do
            local y=f*h
            add("Plancher",0,y+0.2,0,w,0.4,d,grey)
            add("Mur arrière",0,y+h/2,d/2,w,h,0.5,wall)
            for _,side in ipairs({-1,1}) do add("Mur",side*w/2,y+h/2,0,0.5,h,d,wall) end
            add("Corniche",0,y+h-0.6,-d/2,w+1,1.2,1.2,wall)
            for i=0,bays do
                local x=-w/2+i*w/bays
                add("Montant",x,y+h/2,-d/2,0.32,h,0.8,trim,"Metal")
                if i<bays and not (f==0 and i==math.floor(bays/2)) then
                    add("Vitrage",x+w/bays/2,y+h/2-0.3,-d/2+0.1,w/bays-0.32,h-1.6,0.2,{0.34,0.58,0.68},"Glass",0.35)
                end
            end
        end
        add("Toit",0,h*floors+0.3,0,w+1,0.6,d+1,trim)
        add("Auvent",0,h-2,-d/2-2,w*0.55,0.4,4.5,trim,"Metal")
    end
    return handlers.create_parts({name=a.name or (road and "Route" or "Bâtiment"),parts=parts})
end
handlers.create_road=function(a) return geometry(a,true) end
handlers.create_building=function(a) return geometry(a,false) end
local function execute(job)
    local handler=handlers[job.action]
    if not handler then error("Action inconnue") end
    if job.action=="inspect_scene" or job.action=="audit_scene" or job.action=="studio_output" then return handler(job.args) end
    if not allowWrites then error("Modifications désactivées") end
    if RunService:IsRunning() then error("Arrête le test Play avant toute modification") end
    local recording=ChangeHistoryService:TryBeginRecording("VibeForge_"..job.id,"VibeForge : "..job.action)
    if not recording then error("Studio est occupé; impossible d’ouvrir un historique") end
    local ok,result=pcall(handler,job.args)
    ChangeHistoryService:FinishRecording(recording,ok and Enum.FinishRecordingOperation.Commit or Enum.FinishRecordingOperation.Cancel)
    if not ok then error(result) end
    return result
end
-- One loop per edit window. Discovery sends no place details or sync key.
local base="http://127.0.0.1:49173"
local windowId=HttpService:GenerateGUID(false)
local function post(route,body,token)
    return HttpService:RequestAsync({Url=base..route,Method="POST",
        Headers={["Content-Type"]="application/json",["X-VibeForge-Token"]=token},Body=body})
end
local function request(route,data)
    local res=post(route,HttpService:JSONEncode(data),"__VF_CLIENT__")
    if not res.Success then error("HTTP "..res.StatusCode) end
    local reply=HttpService:JSONDecode(res.Body)
    if reply.proof~="__VF_SERVER__" then error("Serveur non reconnu") end
    if reply.error then error(reply.error) end
    return reply.result
end
local function resetLink()
    clearOutput()
    studioId=""
    allowWrites=false
    writeButton.Text="Modifications : désactivées"
end
local function disconnect()
    local previous=studioId
    active=false
    generation+=1
    resetLink()
    connectButton.Text="Reprendre la connexion"
    updateStatus("En pause pour cette scène")
    return previous
end
local function pollOnce(ticket,discovered)
    if not discovered then
        local res=post("/ready","{}","__VF_PROBE__")
        if not res.Success or res.Body~="__VF_PROBE_REPLY__" then error("Serveur non reconnu") end
        if not active or generation~=ticket then return end
    end
    local reply=request("/poll",{window=windowId,id=studioId,studio=game.Name.." · "..tostring(game.PlaceId),writes=allowWrites})
    if not active or generation~=ticket then return end
    if reply.waiting then
        if studioId~="" then resetLink() end
        updateStatus(reply.multiple and "Sélectionne cette scène dans VibeForge • "..windowId:sub(1,6) or "Connexion…")
        return
    end
    assert(type(reply.session)=="string" and #reply.session>0,"Version incompatible")
    if studioId~=reply.session then
        resetLink()
        studioId=reply.session
        captureOutput()
    end
    updateStatus((allowWrites and "Connecté • modifications autorisées" or "Connecté • lecture seule").." • "..windowId:sub(1,6))
    local job=reply.job
    if job and job.id then
        local success,result=pcall(execute,job)
        if not active or generation~=ticket then return end
        request("/result",{id=job.id,studioId=studioId,ok=success,result=success and result or nil,error=not success and tostring(result) or nil})
    end
end
local function connect()
    if active then return end
    active=true
    generation+=1
    local ticket=generation
    connectButton.Text="Mettre en pause"
    updateStatus("Recherche de VibeForge…")
    task.spawn(function()
        local discovered=false
        local delay=0.6
        while active and generation==ticket do
            local ok,reason=pcall(pollOnce,ticket,discovered)
            if not active or generation~=ticket then break end
            discovered=ok
            if ok then
                delay=0.6
            else
                resetLink()
                local err=string.lower(tostring(reason))
                if err:find("permission") or err:find("denied") or err:find("not allowed") or err:find("disabled") then
                    disconnect()
                    updateStatus("Autorise 127.0.0.1 pour Sync V2 dans les permissions des plugins, puis reprends la connexion.")
                    break
                elseif err:find("non reconnu") or err:find("403") then
                    updateStatus("Vérifie le plugin dans les paramètres de VibeForge puis relance Studio.")
                else
                    updateStatus("En attente de VibeForge • nouvelle tentative automatique")
                end
                delay=math.min(8,delay*2)
            end
            task.wait(delay)
        end
    end)
end
button.Click:Connect(function() widget.Enabled=not widget.Enabled end)
connectButton.MouseButton1Click:Connect(function()
    if active then
        local previous=disconnect()
        if previous~="" then pcall(request,"/leave",{window=windowId,id=previous}) end
    else
        connect()
    end
end)
writeButton.MouseButton1Click:Connect(function()
    if not active or studioId=="" then updateStatus("Attends la connexion à VibeForge.") return end
    allowWrites=not allowWrites
    writeButton.Text=allowWrites and "Modifications : autorisées" or "Modifications : désactivées"
end)
plugin.Unloading:Connect(disconnect)
if RunService:IsEdit() then connect() end
