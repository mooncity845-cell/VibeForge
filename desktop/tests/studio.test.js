import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { LuauState } from "luau-web";
import { compile } from "../src/versions.js";
import { geometryText, outputText } from "../src/review.js";

const read = (file) =>
  readFileSync(new URL("../studio/" + file, import.meta.url), "utf8");
const plugin = read("Sync.lua");
async function simulate(code) {
  const state = await LuauState.createAsync();
  try {
    await state.loadstring(code, "simulation", true)();
  } finally {
    state.destroy();
  }
}
test("Sync V2 logs respect levels, filtering, cursor, buffer and disconnect", () =>
  simulate(`
    local sink
    local game={PlaceId=123,GetService=function() return {MessageOut={Connect=function(_,cb)
      sink=cb
      return {Disconnect=function() sink=nil end}
    end}} end}
    local Enum={MessageType={MessageWarning=1,MessageError=2}}
    local studioId="session"
    ${plugin.slice(plugin.indexOf("local events,sequence"), plugin.indexOf("-- Session-local handles"))}
    captureOutput()
    sink("ignore",0)
    sink("welcome",1)
    local mark=output({mark=true})
    assert(mark.cursor==1 and #mark.entries==0)
    sink("TOKEN:private",2)
    sink("bad line 10",2)
    local result=output({after=mark.cursor})
    assert(result.count==2 and not result.entries[1].message:find("private"))
    assert(result.entries[2].level=="error" and result.entries[2].message=="bad line 10")
    for i=1,100 do sink("info",1) end
    assert(output({}).truncated and output({}).count==80)
    clearOutput()
    assert(sink==nil and output({}).cursor==0)
  `));

test("Oriented faces, seams, support, pair deduplication and anchoring", () =>
  simulate(`
    local m={}
    m.__index=m
    local function v(x,y,z) return setmetatable({X=x,Y=y,Z=z},m) end
    m.__unm=function(a)return v(-a.X,-a.Y,-a.Z)end
    m.__add=function(a,b)return v(a.X+b.X,a.Y+b.Y,a.Z+b.Z)end
    m.__sub=function(a,b)return a+-b end
    function m:Dot(b)return self.X*b.X+self.Y*b.Y+self.Z*b.Z end
    function m:Lerp(b,t)return v(self.X+(b.X-self.X)*t,self.Y+(b.Y-self.Y)*t,self.Z+(b.Z-self.Z)*t) end
    local Enum={PartType={Block=1},RaycastFilterType={Exclude=1}}
    local Vector3={new=v}
    local RaycastParams={new=function()return {}end}
    local OverlapParams=RaycastParams
    local function part(x,y,z,theta)
      local c,s=math.cos(theta or 0),math.sin(theta or 0)
      local pos=v(x,y,z)
      return {Name="p",Position=pos,Size=v(2,2,2),CanCollide=true,Anchored=true,Transparency=0,
        IsA=function()return true end,ClassName="Part",Shape=1,GetFullName=function()return "p"end,
        CFrame={RightVector=v(c,0,s),UpVector=v(0,1,0),LookVector=v(s,0,-c),
          PointToWorldSpace=function(_,q)return pos+q end}}
    end
    local a,b,c,d=part(0,1,0),part(0,1,0,0.5),part(5,3,0),part(8,1,0)
    c.Anchored=false
    local workspace={
      GetPartBoundsInBox=function(_,_,_,params) local p=params.FilterDescendantsInstances[1]
        return p==a and {b} or p==b and {a} or {} end,
      Raycast=function(_,from,dir,params)
        assert(dir.Y<0 and params.RespectCanCollide)
        if from.Y<0.1 then return {} end
      end
    }
    workspace.GetPartsInPart=function(_,p,params)return workspace:GetPartBoundsInBox(nil,nil,params)end
    ${plugin.slice(plugin.indexOf("local function axes"), plugin.indexOf("local events,sequence"))}
    assert(sameFace(a,b))
    assert(not sameFace(a,part(2,1,0)))
    assert(not sameFace(a,part(0,3,0)))
    assert(not sameFace(a,part(5,1,0)))
    local result=audit({GetDescendants=function()return {a,b,c,d}end})
    assert(result.checked==4 and result.unanchoredParts==1 and result.floatingCandidates==1)
    assert(result.collisionPairs==1 and result.zFightingCandidates==1)
  `));

