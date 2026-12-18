--!strict
local player = game:GetService("Players").LocalPlayer
local gui = player:WaitForChild("PlayerGui", 10)
local shared = game:GetService("ReplicatedStorage"):WaitForChild("VibeForge", 10)
local folder = shared and shared:WaitForChild("ForgeKit", 10)
local asset = folder and folder:WaitForChild("Interface", 10)
if not (asset and asset:IsA("ModuleScript") and gui and gui:IsA("PlayerGui")) then
    warn("ForgeKit • synchronise aussi le module Interface")
    return
end
local UI = require(asset)
local function greet()
    local count = player:GetAttribute("VFVisits")
    if typeof(count) == "number" then
        UI.notify(gui, "Bienvenue, " .. player.DisplayName .. "  •  Visite n° " .. tostring(count))
    end
end
player:GetAttributeChangedSignal("VFVisits"):Connect(greet)
greet()
