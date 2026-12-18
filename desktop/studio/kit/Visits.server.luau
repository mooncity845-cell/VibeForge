--!strict
-- Une visite par arrivée. En Studio, aucune écriture dans le jeu publié.
local Players = game:GetService("Players")
local RunService = game:GetService("RunService")
local DataStoreService = game:GetService("DataStoreService")
local seen: {[Player]: boolean} = {}

local function joined(player: Player)
    if seen[player] then return end
    seen[player] = true
    if RunService:IsStudio() then
        player:SetAttribute("VFVisits", 1)
        return
    end
    local ok, visits = pcall(function()
        local store = DataStoreService:GetDataStore("VibeForgeVisits_v1")
        return store:UpdateAsync("user_" .. tostring(player.UserId), function(old)
            if old == nil then return 1 end
            if type(old) ~= "number" or old < 0 or old % 1 ~= 0 then return nil end
            return old + 1
        end)
    end)
    if not ok or type(visits) ~= "number" then
        warn("ForgeKit • compteur de visites indisponible")
        return
    end
    if player.Parent == Players then player:SetAttribute("VFVisits", visits) end
end

Players.PlayerRemoving:Connect(function(player) seen[player] = nil end)
Players.PlayerAdded:Connect(joined)
for _, player in Players:GetPlayers() do task.spawn(joined, player) end
