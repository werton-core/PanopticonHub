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
    local lastHTML, lastStatus
    local escapeDown = input.IsKeyDown(KEY_ESCAPE)
    local hideIndicator = false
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
                self.OldStatus, self.JavascriptRun = nil, nil
                escapeDown = input.IsKeyDown(KEY_ESCAPE)
                activate(self)
                local html = self.HTML
                if not IsValid(html) then return end
                if self.LoadedURL == defaultLoadingPage then
                    -- Ранний вызов RunJavascript мог попасть ещё в пустой документ.
                    local ready = html.OnDocumentReady
                    function html:OnDocumentReady(url)
                        if ready then ready(self, url) end
                        if self == panel.HTML then lastHTML, lastStatus = nil, nil end
                    end
                end
                publishLoading(true)
            end

            function panel:OnDeactivate()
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

                -- Сравниваем только в рамках текущего документа, в том числе при повторном входе.
                local status = GetLoadStatus()
                if not status or status == "" then return end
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
        local loading = IsInLoading()
        local native = PanopticonNative
        if loading ~= wasLoading then
            wasLoading = loading
            if not bridgeInstalled then publishLoading(loading) end
            if not loading and hideIndicator and native and native.HideLoadingDialog then
                native.HideLoadingDialog()
            end
            hideIndicator = loading and native and native.HideLoadingDialog and native.GetLoadingIndicator
                and native.GetLoadingIndicator() == false
        end
        if not loading or not hideIndicator or not native then return end
        local pressed = input.IsKeyDown(KEY_ESCAPE)
        local cancel = pressed and not escapeDown
        escapeDown = pressed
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
