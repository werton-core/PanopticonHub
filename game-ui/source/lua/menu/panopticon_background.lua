include("menu/panopticon_loading_policy.lua")

do
    local drawBackground = DrawBackground

    -- В сеансе Hub фон главного меню рисует HTML; движок рисует только паузу поверх игры.
    function ClearBackgroundImages() end
    function AddBackgroundImage() end
    function ChangeBackground() end

    function DrawBackground()
        if IsInGame() and not IsInLoading() then
            drawBackground()
            return
        end

        surface.SetDrawColor(0, 0, 0, 255)
        surface.DrawRect(0, 0, ScrW(), ScrH())
    end
end

do
    local bridgeInstalled, bridgedPanel
    local defaultLoadingPage = "asset://garrysmod/html/loading.html"
    local lastHTML, lastStatus, previousStatus
    local escapeDown = input.IsKeyDown(KEY_ESCAPE)
    local hideIndicator, nextIndicatorCheck = false, 0
    local wasLoading = false

    local function publishLoading(loading)
        if not IsValid(pnlMainMenu) then return end
        pnlMainMenu:Call("if (window.SetInGame) window.SetInGame(" .. tostring(IsInGame()) ..
            "); if (window.SetLoading) window.SetLoading(" .. tostring(loading) .. ")")
    end

    local function installLoadingBridge()
        if bridgeInstalled or type(GetLoadPanel) ~= "function" then return end
        local getLoadPanel = GetLoadPanel
        bridgeInstalled = true
        function GetLoadPanel()
            local panel = getLoadPanel()
            if not IsValid(panel) or panel == bridgedPanel then return panel end
            local checkStatus = panel.CheckForStatusChanges
            if type(checkStatus) ~= "function" then return panel end
            bridgedPanel = panel

            local activate, deactivate = panel.OnActivate, panel.OnDeactivate
            function panel:OnActivate()
                lastHTML, lastStatus = nil, nil
                escapeDown = input.IsKeyDown(KEY_ESCAPE)
                nextIndicatorCheck = 0
                activate(self)
                if IsValid(self.HTML) then publishLoading(true) end
            end

            function panel:OnDeactivate()
                previousStatus = lastStatus
                deactivate(self)
                self.OldStatus = nil
                self.JavascriptRun = nil
                lastHTML, lastStatus = nil, nil
                publishLoading(false)
            end

            function panel:CheckForStatusChanges()
                local html = self.HTML
                if self.LoadedURL ~= defaultLoadingPage or not IsValid(html) then
                    lastHTML, lastStatus = nil, nil
                    return checkStatus(self)
                end
                if html:IsLoading() then return end

                -- После отмены движок может на короткое время вернуть текст прежней загрузки.
                local status = GetLoadStatus() or ""
                if previousStatus then
                    if status == previousStatus then return end
                    previousStatus = nil
                end
                if html == lastHTML and status == lastStatus then return end
                lastHTML, lastStatus = html, status
                self:RunJavascript("if (window.STLoadingStatus) window.STLoadingStatus('" .. status:JavascriptSafe() .. "')")
            end

            return panel
        end
    end
    installLoadingBridge()

    -- Штатное окно может появиться заново после отмены или повторного входа.
    hook.Add("Think", "PanopticonHub.LoadingIndicator", function()
        installLoadingBridge()
        local pressed = input.IsKeyDown(KEY_ESCAPE)
        local cancel = pressed and not escapeDown
        escapeDown = pressed
        local loading = IsInLoading()
        if loading ~= wasLoading then
            wasLoading = loading
            nextIndicatorCheck = 0
            if not bridgeInstalled then publishLoading(loading) end
        end
        if not loading then return end
        local native = PanopticonNative
        if not native or not native.GetLoadingIndicator or not native.HideLoadingDialog then return end
        local now = SysTime()
        if now >= nextIndicatorCheck then
            hideIndicator = native.GetLoadingIndicator() == false
            nextIndicatorCheck = now + 0.25
        end
        if not hideIndicator then return end
        native.HideLoadingDialog()
        if cancel then
            if type(CancelLoading) == "function" then
                CancelLoading()
            else
                RunConsoleCommand("disconnect")
            end
        end
    end)
end
