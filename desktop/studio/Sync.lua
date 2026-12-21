-- VibeForge Sync 2 managed plugin
local HttpService = game:GetService("HttpService")
local ChangeHistoryService = game:GetService("ChangeHistoryService")
local RunService = game:GetService("RunService")
local toolbar = plugin:CreateToolbar("VibeForge")
local button = toolbar:CreateButton("VibeForgeSyncV2", "Afficher VibeForge et la cible de l’IA", "rbxasset://textures/sparkle.png", "VibeForge")
button.ClickableWhenViewportHidden=true
local widgetInfo = DockWidgetPluginGuiInfo.new(Enum.InitialDockState.Right, false, false, 320, 455, 254, 260)
local created,widget=pcall(function()
    return plugin:CreateDockWidgetPluginGuiAsync("VibeForgeSyncV2",widgetInfo)
end)
if not created then widget=plugin:CreateDockWidgetPluginGui("VibeForgeSyncV2",widgetInfo) end
widget.Title = "VibeForge"
local function create(class, props, parent)
    local obj = Instance.new(class)
    for k,v in pairs(props) do obj[k] = v end
    obj.Parent = parent
    return obj
end
local active,allowWrites,linking=false,false,false
local studioId=""
local generation=0
local windowId=HttpService:GenerateGUID(false)
local selection=game:GetService("Selection")
local pinned={}
local focusVersion=0
local panel={}
do
    local rgb=Color3.fromRGB
    local bg,card,line=rgb(17,18,23),rgb(27,28,36),rgb(51,52,66)
    local ink,muted,accent,mint=rgb(243,242,250),rgb(170,172,192),rgb(193,175,255),rgb(139,233,193)
    local surface=create("ScrollingFrame",{Name="VibeForge",BackgroundColor3=bg,BorderSizePixel=0,Size=UDim2.fromScale(1,1),
        ScrollBarThickness=3,ScrollBarImageColor3=line,ScrollingDirection=Enum.ScrollingDirection.Y,CanvasSize=UDim2.fromOffset(0,421)},widget)
    local function round(obj,r)
        create("UICorner",{CornerRadius=UDim.new(0,r)},obj)
        return obj
    end
    local function block(parent,x,y,w,h,fill,r)
        return round(create("Frame",{Position=UDim2.fromOffset(x,y),Size=w>0 and UDim2.fromOffset(w,h) or UDim2.new(1,w,0,h),BackgroundColor3=fill,BorderSizePixel=0},parent),r)
    end
    local function text(parent,x,y,w,h,value,size,tint,bold)
        return create("TextLabel",{Position=UDim2.fromOffset(x,y),Size=w>0 and UDim2.fromOffset(w,h) or UDim2.new(1,w,0,h),
            BackgroundTransparency=1,Text=value,Font=bold and Enum.Font.GothamMedium or Enum.Font.Gotham,
            TextColor3=tint,TextSize=size,TextXAlignment=Enum.TextXAlignment.Left,TextTruncate=Enum.TextTruncate.AtEnd},parent)
    end
    local function action(parent,x,y,w,h,value)
        return round(create("TextButton",{Position=UDim2.fromOffset(x,y),Size=w>0 and UDim2.fromOffset(w,h) or UDim2.new(1,w,0,h),
            Text=value,TextSize=13,Font=Enum.Font.GothamMedium,BackgroundColor3=line,TextColor3=ink,BorderSizePixel=0},parent),8)
    end
    -- The same three-bar mark as the desktop app, drawn with native controls.
    local logo=block(surface,16,16,32,32,rgb(26,53,45),9)
    for i,h in ipairs({12,20,14}) do block(logo,7+7*(i-1),16-h/2,4,h,i==2 and rgb(166,249,210) or rgb(105,203,162),2) end
    text(surface,57,15,-157,34,"VibeForge",17,ink,true)
    local chip=block(surface,0,20,93,24,card,12)
    chip.Position=UDim2.new(1,-109,0,20)
    local dot=block(chip,9,9,6,6,muted,3)
    local badge=text(chip,21,0,-23,24,"En attente",11,muted,true)
    text(surface,17,68,-108,16,"SCÈNE",11,muted,true)
    local code=text(surface,0,68,74,16,"#"..windowId:sub(1,6),11,muted,false)
    code.TextXAlignment=Enum.TextXAlignment.Right
    code.Position=UDim2.new(1,-90,0,68)
    local name=text(surface,16,88,-32,25,game.Name,19,ink,true)
    local hint=text(surface,17,116,-34,44,"Recherche de VibeForge…",12,muted,false)
    hint.TextTruncate=Enum.TextTruncate.None
    hint.TextWrapped=true
    hint.TextYAlignment=Enum.TextYAlignment.Top
    local target=block(surface,15,168,-30,105,card,12)
    create("UIStroke",{Thickness=1,Color=line},target)
    local caption=text(target,13,10,-26,15,"CIBLE DE L’IA",11,accent,true)
    local focus=text(target,13,30,-26,24,"Aucune sélection",14,ink,true)
    panel.pin=action(target,11,61,-22,33,"Épingler la sélection")
    panel.frame=action(surface,15,287,-30,37,"Cadrer la sélection")
    local history=text(surface,17,333,-34,20,"Aucune activité",12,muted,false)
    block(surface,16,365,-32,1,line,0)
    panel.pause=action(surface,12,375,107,32,"Pause")
    panel.profile=action(surface,0,375,125,32,"Lier mon profil")
    panel.profile.Position=UDim2.new(1,-136,0,375)
    for _,b in ipairs({panel.pause,panel.profile}) do
        b.BackgroundTransparency=1
        b.TextColor3=muted
        b.TextSize=12
        b.MouseEnter:Connect(function() b.TextColor3=ink end)
        b.MouseLeave:Connect(function() b.TextColor3=muted end)
    end
    panel.pause.TextXAlignment=Enum.TextXAlignment.Left
    panel.profile.TextXAlignment=Enum.TextXAlignment.Right
    function panel.targets()
        local locked=#pinned>0
        local items=locked and pinned or selection:Get()
        local n=#items
        caption.Text=locked and "CIBLE ÉPINGLÉE" or "CIBLE DE L’IA"
        caption.TextColor3=locked and mint or accent
        focus.Text=n==0 and "Sélectionne un objet" or n==1 and items[1].Name or tostring(n).." objets"
        local enabled=studioId~="" and (locked or (n>0 and n<=24))
        panel.pin.Active=enabled
        panel.pin.AutoButtonColor=enabled
        panel.pin.Text=locked and "Libérer la sélection" or n>24 and "24 objets maximum" or "Épingler la sélection"
        panel.pin.BackgroundColor3=enabled and (locked and rgb(36,67,58) or accent) or line
        panel.pin.TextColor3=enabled and (locked and mint or bg) or muted
    end
    panel.liveSync="off"
    function panel.render(message)
        local live=studioId~=""
        local tone=live and mint or active and accent or muted
        badge.Text=live and "Connecté" or active and "En attente" or "En pause"
        dot.BackgroundColor3=tone
        badge.TextColor3=tone
        chip.BackgroundColor3=live and rgb(27,53,46) or card
        name.Text=game.Name
        panel.frame.Active=live
        panel.frame.AutoButtonColor=live
        panel.frame.TextColor3=live and ink or muted
        panel.frame.BackgroundColor3=live and rgb(44,40,74) or card
        panel.pause.Text=active and "Mettre en pause" or "Reprendre"
        if not linking then
            local sync=allowWrites and (panel.liveSync=="synced" and "actif" or panel.liveSync=="watching" and "en attente") or "désactivé"
            local mode=panel.studioAll and "IA autorisée à tout faire" or panel.autonomous and "Autorisations personnalisées" or "Validation manuelle"
            hint.Text=live and (mode.."\n"..(allowWrites and "Édition active" or "Test en cours").." • Live Sync "..sync) or message
        end
        if widget.Enabled then panel.targets() end
    end
    function panel.activity(label,failed)
        history.Text=label
        history.TextColor3=failed and rgb(255,172,154) or muted
    end
    panel.message=hint
    selection.SelectionChanged:Connect(panel.targets)
    panel.targets()
    widget:GetPropertyChangedSignal("Enabled"):Connect(function() button:SetActive(widget.Enabled) if widget.Enabled then panel.targets() end end)
    button:SetActive(widget.Enabled)
