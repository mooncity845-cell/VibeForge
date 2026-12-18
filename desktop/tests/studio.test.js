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
    ${plugin.slice(plugin.indexOf("local events,sequence"), plugin.indexOf("local handlers={}"))}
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
test("Auto-link waits for the app, retries safely, resets writes and respects pause", () =>
  simulate(`
    local active,allowWrites,studioId,generation=false,false,"",0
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
    local connectButton,writeButton={MouseButton1Click=signal()},{MouseButton1Click=signal()}
    local button,plugin={Click=signal()},{Unloading=signal()}
    local RunService={IsEdit=function()return true end}
    local game={Name="Map",PlaceId=777}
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
            if mode=="offline" then error("ConnectFail") end
            if mode=="denied" then error("Permission denied") end
            if opts.Url:find("/ready") then
                return {Success=true,Body=mode=="wrong" and "no" or "__VF_PROBE_REPLY__"}
            end
            local r=if mode=="waiting" then {waiting=true,multiple=true} else {session=mode}
            return {Success=true,Body={proof="__VF_SERVER__",result=r}}
        end,
    }
    ${plugin.slice(plugin.indexOf("-- One loop per edit window"))}
    assert(active and pending)
    for i=1,7 do assert(step()<=8) end
    mode="wrong"
    step()
    for _,v in calls do
        assert(v.Url:find("/ready") and v.Body=="{}" and v.Headers["X-VibeForge-Token"]=="__VF_PROBE__")
    end
    mode="waiting"; step()
    assert(not logs and studioId=="")
    mode="first";step()
    assert(studioId=="first" and logs and not allowWrites)
    writeButton.MouseButton1Click.callback()
    assert(allowWrites)
    mode="second";step()
    assert(studioId=="second" and not allowWrites)
    mode="offline";step()
    assert(not logs and not allowWrites and studioId=="")
    mode="new";step()
    assert(studioId=="new" and not allowWrites)
    connectButton.MouseButton1Click.callback()
    assert(not active and not logs and calls[#calls].Url:find("/leave"))
    step()
    assert(coroutine.status(pending)=="dead")
    mode="denied"; connectButton.MouseButton1Click.callback();step()
    assert(not active and status:find("127.0.0.1"))
    mode="ok"; connectButton.MouseButton1Click.callback();step()
    assert(active and studioId=="ok")
    plugin.Unloading.callback()
    assert(not active and not logs)
  `));