test("Kit compiles and Studio never writes to the production store", async () => {
  for (const file of [
    "Interface.luau",
    "Visits.server.luau",
    "Welcome.client.luau",
  ])
    await compile(read("kit/" + file), file);
  await simulate(`
    local joined
    local player={UserId=1,SetAttribute=function(self,name,value) self[name]=value end}
    local services={Players={PlayerAdded={Connect=function(_,f) joined=f end},
      PlayerRemoving={Connect=function() end}, GetPlayers=function()return {}end},
      RunService={IsStudio=function()return true end},DataStoreService={GetDataStore=function()error("unexpected")end}}
    local game={GetService=function(_,k)return services[k]end}
    ${read("kit/Visits.server.luau")}
    joined(player)
    assert(player.VFVisits==1)
  `);
});
test("Reports handle empty Roblox tables and show candidate details", () => {
  assert.match(outputText({ entries: {} }), /Aucune/);
  assert.match(
    geometryText({
      checked: 1,
      issues: [{ path: "Door", kind: "floatingCandidates" }],
    }),
    /Sans appui détecté · Door/,
  );
});
test("Studio uses localhost for both the bridge and the profile handshake", () => {
  assert.ok(plugin.includes('"http://localhost:49174/"'));
  assert.ok(plugin.includes('"http://localhost:49173"'));
  assert.ok(!plugin.includes("http://127.0.0.1"));
  assert.ok(read("Sync.rbxmx").includes(plugin));
});

test("Automatic editing follows Edit mode, reconnects and respects pause", () =>
  simulate(`
    local active,allowWrites,studioId,generation=false,false,"",0
    local pinned={}
    local windowId="abcdef"
    local function resetContext() end
    local pending,logs,status
    local task={spawn=function(f)pending=coroutine.create(f)end,wait=coroutine.yield}
    local function step()
        local ok,delay=coroutine.resume(pending)
        assert(ok,tostring(delay))
        return delay
    end
    local function signal()
        return {Connect=function(self,f)self.callback=f end}
    end
    local connectButton={MouseButton1Click=signal()}
    local button,plugin={Click=signal()},{Unloading=signal()}
    local RunService={IsEdit=function()return true end}
    local game={Name="Map",PlaceId=777}
    local panel={}
    local editing=true
    RunService.IsEdit=function() return editing end
    local function updateStatus(text)status=text end
    local function captureOutput()logs=true end
    local function clearOutput()logs=false end
    local mode="offline"
    local calls={}
    local HttpService={
        GenerateGUID=function() return "abcdef" end,
        JSONEncode=function(_,x)return x end,JSONDecode=function(_,x)return x end,
        RequestAsync=function(_,opts)
            table.insert(calls,opts)
            if not opts.Url:match("^http://localhost:49173/") or mode=="private" then
                error("Request to private/reserved IP addresses is not allowed")
            end
            if mode=="offline" then error("ConnectFail") end
            if mode=="denied" then error("Permission denied") end
            if opts.Url:find("/ready") then
                return {Success=true,Body=mode=="wrong" and "no" or "__VF_PROBE_REPLY__"}
            end
            local r=if mode=="waiting" then {waiting=true,multiple=true} else {session=mode,liveSync="off",studioAll=mode=="full"}
            return {Success=true,Body={proof="__VF_SERVER__",result=r}}
        end,
    }
    ${plugin.slice(plugin.indexOf("-- One loop per edit window"))}
    assert(active and pending)
    for i=1,7 do assert(step()<=8) end
    assert(status:find("VF-LOCAL",1,true))
    mode="private"; step()
    assert(status:find("VF-IP",1,true) and not allowWrites and studioId=="")
    mode="wrong"
    step()
    assert(status:find("VF-APP",1,true))
    for _,v in calls do
        assert(v.Url:find("/ready") and v.Body=="{}" and v.Headers["X-VibeForge-Token"]=="__VF_PROBE__")
    end
    mode="waiting"; step()
    assert(not logs and studioId=="")
    mode="first";step()
    assert(studioId=="first" and logs and allowWrites and panel.liveSync=="off" and not panel.studioAll)
    assert(calls[#calls].Body.protocol==5 and calls[#calls].Body.writes==true)
    mode="full";step()
    assert(panel.studioAll and allowWrites)
    editing=false;step()
    assert(not allowWrites and not calls[#calls].Body.writes)
    editing=true
    mode="second";step()
    assert(studioId=="second" and allowWrites and not panel.studioAll)
    mode="offline";step()
    assert(not logs and not allowWrites and studioId=="")
    mode="new";step()
    assert(studioId=="new" and allowWrites)
    connectButton.MouseButton1Click.callback()
    assert(not active and not logs and calls[#calls].Url:find("/leave"))
    step()
    assert(coroutine.status(pending)=="dead")
    mode="denied"; connectButton.MouseButton1Click.callback();step()
    assert(active and not allowWrites and studioId=="" and status:find("VF-HTTP",1,true))
    mode="ok"; step()
    assert(active and studioId=="ok")
    plugin.Unloading.callback()
    assert(not active and not logs)
  `));