end
local connectButton,profileButton,statusLabel=panel.pause,panel.profile,panel.message
local function updateStatus(text) panel.render(text) end
profileButton.MouseButton1Click:Connect(function()
    if linking then return end
    linking=true
    profileButton.Text="Association…"
    local ok,message=pcall(function()
        local userId=game:GetService("StudioService"):GetUserId()
        if userId<=0 then return "Connecte-toi à Roblox dans Studio." end
        local function send(path)
            local res=HttpService:RequestAsync({
                Url="http://localhost:49174/"..path,Method="POST",Body="{}",
                Headers={["Content-Type"]="application/json",["X-VibeForge-Profile"]="__VF_PROFILE__"}
            })
            assert(res.Success and res.Body=="__VF_PROFILE_PROOF__","Application non reconnue")
        end
        send("ready")
        send("profile/"..tostring(userId))
        return "Identifiant transmis. Vérifie ton profil dans VibeForge."
    end)
    profileButton.Text=if ok then "Profil Roblox" else "Réessayer"
    statusLabel.Text=ok and message or "Dans VibeForge, ouvre ton compte et choisis « Associer via Studio ». Autorise la requête HTTP locale."
    task.delay(4,function()
        linking=false
        profileButton.Text="Lier mon profil"
        if not active then statusLabel.Text="En pause pour cette scène" end
    end)
end)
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
-- Session-local handles avoid confusing two objects with the same full name.
local handles,back,plan={},{},nil
local nextRef=0
local function resetContext()
    handles={}
    back={}
    nextRef=0
    pinned={}
    focusVersion+=1
    plan=nil
    panel.activity("Aucune activité")
end
local function alive(o)
    return o and o:IsDescendantOf(workspace) and not o:IsA("Terrain")
end
local function allowed(o)
    return alive(o) and (o:IsA("BasePart") or o:IsA("Model") or o:IsA("Folder") or o:IsA("Light") or o:IsA("Attachment"))
end
local function ref(o)
    if back[o] then return back[o] end
    nextRef+=1
    local id=studioId.."/"..nextRef
    local expired=studioId.."/"..(nextRef-2048)
    if handles[expired] then back[handles[expired]]=nil handles[expired]=nil end
    handles[id]=o
    back[o]=id
    return id
end
local function resolve(id)
    local o=handles[id]
    assert(allowed(o),"Objet supprimé ou référence expirée. Relis la scène.")
    return o
end
local function xyz(v) return {v.X,v.Y,v.Z} end
local function describe(o,detail)
    local row={id=ref(o),path=shortPath(o),class=o.ClassName}
    if o:IsA("BasePart") then
        row.position=xyz(o.Position)
        row.size=xyz(o.Size)
        row.color="#"..o.Color:ToHex()
        row.material=o.Material.Name
        row.anchored=o.Anchored
        row.collidable=o.CanCollide
        if detail then
            row.rotation=xyz(o.Orientation)
            row.transparency=o.Transparency
            row.locked=o.Locked
            row.frame={o.CFrame:GetComponents()}
        end
    elseif o:IsA("Model") and detail then
        local ok,frame,size=pcall(function() return o:GetBoundingBox() end)
        if ok then row.position=xyz(frame.Position) row.size=xyz(size) end
    elseif o:IsA("Light") then
        row.brightness=o.Brightness
        row.color="#"..o.Color:ToHex()
        row.enabled=o.Enabled
    elseif o:IsA("Attachment") then
        row.position=xyz(o.WorldPosition)
    end
    if detail then
        local children=o:GetChildren()
        row.childCount=#children
        row.children={}
        for i,child in ipairs(children) do
            if i>10 then row.more=true break end
            if allowed(child) then table.insert(row.children,{id=ref(child),class=child.ClassName,path=shortPath(child)}) end
        end
    end
    return row
end
local function forgetPin()
    pinned={}
    plan=nil
    focusVersion+=1
    panel.targets()
