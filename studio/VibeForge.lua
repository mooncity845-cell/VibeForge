-- VibeForge local Studio bridge. Install as a local plugin, not as game Script.
local HttpService = game:GetService("HttpService")
local ChangeHistoryService = game:GetService("ChangeHistoryService")
local RunService = game:GetService("RunService")
local toolbar = plugin:CreateToolbar("VibeForge")
local button = toolbar:CreateButton("VibeForge", "Connecter VibeForge", "")
local widgetInfo = DockWidgetPluginGuiInfo.new(Enum.InitialDockState.Right, false, false, 320, 340, 250, 300)
local widget = plugin:CreateDockWidgetPluginGui("VibeForgeBridgeV1", widgetInfo)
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
local function input(ph,order)
    return create("TextBox",{PlaceholderText=ph,Text="",TextColor3=theme.text,PlaceholderColor3=Color3.fromRGB(145,151,161),BackgroundColor3=theme.input,BorderSizePixel=0,ClearTextOnFocus=false,Font=Enum.Font.Code,TextSize=13,Size=UDim2.new(1,0,0,35),LayoutOrder=order},frame)
end
local function action(txt,order)
    return create("TextButton",{Text=txt,TextColor3=theme.text,BackgroundColor3=theme.input,BorderSizePixel=0,Font=Enum.Font.GothamMedium,TextSize=13,Size=UDim2.new(1,0,0,36),LayoutOrder=order},frame)
end
label("Connexion locale sécurisée",27,1)
label("Premier jumelage : copie le port et le code. Ensuite, connexion automatique. Autorise HTTP si demandé.",58,2)
local portInput = input("Port, ex. 51234",3)
local tokenInput = input("Code de jumelage",4)
local connectButton = action("Connecter",5)
local writeButton = action("Modifications : désactivées",6)
local statusLabel = label("Hors ligne",65,7)
local active = false
local connected = false
local savedPort = plugin:GetSetting("VibeForgePort")
local savedToken = plugin:GetSetting("VibeForgeToken")
portInput.Text = type(savedPort)=="string" and savedPort or ""
tokenInput.Text = type(savedToken)=="string" and savedToken or ""
local allowWrites = false
local studioId = HttpService:GenerateGUID(false)
local generation = 0
local function updateStatus(text)
    statusLabel.Text = text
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
local function audit()
    local counts, unanchored, total={},0,0
    local root=workspace:FindFirstChild("VibeForge")
    if root then
        for _,obj in ipairs(root:GetDescendants()) do
            total+=1
            counts[obj.ClassName]=(counts[obj.ClassName] or 0)+1
            if obj:IsA("BasePart") and not obj.Anchored then unanchored+=1 end
        end
    end
    return {generatedDescendants=total,classes=counts,unanchoredParts=unanchored}
end
local handlers={}
handlers.inspect_scene=scene
handlers.audit_scene=audit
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
    return {model=model.Name,parts=#a.parts,path=model:GetFullName()}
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
handlers.create_vfx=function(a)
    local p=anchor(a)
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
    emitter.Parent=p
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
local function execute(job)
    local handler=handlers[job.action]
    if not handler then error("Action inconnue") end
    if job.action=="inspect_scene" or job.action=="audit_scene" then return handler(job.args) end
    if not allowWrites then error("Modifications désactivées") end
    if RunService:IsRunning() then error("Arrête le test Play avant toute modification") end
    local recording=ChangeHistoryService:TryBeginRecording("VibeForge_"..job.id,"VibeForge : "..job.action)
    if not recording then error("Studio est occupé; impossible d’ouvrir un historique") end
    local ok,result=pcall(handler,job.args)
    ChangeHistoryService:FinishRecording(recording,ok and Enum.FinishRecordingOperation.Commit or Enum.FinishRecordingOperation.Cancel)
    if not ok then error(result) end
    return result
end
local function disconnect()
    active=false
    connected=false
    generation+=1
    allowWrites=false
    connectButton.Text="Connecter"
    writeButton.Text="Modifications : désactivées"
    updateStatus("Hors ligne")
end
local function connect()
    if active then disconnect() return end
    local port=tonumber(portInput.Text)
    local token=tokenInput.Text
    if not port or port%1~=0 or port<1024 or port>65535 or #token~=48 or not token:match("^[%da-f]+$") then
        updateStatus("Adresse ou code invalide") return
    end
    local base="http://127.0.0.1:"..port
    local function request(route,data)
        local res=HttpService:RequestAsync({Url=base..route,Method="POST",Headers={["Content-Type"]="application/json",["X-VibeForge-Token"]=token},Body=HttpService:JSONEncode(data)})
        if not res.Success then error("HTTP "..res.StatusCode.." : "..res.Body:sub(1,150)) end
        return HttpService:JSONDecode(res.Body)
    end
    active=true
    generation+=1
    local thisGeneration=generation
    connectButton.Text="Déconnecter"
    updateStatus("Connexion…")
    task.spawn(function()
        local failures=0
        while active and generation==thisGeneration do
            local ok,reply=pcall(request,"/poll",{id=studioId,studio=game.Name,writes=allowWrites})
            if not active or generation~=thisGeneration then break end
            if ok then
                failures=0
                connected=true
                connectButton.Text="Déconnecter"
                if plugin:GetSetting("VibeForgePort")~=tostring(port) then plugin:SetSetting("VibeForgePort",tostring(port)) end
                if plugin:GetSetting("VibeForgeToken")~=token then plugin:SetSetting("VibeForgeToken",token) end
                updateStatus(allowWrites and "Connecté • modifications autorisées" or "Connecté • lecture seule")
                local job=reply.job
                if job and job.id then
                    local success,result=pcall(execute,job)
                    local delivered=pcall(request,"/result",{id=job.id,studioId=studioId,ok=success,result=success and result or nil,error=not success and tostring(result) or nil})
                    if not delivered then updateStatus("Résultat non transmis; vérifie la scène.") end
                end
            else
                failures+=1
                connected=false
                allowWrites=false
                writeButton.Text="Modifications : désactivées"
                local message=tostring(reply)
                if message:find("HTTP 403",1,true) then
                    disconnect()
                    connectButton.Text="Reprendre"
                    updateStatus("Code refusé. Copie le nouveau code de VibeForge.")
                    break
                end
                updateStatus("Reconnexion automatique. Autorise HTTP si Studio le demande. "..message:sub(1,100))
                task.wait(math.min(2^math.min(failures,5),30))
            end
            task.wait(0.6)
        end
    end)
end
button.Click:Connect(function() widget.Enabled=not widget.Enabled end)
connectButton.MouseButton1Click:Connect(connect)
writeButton.MouseButton1Click:Connect(function()
    if not connected then updateStatus("Connecte d’abord VibeForge") return end
    allowWrites=not allowWrites
    writeButton.Text=allowWrites and "Modifications : autorisées" or "Modifications : désactivées"
end)
plugin.Unloading:Connect(disconnect)
if portInput.Text~="" and tokenInput.Text~="" then task.defer(connect) end