test("pinned targets keep their identities, gate edits and recheck the full batch", () =>
  simulate(`
    local Vector3={new=function(x,y,z) return {X=x,Y=y,Z=z,Magnitude=math.sqrt(x*x+y*y+z*z)} end}
    Vector3.zero=Vector3.new(0,0,0)
    local mt={__mul=function(a) return a end}
    local function frame(pos) return setmetatable({Position=pos,GetComponents=function() return 0 end},mt) end
    mt.__add=function(a,b) return frame(Vector3.new(a.Position.X+b.X,a.Position.Y+b.Y,a.Position.Z+b.Z)) end
    local CFrame={Angles=function() return {} end}
    local Color3={fromHex=function(s) return {ToHex=function() return s:sub(2) end} end}
    local game={PlaceId=202}
    local RunService={IsEdit=function() return true end}
    local HttpService={GenerateGUID=function() return "ticket" end}
    local workspace={}
    local function part(x)
        local pos=Vector3.new(x,1,1)
        return {Name="Door",ClassName="Part",Anchored=true,Material={Name="Metal"},Color=Color3.fromHex("#aaaaaa"),
            CFrame=frame(pos),Position=pos,Size=Vector3.new(1,2,3),Orientation=Vector3.zero,
            IsDescendantOf=function(_,w) return w==workspace end,IsA=function(_,k) return k=="Part" or k=="BasePart" end,
            GetFullName=function() return "Workspace.Door" end,GetConnectedParts=function() return {} end,
            GetChildren=function() return {} end}
    end
    local a,b,c=part(1),part(2),part(3)
    function workspace:GetChildren() return {a,b,c} end
    local studioId,pinned,focusVersion,allowWrites="session",{},0,false
    local items={a,b}
    local selection={Get=function() return items end}
    local click
    local panel={frame={MouseButton1Click={Connect=function() end}},pin={MouseButton1Click={Connect=function(_,f) click=f end}},activity=function() end,targets=function() end}
    ${plugin.slice(plugin.indexOf("local function vec("), plugin.indexOf("local function color("))}
    ${plugin.slice(plugin.indexOf("local function shortPath("), plugin.indexOf("local function audit("))}
    ${plugin.slice(plugin.indexOf("-- Session-local handles"), plugin.indexOf("local handlers={}"))}
    local found=search({name="dooR",class="BasePart",limit=2})
    assert(#found.items==2 and found.partial)
    click()
    items={c}
    local ctx=context()
    local x,y=ctx.selection[1].id,ctx.selection[2].id
    assert(ctx.pinned and x~=y and found.items[1].id==x and inspect({ids={y,x}}).items[1].position[1]==2)
    local request={session=ctx.session,focus=ctx.focus,changes={{id=x,offset={1,0,0}},{id=y,color="#bbbbbb"}}}
    assert(not pcall(prepare,request))
    allowWrites=true
    b.Locked=true
    assert(not pcall(prepare,request))
    b.Locked=false
    request.changes[2].id=ref(c)
    assert(not pcall(prepare,request))
    request.changes[2].id=y
    local preview=prepare(request)
    assert(preview.changes[1].position[2][1]==2 and a.CFrame.Position.X==1)
    b.Size=Vector3.new(4,4,4)
    assert(not pcall(applyPlan,preview) and a.CFrame.Position.X==1)
    local ok=prepare(request)
    assert(#applyPlan(ok).updated==2 and a.CFrame.Position.X==2 and b.Color:ToHex()=="bbbbbb")
    assert(not pcall(applyPlan,ok))
    local expired=prepare(request)
    click()
    assert(not pcall(applyPlan,expired) and not context().pinned)
    request.focus=context().focus
    request._direct=true
    assert(not pcall(prepare,request))
    panel.studioAll=true
    assert(#applyPlan(prepare(request)).updated==2)
    panel.studioAll=false
    request._direct=nil
    items={a,b}
    click()
    assert(not pcall(prepare,request))
    resetContext()
    assert(not pcall(resolve,x))
  `));

test("Imported source identities survive repeats and reject conflicting placement", () =>
  simulate(`
    ${plugin.slice(plugin.indexOf("local function numericId"), plugin.indexOf("handlers.place_import="))}
    assert(not pcall(numericId,"01abc"))
    local a={folder="Miami",sourceId="file",kind="model",assetId="42"}
    local info={VibeForgeImport="file",VFKind="model",VFAsset="42",VFPosition="point",VFScale=1}
    local obj={GetAttribute=function(_,k)return info[k] end,Parent={Name="Miami"},GetFullName=function()return "Workspace.VibeForge.Miami.Model" end}
    local root={GetDescendants=function()return {obj} end}
    assert(existingImport(root,a,"point",1).status=="existing")
    assert(not pcall(existingImport,root,a,"other",1))
    a.sourceId="second"
    assert(not existingImport(root,a,"point",1))
  `));
