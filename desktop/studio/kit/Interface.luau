--!strict
local TweenService = game:GetService("TweenService")
local UI = {}

function UI.round(target: GuiObject, radius: number)
    local corner = Instance.new("UICorner")
    corner.CornerRadius = UDim.new(0, math.clamp(radius, 0, 40))
    corner.Parent = target
end

function UI.notify(parent: PlayerGui, text: string, duration: number?)
    local old = parent:FindFirstChild("VFNotification")
    if old and old:GetAttribute("ForgeKit") == true then old:Destroy() end
    local gui = Instance.new("ScreenGui")
    gui.Name = "VFNotification"
    gui:SetAttribute("ForgeKit", true)
    gui.ResetOnSpawn = false
    gui.DisplayOrder = 20
    local label = Instance.new("TextLabel")
    label.AnchorPoint = Vector2.new(0.5, 0)
    label.Size = UDim2.new(0.88, 0, 0, 52)
    label.Position = UDim2.new(0.5, 0, 0, -60)
    label.Text = text
    label.TextWrapped = true
    label.Font = Enum.Font.GothamMedium
    label.TextSize = 16
    label.BackgroundColor3 = Color3.fromRGB(28, 29, 38)
    label.TextColor3 = Color3.fromRGB(238, 235, 255)
    local size = Instance.new("UISizeConstraint")
    size.MaxSize = Vector2.new(380, 52)
    size.Parent = label
    UI.round(label, 12)
    label.Parent = gui
    gui.Parent = parent
    TweenService:Create(label, TweenInfo.new(0.25), {Position = UDim2.new(0.5, 0, 0, 16)}):Play()
    task.delay(math.clamp(duration or 4, 1, 15), function()
        if gui.Parent then gui:Destroy() end
    end)
end
return UI