end
panel.pin.MouseButton1Click:Connect(function()
    if #pinned>0 then forgetPin() return end
    local items=selection:Get()
    if studioId=="" or #items==0 or #items>24 then return end
    for _,o in ipairs(items) do
        if not allowed(o) then panel.activity("Choisis un objet 3D dans Workspace.",true) return end
    end
    pinned=table.clone(items)
    focusVersion+=1
    panel.targets()
    panel.activity("Cible disponible pour ton agent")
end)
panel.frame.MouseButton1Click:Connect(function()
    if studioId=="" or not RunService:IsEdit() then return end
    local camera=workspace.CurrentCamera
    local items=#pinned>0 and pinned or selection:Get()
    if not camera or #items==0 or #items>24 then panel.activity("Choisis 1 à 24 pièces ou modèles",true) return end
    local lo,hi
    for _,obj in ipairs(items) do
        if not alive(obj) then continue end
        local cf,size
        if obj:IsA("BasePart") then cf,size=obj.CFrame,obj.Size
        elseif obj:IsA("Model") then cf,size=obj:GetBoundingBox() end
        if cf then
            local r=Vector3.one*size.Magnitude*0.5
            local x,y=cf.Position-r,cf.Position+r
            lo=lo and lo:Min(x) or x
            hi=hi and hi:Max(y) or y
        end
    end
    if not lo then panel.activity("Choisis une pièce ou un modèle",true) return end
    local center=(lo+hi)*0.5
    local distance=math.max(4,(hi-lo).Magnitude*0.6/math.sin(math.rad(camera.FieldOfView/2)))
    camera.CFrame=CFrame.lookAt(center-camera.CFrame.LookVector*distance,center,camera.CFrame.UpVector)
    camera.Focus=CFrame.new(center)
end)
local function context()
    local items=#pinned>0 and pinned or selection:Get()
    local r={session=studioId,placeId=game.PlaceId,mode=RunService:IsEdit() and "edit" or "play",units="studs",
        selection={},pinned=#pinned>0,selectedCount=#items,writes=allowWrites,focus=focusVersion}
    local camera=workspace.CurrentCamera
    if camera then
        r.camera={position=xyz(camera.CFrame.Position),look=xyz(camera.CFrame.LookVector),fieldOfView=camera.FieldOfView}
    end
    for i,o in ipairs(items) do
        if i>24 then r.partial=true break end
        if allowed(o) then table.insert(r.selection,describe(o,true)) else r.partial=true end
    end
    return r
end
local function search(a)
    local needle=string.lower(a.name or "")
    local class=a.class or ""
    local root=a.root and resolve(a.root) or workspace
    assert(#needle<=128 and #class<=64 and (#needle>0 or #class>0 or root~=workspace),"Précise un nom, une classe ou une racine.")
    local limit=math.clamp(math.floor(tonumber(a.limit) or 20),1,50)
    local results={items={},visited=0,partial=false}
    local queue={root}
    local front=1
    while front<=#queue do
        local current=queue[front]
        front+=1
        if current~=root and allowed(current) and (class=="" or current:IsA(class))
            and (#needle==0 or string.find(string.lower(current.Name),needle,1,true)) then
            if #results.items>=limit then results.partial=true break end
            table.insert(results.items,describe(current,false))
        end
        for _,child in ipairs(current:GetChildren()) do
            if #queue>=6001 then results.partial=true break end
            table.insert(queue,child)
        end
        results.visited=front-2
        if front%500==0 then task.wait() end
    end
    return results
end
-- One bounded spatial read for layout planning. Nothing is selected or moved.
local function survey(a)
    local result=context()
    local radius=a.radius or 24
    local samples=a.grid or 3
    assert(type(radius)=="number" and radius>=1 and radius<=512,"Rayon de 1 à 512 studs")
    assert(samples==1 or samples==3 or samples==5,"Grille de 1, 3 ou 5 points par côté")
    local params=RaycastParams.new()
    params.RespectCanCollide=true
    local function hit(ray)
        local obj=ray.Instance
        return {position=xyz(ray.Position),normal=xyz(ray.Normal),material=ray.Material.Name,
            id=allowed(obj) and ref(obj) or nil,object=shortPath(obj)}
    end
    local center
    if a.center then
        assert(type(a.center)=="table" and #a.center==3,"Centre [x,y,z] en studs attendu")
        center=vec(a.center)
    else
        local cam=workspace.CurrentCamera
        assert(cam,"Indique le centre de la zone à examiner.")
        local ray=workspace:Raycast(cam.CFrame.Position,cam.CFrame.LookVector*2048,params)
        if ray then result.aim=hit(ray) end
        center=ray and ray.Position or cam.CFrame.Position+cam.CFrame.LookVector*32
    end
    result.center=xyz(center)
    result.radius=radius
    result.samples={}
    result.nearby={}
    local spacing=samples==1 and 0 or 2*radius/(samples-1)
    local half=(samples-1)/2
    for z=-half,half do
        for x=-half,half do
            local at=center+Vector3.new(x*spacing,0,z*spacing)
            local ray=workspace:Raycast(at+Vector3.new(0,8,0),Vector3.new(0,-520,0),params)
            table.insert(result.samples,ray and hit(ray) or {miss=true,origin=xyz(at)})
        end
    end
    local options=OverlapParams.new()
    options.MaxParts=129
    local parts=workspace:GetPartBoundsInBox(CFrame.new(center),Vector3.new(radius*2,math.min(128,radius*2),radius*2),options)
    table.sort(parts,function(l,r) return (l.Position-center).Magnitude<(r.Position-center).Magnitude end)
    for i,p in ipairs(parts) do
        if i>24 then result.partial=true break end
        if allowed(p) then
            local row=describe(p,false)
            row.rotation=xyz(p.Orientation)
            row.locked=p.Locked
            table.insert(result.nearby,row)
        end
    end
    result.note="Studs. Rays start 8 studs above center. These are first solid surfaces, including roofs. Nearby bounds can overlap empty space."
    return result
end

local function inspect(a)
    assert(type(a.ids)=="table" and #a.ids>=1 and #a.ids<=24,"1 à 24 identifiants attendus")
    local items={}
    for _,id in ipairs(a.ids) do table.insert(items,describe(resolve(id),true)) end
    return {items=items}
end
-- The agent only proposes a delta. The plugin computes the before/after
-- values from the actual pinned instances and stores a short-lived plan.
local function safePart(p)
    if not (alive(p) and p:IsA("BasePart") and p.Anchored and not p.Locked) then return false end
    for _,other in ipairs(p:GetConnectedParts(true)) do if other~=p then return false end end
    return true
end
local function prepare(a)
    local direct=a._direct==true and panel.studioAll==true and #pinned==0
    assert(allowWrites and RunService:IsEdit() and (direct or #pinned>0),"Épingle les pièces ou utilise le mode complet dans VibeForge.")
    assert(a.focus==focusVersion and a.session==studioId,"Cible modifiée. Relis scene_context.")
    assert(type(a.changes)=="table" and #a.changes>=1 and #a.changes<=24,"Liste de modifications incorrecte")
    local staged={token=HttpService:GenerateGUID(false),version=focusVersion,time=os.clock(),items={}}
    local preview={}
    local seen={}
    for _,change in ipairs(a.changes) do
        local part=resolve(change.id)
        assert((direct or table.find(pinned,part)) and not seen[part] and safePart(part),"Cible hors sélection, dupliquée, mobile, verrouillée ou assemblée.")
        seen[part]=true
        assert(change.offset or change.size or change.color or change.yaw,"Modification vide")
        for _,field in ipairs({"size","offset"}) do
            local value=change[field]
            assert(value==nil or (type(value)=="table" and #value==3),"Trois coordonnées attendues.")
        end
        local offset=vec(change.offset)
        local size=change.size and vec(change.size) or part.Size
        local yaw=change.yaw or 0
        assert(type(yaw)=="number" and math.abs(yaw)<=360 and offset.Magnitude<=512,"Déplacement ou angle invalide")
        assert(math.min(size.X,size.Y,size.Z)>=0.035 and math.max(size.X,size.Y,size.Z)<=512,"Dimensions invalides")
        if change.color then assert(type(change.color)=="string" and change.color:match("^#%x%x%x%x%x%x$"),"Couleur #RRGGBB attendue") end
        local tint=change.color and Color3.fromHex(change.color) or part.Color
        local frame=(part.CFrame+offset)*CFrame.Angles(0,math.rad(yaw),0)
        table.insert(staged.items,{object=part,oldFrame=part.CFrame,oldSize=part.Size,oldColor=part.Color,
            path=part:GetFullName(),frame=frame,size=size,tint=tint})
        table.insert(preview,{path=shortPath(part),id=change.id,position={xyz(part.Position),xyz(frame.Position)},size={xyz(part.Size),xyz(size)},color={"#"..part.Color:ToHex(),"#"..tint:ToHex()},yaw=yaw})
    end
    plan=staged
    return {token=plan.token,changes=preview}
end
local function applyPlan(a)
    assert(allowWrites and RunService:IsEdit(),"Modifications indisponibles")
    local batch=plan
    assert(batch and batch.token==a.token and batch.version==focusVersion and os.clock()-batch.time<=100,"Aperçu expiré. Aucune modification.")
    plan=nil
    for _,item in ipairs(batch.items) do
        local p=item.object
        assert(safePart(p) and p:GetFullName()==item.path and p.CFrame==item.oldFrame and p.Size==item.oldSize and p.Color==item.oldColor,
            "Une pièce a changé depuis l’aperçu. Modification annulée.")
    end
    local updated={}
    for _,item in ipairs(batch.items) do
        local p=item.object
        p.Size=item.size
        p.CFrame=item.frame
        p.Color=item.tint
        table.insert(updated,describe(p,false))
    end
    return {updated=updated}
end

local handlers={}
handlers.scene_context=context
handlers.survey_scene=survey
handlers.search_scene=search
handlers.inspect_objects=inspect
handlers.preview_selection=prepare
handlers.edit_selection=function(a)
    if a._direct==true then
        assert(panel.studioAll,"Mode complet désactivé")
        return applyPlan(prepare(a))
    end
    return applyPlan(a)
end
handlers.inspect_scene=scene
handlers.audit_scene=function() return audit(workspace:FindFirstChild("VibeForge")) end
handlers.studio_output=output
handlers.create_parts=function(a)
    if type(a.parts)~="table" or #a.parts<1 or #a.parts>400 then error("1 à 400 pièces attendues") end
    if a.key then
        assert(type(a.key)=="string" and #a.key<=96 and a.key:match("^[%w_%-%.]+$"),"Clé de modèle invalide")
        for _,previous in ipairs(getRoot():GetChildren()) do
            if previous:IsA("Model") and previous:GetAttribute("VibeForgeBuildKey")==a.key then
                return {status="existing",created=false,model=previous.Name,id=ref(previous),path=previous:GetFullName(),
                    note="Key already present. No changes applied. Inspect this model before editing."}
            end
        end
    end
    if a.origin then assert(type(a.origin)=="table" and #a.origin==3,"Origine [x,y,z] requise") end
    local yaw=a.yaw or 0
    assert(type(yaw)=="number" and math.abs(yaw)<=360,"Angle du modèle hors limites")
    local origin=CFrame.new(vec(a.origin))*CFrame.Angles(0,math.rad(yaw),0)
    local model=Instance.new("Model")
    if a.key then model:SetAttribute("VibeForgeBuildKey",a.key) end
    model.Name=tostring(a.name or "Modèle Forge"):sub(1,70)
    for _,p in ipairs(a.parts) do
        local size=vec(p.size)
        if math.min(size.X,size.Y,size.Z)<0.035 or math.max(size.X,size.Y,size.Z)>500 then error("Dimensions invalides") end
        local part=Instance.new(p.shape=="Wedge" and "WedgePart" or "Part")
        part.Name=tostring(p.name or "Pièce"):sub(1,70)
        part.Size=size
        part.CFrame=origin*CFrame.new(vec(p.position))*angle(p.rotation)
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
    local objects={}
    for i,part in ipairs(model:GetChildren()) do
        if i>24 then break end
        table.insert(objects,{id=ref(part),index=i,name=part.Name,position=xyz(part.Position)})
    end
    return {status="created",created=true,id=ref(model),objects=objects,partial=#a.parts>#objects,model=model.Name,parts=#a.parts,path=model:GetFullName(),audit=ok and report or {partial=true,error="Audit indisponible"}}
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
    local function varied(value,spread,limit)
        local middle=math.clamp(value,0.2,limit)
        local delta=middle*math.clamp(tonumber(spread) or 0,0,0.9)
        return NumberRange.new(middle-delta,middle+delta)
    end
    if a.speed then emitter.Speed=varied(a.speed,a.speedVariance,15) end
    if a.lifetime then emitter.Lifetime=varied(a.lifetime,a.lifetimeVariance,5) end
    local directions={up=Enum.NormalId.Top,down=Enum.NormalId.Bottom,left=Enum.NormalId.Left,right=Enum.NormalId.Right}
    emitter.EmissionDirection=directions[a.direction] or Enum.NormalId.Top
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
-- The script is fixed. Asset data only populates bounded attributes.
local function field(p,f)
    local behavior=Instance.new("Script")
    behavior.Name="VFParticles"
    behavior.RunContext=Enum.RunContext.Client
    behavior:SetAttribute("Tint",color(f.color))
    behavior:SetAttribute("Velocity",vec(f.velocity))
    for k,bounds in pairs({count={1,36},radius={0.02,0.5},bounce={0,0.95},gravity={0,100},
        jitter={0,24},turbulence={0,50},life={0.2,5},pulse={0,4},seed={0,100000}}) do
        behavior:SetAttribute(k,math.clamp(tonumber(f[k]) or bounds[1],bounds[1],bounds[2]))
    end
    behavior.Source=[=[
local origin=script.Parent
local a=script:GetAttributes()
local rng=Random.new(a.seed)
local filter=RaycastParams.new()
filter.FilterType=Enum.RaycastFilterType.Exclude
filter.FilterDescendantsInstances={origin}
filter.RespectCanCollide=true
local pool={}
local light
if a.pulse>0 then
    light=Instance.new("PointLight")
    light.Color=a.Tint
    light.Range=10
    light.Parent=origin
end
local function reset(s)
    s.t=0
    s.x=origin.Position
    s.v=a.Velocity+rng:NextUnitVector()*rng:NextNumber(0,a.jitter)
end
for i=1,a.count do
    local dot=Instance.new("Part")
    dot.Shape=Enum.PartType.Ball
    dot.Anchored=true
    dot.CanCollide=false
    dot.CanQuery=false
    dot.CanTouch=false
    dot.CastShadow=false
    dot.Material=Enum.Material.Neon
    dot.Color=a.Tint
    dot.Size=Vector3.one*a.radius*2
    dot.Transparency=1
    dot.Parent=origin
    local s={dot=dot}
    reset(s)
    s.t=-a.life*(i-1)/a.count
    pool[i]=s
end
local time=0
local last=os.clock()
while origin:IsDescendantOf(workspace) and script.Parent==origin do
    local camera=workspace.CurrentCamera
    if not camera or (camera.CFrame.Position-origin.Position).Magnitude>180 then
        if light then light.Enabled=false end
        for _,s in ipairs(pool) do s.dot.Transparency=1 end
        task.wait(0.35)
        last=os.clock()
    else
        task.wait(0.04)
        if not origin.Parent or script.Parent~=origin then break end
        local now=os.clock()
        local dt=math.min(now-last,0.08)
        last=now
        time+=dt
        if light then
            light.Enabled=true
            light.Brightness=a.pulse*(0.6+0.4*math.sin(5*time))
        end
        for i,s in ipairs(pool) do
            s.t+=dt
            if s.t<0 then continue end
            if s.t>=a.life then reset(s) end
            local gust=Vector3.new(math.noise(time,i*0.13),0,math.noise(i*0.17,time))
            s.v+=(gust*a.turbulence-Vector3.yAxis*a.gravity)*dt
            local move=s.v*dt
            local hit=move.Magnitude>0.00001 and workspace:Raycast(s.x,move,filter)
            if hit then
                s.x=hit.Position+hit.Normal*a.radius
                s.v-=hit.Normal*((1+a.bounce)*s.v:Dot(hit.Normal))
            else
                s.x+=move
            end
            s.dot.Position=s.x
            s.dot.Transparency=(s.t/a.life)^2
        end
    end
end
for _,s in ipairs(pool) do s.dot:Destroy() end
if light then light:Destroy() end
]=]
    behavior.Parent=p
end

handlers.create_vfx=function(a)
    local p=anchor(a)
    if a.area then
        local side=math.clamp(tonumber(a.area) or 0.2,0.2,240)
        p.Size=Vector3.new(side,0.2,side)
    end
    if a.emitters then
        assert(#a.emitters>=1 and #a.emitters<=6,"Nombre de couches invalide")
        for _,layer in ipairs(a.emitters) do emit(p,layer) end
    elseif not a.field then
        emit(p,a)
    end
    if a.field then field(p,a.field) end
    p.Parent=getRoot()
    return {name=p.Name,preset=a.preset}
end
handlers.create_sound=function(a)
    if type(a.assetId)~="string" or not string.match(a.assetId,"^%d+$") then error("ID audio numérique requis") end
    local p=anchor(a)
    local sound=Instance.new("Sound")
    sound.SoundId="rbxassetid://"..a.assetId
    sound.Volume=math.clamp(tonumber(a.volume) or 0.5,0,2)
    sound.RollOffMinDistance=math.clamp(tonumber(a.minDistance) or 10,0.1,1000)
    sound.RollOffMaxDistance=math.clamp(tonumber(a.maxDistance) or 1000,sound.RollOffMinDistance,10000)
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
local function renderUI(a,wall,face)
    assert(type(a.elements)=="table" and #a.elements>0 and #a.elements<=150, "Éléments d’interface invalides")
    local gui=Instance.new(wall and "SurfaceGui" or "ScreenGui")
    gui.Name=tostring(a.name or "Forge HUD"):sub(1,70)
    if wall then
        gui.Adornee=wall
        gui.Face=face
        gui.Name="VFPoster"
        gui.SizingMode=Enum.SurfaceGuiSizingMode.FixedSize
        gui.CanvasSize=Vector2.new(a.width or 1280,a.height or 720)
    else gui.ResetOnSpawn=false end
    gui.ZIndexBehavior=Enum.ZIndexBehavior.Global
    gui:SetAttribute("VibeForgeManaged",true)
    local container=gui
    if a.referenceAspect and not wall then
        container=Instance.new("Frame")
        container.Name="VectorCanvas"
        container.BackgroundTransparency=1
        container.Size=UDim2.fromScale(1,1)
        container.Position=UDim2.fromScale(0.5,0.5)
        container.AnchorPoint=Vector2.new(0.5,0.5)
        create("UIAspectRatioConstraint",{AspectRatio=math.clamp(a.referenceAspect,0.25,8)},container)
        container.Parent=gui
    end
    local layers={}
    local function fraction(x) return math.clamp(tonumber(x) or 0,0,1) end
    for i,item in ipairs(a.elements) do
        local kind=item.type
        local class=kind=="button" and "TextButton" or kind=="label" and "TextLabel" or "Frame"
        local box=Instance.new(class)
        box.Name=tostring(item.name or kind):sub(1,64)
        box.Position=UDim2.fromScale(fraction(item.x),fraction(item.y))
        box.Size=UDim2.fromScale(fraction(item.w),fraction(item.h))
        if kind=="stroke" then
            box.AnchorPoint=Vector2.new(0.5,0.5)
            box.Size=UDim2.fromScale(math.clamp(item.w,0,4),fraction(item.h))
        end
        box.BorderSizePixel=0
        box.Rotation=math.clamp(tonumber(item.rotation) or 0,-180,180)
        box.ZIndex=i*2
        local fill=Color3.fromHex(item.color or "#90EDC2")
        box.BackgroundColor3=fill
        if (item.outline or 0)>0 then
            create("UIStroke",{ApplyStrokeMode=Enum.ApplyStrokeMode.Border,Thickness=item.outline,Color=Color3.new(1,1,1),Transparency=0.55},box)
        end
        if item.gradient and (kind=="frame" or kind=="button") then
            local surface=box
            if kind=="button" then
                box.BackgroundTransparency=1
                surface=create("Frame",{Name="Surface",BackgroundColor3=fill,Size=UDim2.fromScale(1,1),BorderSizePixel=0,ZIndex=i*2-1},box)
                create("UICorner",{CornerRadius=UDim.new(0,math.clamp(tonumber(item.radius) or 8,0,100))},surface)
            end
            create("UIGradient",{Color=ColorSequence.new(Color3.new(1,1,1),color(item.gradient)),Rotation=math.clamp(tonumber(item.gradientAngle) or 90,-360,360)},surface)
        end
        if class~="Frame" then
            box.TextStrokeTransparency=1-fraction(item.textStroke)
            box.Font=item.font=="mono" and Enum.Font.Code or item.font=="bold" and Enum.Font.GothamBold or Enum.Font.GothamMedium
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
                box.TextColor3=item.textColor and Color3.fromHex(item.textColor) or fill.G>0.6 and Color3.fromRGB(17,29,25) or Color3.new(1,1,1)
            end
        end
        if kind=="bar" then
            box.BackgroundColor3=Color3.fromRGB(45,63,69)
            create("Frame",{Name="Fill",Size=UDim2.fromScale(fraction(item.value),1),BackgroundColor3=fill,BorderSizePixel=0,ZIndex=i*2+1},box)
        end
        if item.radius or kind=="button" then create("UICorner",{CornerRadius=UDim.new(0,math.clamp(tonumber(item.radius) or 8,0,100))},box) end
        box.Parent=container
        layers[i]=box
    end
    local links=false
    for i,item in ipairs(a.elements) do
        local el=layers[i]
        el.Visible=not item.hidden
        if item.type=="button" and item.toggle and item.toggle~="" then
            el:SetAttribute("ToggleTarget",item.toggle)
            el:SetAttribute("Transition",math.clamp(tonumber(item.transition) or 0,0,1))
            links=true
        end
    end
    if links and not wall then
        local behavior=Instance.new("LocalScript")
        behavior.Name="ToggleLayers"
        behavior.Source=[=[
for _,button in ipairs(script.Parent:GetChildren()) do
    local name=button:GetAttribute("ToggleTarget")
    if name and button:IsA("GuiButton") then
        local layer=script.Parent:FindFirstChild(name)
        if layer and layer:IsA("GuiObject") then
            local rest=layer.Position
            local tween
            button.Activated:Connect(function()
                if tween then tween:Cancel() end
                layer.Visible=not layer.Visible
                local duration=button:GetAttribute("Transition") or 0
                if layer.Visible and duration>0 then
                    layer.Position=rest-UDim2.fromScale(0,0.01)
                    tween=game:GetService("TweenService"):Create(layer,TweenInfo.new(duration,Enum.EasingStyle.Quad,Enum.EasingDirection.Out),{Position=rest})
                    tween:Play()
                end
            end)
        end
    end
end
]=]
        behavior.Parent=container
    end
    gui.Parent=wall or game:GetService("StarterGui")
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
handlers.create_ui=function(a) return renderUI(a) end
local function numericId(id)
    assert(type(id)=="string" and #id<=16 and id:match("^[1-9]%d*$") and tonumber(id)<=9007199254740991, "ID Roblox invalide")
    return "rbxassetid://"..id
end
local function existingImport(root,a,point,scale)
    for _,obj in ipairs(root:GetDescendants()) do
        if obj:GetAttribute("VibeForgeImport")==a.sourceId then
            assert(obj.Parent.Name==a.folder and obj:GetAttribute("VFAsset")==a.assetId
                and obj:GetAttribute("VFKind")==a.kind and obj:GetAttribute("VFScale")==scale
                and obj:GetAttribute("VFPosition")==point,"Source déjà placée avec des paramètres différents. Vérifie "..obj:GetFullName())
            return {status="existing",path=obj:GetFullName(),assetId=a.assetId}
        end
    end
end
handlers.place_import=function(a)
    assert(studioId==a.session and type(a.sourceId)=="string" and #a.sourceId<=64 and a.sourceId:match("^[%w_-]+$"),"Source invalide")
    assert(type(a.folder)=="string" and #a.folder<=64 and a.folder:match("%S") and not a.folder:find("[/%c\\]"),"Nom de dossier invalide")
    assert(type(a.position)=="table" and #a.position==3,"Position requise")
    local uri=numericId(a.assetId)
    local point,scale=vec(a.position),a.scale or 1
    assert(type(scale)=="number" and scale>=0.01 and scale<=100,"Échelle entre 0,01 et 100")
    local root=getRoot()
    local prior=existingImport(root,a,point,scale)
    if prior then return prior end
    local obj
    if a.kind=="model" then
        local start=os.clock()
        obj=game:GetService("AssetService"):LoadAssetAsync(tonumber(a.assetId))
        assert(os.clock()-start<12,"Chargement trop long, vérifie le modèle puis reprends le placement")
        assert(obj and obj:IsA("Model") and obj:FindFirstChildWhichIsA("BasePart",true),"Modèle Roblox vide")
        for _,child in ipairs(obj:GetDescendants()) do
            if child:IsA("LuaSourceContainer") then obj:Destroy() error("Import refusé : modèle avec code") end
            if child:IsA("BasePart") then child.Anchored=true end
            child:SetAttribute("VibeForgeImport",nil)
        end
        obj:ScaleTo(obj:GetScale()*scale)
        obj:PivotTo(CFrame.new(point)*obj:GetPivot().Rotation)
    else
        assert(a.kind=="audio" and scale==1,"Son attendu sans échelle")
        obj=anchor({name="Audio",position=a.position})
        create("Sound",{SoundId=uri,RollOffMinDistance=4,RollOffMaxDistance=60},obj)
    end
    assert(allowWrites and RunService:IsEdit() and studioId==a.session and root.Parent==workspace,"Session modifiée pendant l’import")
    local folder=root:FindFirstChild(a.folder)
    if not folder then folder=create("Folder",{Name=a.folder},root) end
    assert(folder:IsA("Folder"),"Le nom cible est déjà utilisé par un objet")
    obj.Name=a.kind.."_"..a.assetId
    obj:SetAttribute("VibeForgeImport",a.sourceId)
    obj:SetAttribute("VFAsset",a.assetId)
    obj:SetAttribute("VFKind",a.kind)
    obj:SetAttribute("VFScale",scale)
    obj:SetAttribute("VFPosition",point)
    obj.Parent=folder
    return {status="inserted",path=obj:GetFullName(),assetId=a.assetId,position=xyz(point),scale=scale}
end
-- Fixed behaviours only. No project text is interpolated into Luau.
handlers.link_assets=function(a)
    assert(a.session==studioId and a.focus==focusVersion,"Cible modifiée. Relis scene_context.")
    local target=#pinned==1 and pinned[1] or nil
    if a.targetId then
        assert(a._direct==true and panel.studioAll,"Mode complet requis pour un identifiant direct.")
        local named=resolve(a.targetId)
        assert(#pinned==0 or target==named,"Une autre cible est épinglée.")
        target=named
    end
    assert(allowed(target),"Épingle une cible et relis scene_context")
    assert(not target:IsA("BasePart") or not target.Locked,"Pièce verrouillée")
    if a.kind=="poster" then
        assert(target:IsA("BasePart") and not target:FindFirstChild("VFPoster"),"Choisis un mur sans affiche")
        local face=Enum.NormalId[a.face or "Front"]
        return renderUI(a.poster,target,face)
    end
    local uri=numericId(a.assetId)
    assert(not target:FindFirstChild("VFInteraction"),"Liaison déjà installée")
    local behavior=Instance.new("Script")
    behavior.Name="VFInteraction"
    if a.kind=="door" then
        assert(target:IsA("BasePart") and target.Anchored,"Épingle le battant ancré")
        local degrees,seconds=a.degrees or 90,a.seconds or 0.65
        assert(math.abs(degrees)>=1 and math.abs(degrees)<=150 and seconds>=0.1 and seconds<=8,"Rotation ou durée invalide")
        behavior:SetAttribute("Angle",degrees)
        behavior:SetAttribute("Duration",seconds)
        behavior.Source=[=[
local door=script.Parent
local hinge=CFrame.new(-door.Size.X/2,0,0)
local rest=door.CFrame
local open,busy=false,false
local prompt=script.Prompt
local alpha=Instance.new("NumberValue")
alpha.Changed:Connect(function(value)
    door.CFrame=rest*hinge*CFrame.Angles(0,math.rad(script:GetAttribute("Angle"))*value,0)*hinge:Inverse()
end)
prompt.Parent=door
local sound=script.Latch
sound.Parent=door
prompt.Triggered:Connect(function(player)
    local root=player.Character and player.Character:FindFirstChild("HumanoidRootPart")
    if busy or not root or (root.Position-door.Position).Magnitude>12 then return end
    busy=true
    sound:Play()
    local tween=game:GetService("TweenService"):Create(alpha,TweenInfo.new(script:GetAttribute("Duration"),Enum.EasingStyle.Sine,Enum.EasingDirection.InOut),{Value=open and 0 or 1})
    tween:Play()
    tween.Completed:Wait()
    open=not open
    prompt.ActionText=open and "Fermer" or "Ouvrir"
    busy=false
end)
]=]
        create("Sound",{Name="Latch",SoundId=uri,RollOffMinDistance=3,RollOffMaxDistance=35},behavior)
        create("ProximityPrompt",{Name="Prompt",ActionText="Ouvrir",MaxActivationDistance=9},behavior)
    else
        assert(a.kind=="npc" and target:IsA("Model") and target:FindFirstChildOfClass("Humanoid"),"Épingle un personnage avec Humanoid")
        create("Animation",{Name="Greeting",AnimationId=uri},behavior)
        behavior.Source=[=[
local humanoid=script.Parent:FindFirstChildOfClass("Humanoid")
local animator=humanoid:FindFirstChildOfClass("Animator") or Instance.new("Animator",humanoid)
local track=animator:LoadAnimation(script.Greeting)
track:Play()
]=]
    end
    behavior:SetAttribute("VFKind",a.kind)
    behavior.Parent=target
    return {path=behavior:GetFullName(),kind=a.kind,playbackVerified=false}
end
-- Measure the active Studio process only. Exclude paused/invalid samples.
local function frameStats(requested)
    local target=math.clamp(math.floor(tonumber(requested) or 30),5,90)
    local t0=os.clock()
    local samples={}
    local mode=RunService:IsEdit() and "edit" or "play"
    local total,slow=0,0
    local connection=RunService.Heartbeat:Connect(function(dt)
        if #samples>=target or dt<=0 or dt~=dt then return end
        local ms=1000*dt
        total+=ms
        if ms>1000/30 then slow+=1 end
        table.insert(samples,ms)
    end)
    repeat task.wait(0.05) until #samples>=target or os.clock()-t0>=2.5
    connection:Disconnect()
    table.sort(samples)
    local n=#samples
    local current=RunService:IsEdit() and "edit" or "play"
    local data={mode=mode,requested=target,samples=n,partial=n<target or mode~=current,
        source="Studio Heartbeat",over33ms=slow}
    if n>0 and mode==current then
        data.meanMs=total/n
        data.p95Ms=samples[math.ceil(0.95*n)]
        data.maxMs=samples[n]
    end
    return data
end
handlers.studio_quality=function(a)
    local root=workspace:FindFirstChild("VibeForge")
    local report={geometry=audit(root),clockTime=game:GetService("Lighting").ClockTime,
        camera=context().camera,session=studioId,doors=0,sounds={},parts=0,meshParts=0,
        note="Mesures de scène. Passage réel, écoute et performances mobiles à contrôler en jeu."}
    if a.sampleFrames then report.timing=frameStats(a.sampleFrames) end
    if root then
        for i,obj in ipairs(root:GetDescendants()) do
            if i>10000 then report.partial=true break end
            if obj:IsA("BasePart") then report.parts+=1 end
            if obj:IsA("MeshPart") then report.meshParts+=1 end
            if obj:IsA("Script") and obj:GetAttribute("VFKind")=="door" then report.doors+=1 end
            if obj:IsA("Sound") and #report.sounds<32 then
                table.insert(report.sounds,{path=shortPath(obj),loaded=obj.IsLoaded,min=obj.RollOffMinDistance,max=obj.RollOffMaxDistance,spatial=obj.Parent:IsA("BasePart") or obj.Parent:IsA("Attachment")})
            end
        end
    end
    if a.position then
        local center=vec(a.position)
        local params=OverlapParams.new()
        params.RespectCanCollide=true
        params.MaxParts=30
        local obstacles={}
        for _,obj in ipairs(workspace:GetPartBoundsInBox(CFrame.new(center),Vector3.new(2,5,2),params)) do
            table.insert(obstacles,shortPath(obj))
        end
        report.clearance={center=xyz(center),size={2,5,2},candidates=obstacles,limit=30}
    end
    return report
end

local function perform(job)
    local handler=handlers[job.action]
    if not handler then error("Action inconnue") end
    if job.action=="survey_scene" or job.action=="studio_quality" or job.action=="inspect_scene" or job.action=="audit_scene" or job.action=="studio_output"
        or job.action=="scene_context" or job.action=="search_scene" or job.action=="inspect_objects"
        or job.action=="preview_selection" then return handler(job.args) end
    if not allowWrites then error("Reviens en mode édition") end
    if RunService:IsRunning() then error("Arrête le test Play avant toute modification") end
    local recording=ChangeHistoryService:TryBeginRecording("VibeForge_"..job.id,"VibeForge : "..job.action)
    if not recording then error("Studio est occupé; impossible d’ouvrir un historique") end
    local ok,result=pcall(handler,job.args)
    ChangeHistoryService:FinishRecording(recording,ok and Enum.FinishRecordingOperation.Commit or Enum.FinishRecordingOperation.Cancel)
    if not ok then error(result) end
    return result
end
local actions={
    survey_scene="Analyse du terrain",link_assets="Liaison",place_import="Placement",studio_quality="Qualité en scène",
    scene_context="Contexte de la scène",search_scene="Recherche d’objets",inspect_objects="Inspection 3D",
    preview_selection="Aperçu de la sélection",edit_selection="Correction de la sélection",
    inspect_scene="Lecture de la scène",audit_scene="Contrôle géométrique",studio_output="Lecture des erreurs",
    sync_script="Synchronisation du code",create_parts="Création de pièces",create_road="Création de route",
    create_building="Création de bâtiment",create_animation="Animation",create_vfx="Effets",create_ui="Interface",
    create_sound="Son",create_script="Script"
}
local function execute(job)
    local label=actions[job.action] or "Action Studio"
    panel.activity(label.."…")
    local ok,result=pcall(perform,job)
    if not ok then
        panel.activity("Échec • "..label,true)
        error(result)
    end
    panel.activity(os.date("%H:%M").."   "..label)
    return result
end
-- One loop per edit window. Discovery sends no place details or sync key.
-- Studio can reject numeric loopback URLs as private IPs even for local
-- plugins. Use the supported localhost name for both local services.
local base="http://localhost:49173"
local function connectionHint(reason)
    local err=string.lower(tostring(reason))
    if err:find("private/reserved",1,true) or err:find("private ip",1,true) or err:find("trust check",1,true) then
        return "Studio bloque localhost. Mets Studio à jour et relance-le. [VF-IP]"
    elseif err:find("permission") or err:find("denied") or err:find("not allowed") or err:find("disabled") or err:find("not enabled") then
        return "Accès HTTP refusé. Vérifie localhost dans les permissions du plugin. [VF-HTTP]"
    elseif err:find("non reconnu") or err:find("403") or err:find("incompatible") then
        return "Vérifie le plugin dans les paramètres de VibeForge puis relance Studio. [VF-APP]"
    elseif err:find("connectfail") or err:find("connection refused") or err:find("timedout") or err:find("timeout") or err:find("resolve") then
        return "Ouvre VibeForge et vérifie que la connexion Studio est active. [VF-LOCAL]"
    end
    return "Connexion interrompue. Nouvelle tentative automatique. [VF-SYNC]"
end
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
    resetContext()
    studioId=""
    allowWrites=false
    panel.studioAll=false
    panel.autonomous=false
end
local function disconnect()
    local previous=studioId
    active=false
    generation+=1
    resetLink()
    connectButton.Text="Reprendre"
    updateStatus("En pause pour cette scène")
    return previous
end
local function pollOnce(ticket,discovered)
    if not discovered then
        local res=post("/ready","{}","__VF_PROBE__")
        if not res.Success or res.Body~="__VF_PROBE_REPLY__" then error("Serveur non reconnu") end
        if not active or generation~=ticket then return end
    end
    local editing=RunService:IsEdit()
    local reply=request("/poll",{window=windowId,protocol=5,pins=#pinned,id=studioId,studio=game.Name.." · "..tostring(game.PlaceId),writes=editing})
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
    allowWrites=editing and RunService:IsEdit()
    panel.studioAll=reply.studioAll==true
    panel.autonomous=reply.autonomous==true
    panel.liveSync=reply.liveSync or "off"
    updateStatus((allowWrites and "Connecté • modifications autorisées" or "Connecté • test en cours").." • "..windowId:sub(1,6))
    local job=reply.job
    if job and job.id then
        -- AssetService can yield beyond one heartbeat. Keep polling while Studio loads the model.
        if job.action=="place_import" then
            local session=studioId
            task.spawn(function()
                local success,result=pcall(execute,job)
                if active and generation==ticket and session==studioId then
                    pcall(request,"/result",{id=job.id,studioId=session,ok=success,result=success and result or nil,error=not success and tostring(result) or nil})
                end
            end)
            return
        end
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
                updateStatus(connectionHint(reason))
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
plugin.Unloading:Connect(disconnect)
if RunService:IsEdit() then connect() end