test("All fixed server scripts in the plugin compile", async () => {
  const snippets = [
    ...plugin.matchAll(/behavior\.Source=\[=\[([\s\S]*?)\]=\]/g),
  ];
  assert.ok(snippets.length >= 2);
  for (const [, source] of snippets)
    await compile(source, "VibeForge server binding");
});

test("Spatial survey returns measured surfaces, ray misses and bounded geometry", () =>
  simulate(`
  local Vector3={}
  local mt={__add=function(a,b) return Vector3.new(a.X+b.X,a.Y+b.Y,a.Z+b.Z) end}
  Vector3.new=function(x,y,z) return setmetatable({X=x,Y=y,Z=z},mt) end
  local RaycastParams,OverlapParams={new=function()return {}end},{new=function()return {}end}
  local CFrame={new=function(p)return p end}
  local function vec(t)return Vector3.new(t[1],t[2],t[3])end
  local function xyz(p)return {p.X,p.Y,p.Z} end
  local function context() return {session="s"} end
  local function allowed() return true end
  local function ref()return "s/1" end
  local function shortPath()return "Workspace.Baseplate" end
  local function describe()return {id="s/1"} end
  local calls=0
  local workspace={Raycast=function(_,at,delta,params)
      assert(at.Y==18 and delta.Y==-520 and params.RespectCanCollide)
      calls+=1
      if calls==1 then return nil end
      return {Position=Vector3.new(at.X,2,at.Z),Normal=Vector3.new(0,1,0),Material={Name="Rock"},Instance={}}
    end,GetPartBoundsInBox=function() return {{Orientation=Vector3.new(0,45,0),Locked=false}} end}
  ${plugin.slice(plugin.indexOf("local function survey(a)"), plugin.indexOf("local function inspect(a)"))}
  local report=survey({center={0,10,0},radius=10,grid=3})
  assert(#report.samples==9 and report.samples[1].miss)
  assert(report.samples[5].position[2]==2 and report.samples[5].material=="Rock")
  assert(report.nearby[1].rotation[2]==45 and report.session=="s")
  assert(not pcall(survey,{grid=100}))
`));
test("A repeated build key returns the existing model without a new instance", () =>
  simulate(`
  local handlers={}
  local function ref()return "s/9" end
  local previous={Name="Tower",IsA=function()return true end,GetAttribute=function()return "same" end,GetFullName=function()return "Workspace.Tower" end}
  local function getRoot()return {GetChildren=function()return {previous}end} end
  ${plugin.slice(plugin.indexOf("handlers.create_parts=function"), plugin.indexOf("handlers.create_animation=function"))}
  local r=handlers.create_parts({key="same",parts={{}}})
  assert(r.id=="s/9" and r.status=="existing" and r.created==false)
  assert(not pcall(handlers.create_parts,{key="bad key",parts={{}}}))
`));

test("VFX field installs only fixed client code and clamps custom particle budgets",()=>simulate(`
  local Enum={RunContext={Client="client"}}
  local behavior={values={}}
  function behavior:SetAttribute(key,v) self.values[key]=v end
  local Instance={new=function(k) assert(k=="Script") return behavior end}
  local vec,color=function(x)return x end,function(x)return x end
  ${plugin.slice(plugin.indexOf("local function field(p,f)"),plugin.indexOf("handlers.create_vfx="))}
  local anchor={}
  field(anchor,{count=500,bounce=2,radius=-1,pulse=9,color={1,0,0},velocity={1,2,3},Source="BAD_INPUT"})
  assert(behavior.Parent==anchor and behavior.RunContext=="client")
  assert(behavior.values.count==36 and behavior.values.bounce==0.95 and behavior.values.pulse==4)
  assert(string.find(behavior.Source,"workspace:Raycast") and not string.find(behavior.Source,"BAD_INPUT"))
`));

test("Heartbeat sample reports real intervals and releases its listener",()=>simulate(`
  local cb,clock,stopped=nil,0,false
  local os={clock=function()return clock end}
  local task={wait=function(dt)clock+=dt;cb(clock<0.24 and 0.016 or 0.042)end}
  local RunService={IsEdit=function()return true end,Heartbeat={Connect=function(_,fn)
    cb=fn
    return {Disconnect=function() stopped=true end}
  end}}
  ${plugin.slice(plugin.indexOf("local function frameStats("),plugin.indexOf("handlers.studio_quality="))}
  local t=frameStats(5)
  assert(stopped and not t.partial and t.samples==5 and t.mode=="edit")
  assert(t.over33ms==1 and t.p95Ms==42)
  task.wait=function(dt)clock+=dt end
  local missed=frameStats(10)
  assert(missed.partial and missed.samples==0 and missed.meanMs==nil)
`));
