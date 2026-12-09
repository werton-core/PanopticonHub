local Directory = {}

Directory.Categories = {
    panopticon = {"lobby", "fast_game", "game", "recent", "favorite"},
    cis = {"lobby", "game", "story", "media", "other", "test", "recent", "favorite"},
    global = {"lobby", "game", "story", "media", "other", "test", "recent", "favorite"},
}

if not PanopticonNative then
    local ok, err = pcall(require, "panopticon_native")
    if not ok then print("[Panopticon Hub] Ошибка загрузки DLL: " .. tostring(err)) end
end
Directory.Native = PanopticonNative

local function pingAddresses(addresses, callback, active)
    if #addresses == 0 or not serverlist or not serverlist.PingServer then
        callback({}, "unavailable")
        return
    end

    local result, waiting, completed = {}, #addresses, false
    local function finish()
        if completed or (active and not active()) then return end
        completed = true
        local servers = {}
        for index = 1, #addresses do
            if result[index] then servers[#servers + 1] = result[index] end
        end
        callback(servers, #servers > 0 and "ready" or "unavailable")
    end

    local interval = 0.025
    timer.Simple(4 + (#addresses - 1) * interval, finish)
    for index, address in ipairs(addresses) do
        local function query()
            if completed or (active and not active()) then return end
            local received = false
            serverlist.PingServer(address, function(ping, name, _, map, players, maxplayers, _, password)
                if completed or received or (active and not active()) then return end
                received = true
                if type(ping) == "number" and ping >= 0 and type(name) == "string"
                    and #name <= 512 and name:find("%S") and not name:find("%c") then
                    result[index] = {address = address, name = name, map = map, players = players,
                        maxplayers = maxplayers, password = password, ping = ping}
                end
                waiting = waiting - 1
                if waiting == 0 then finish() end
            end)
        end
        if index == 1 then query() else timer.Simple((index - 1) * interval, query) end
    end
end

local snapshots = {}

local function fetchRegion(url, callback)
    if not http or not http.Fetch then callback() return end
    local snapshot = snapshots[url]
    if snapshot then
        if snapshot.listeners then
            snapshot.listeners[#snapshot.listeners + 1] = callback
            return
        elseif SysTime() - snapshot.fetchedAt < 12 then
            callback(snapshot.groups)
            return
        end
    end
    snapshot = {listeners = {callback}}
    snapshots[url] = snapshot
    local function finish(body)
        local listeners = snapshot.listeners
        if not listeners then return end
        local result = body and Directory.Native.DirectoryResponse(body)
        snapshot.groups = result and util.JSONToTable(result)
        snapshot.listeners, snapshot.fetchedAt = nil, SysTime()
        for _, notify in ipairs(listeners) do notify(snapshot.groups) end
    end
    timer.Simple(2.5, finish)
    http.Fetch(url, function(body, _, _, status)
        finish(status == 200 and body)
    end, function() finish() end, {Accept = "application/json"})
end

function Directory.FetchCatalog(plan, region, callback, active)
    if not plan.url then callback() return end
    fetchRegion(plan.url, function(groups)
        if active and not active() then return end
        if groups or not plan.fallbackUrl then callback(groups) return end
        fetchRegion(plan.fallbackUrl, function(mirror)
            if active and not active() then return end
            callback(mirror and mirror.shinri and mirror.shinri[region])
        end)
    end)
end

Directory.PingAddresses = pingAddresses

-- Имя задаёт runner Panopticon. Оно также отличает запуск матча во время обновления публичного списка.
local function isQuickGame(row)
    return row.name:sub(1, #"PT - Быстрая игра ") == "PT - Быстрая игра "
end

local function panopticonGames(plan, category, groups, callback, active)
    local quick = groups and groups.fast_game
    if quick and category == "fast_game" then
        callback(quick, #quick > 0 and "ready" or "empty")
        return
    end
    local excluded, pending = {}, {}
    for _, row in ipairs(quick or {}) do excluded[row.address] = true end
    for _, address in ipairs(plan.addresses) do
        if not excluded[address] then pending[#pending + 1] = address end
    end
    if #pending == 0 then callback({}, "empty") return end
    pingAddresses(pending, function(replies, status)
        local result = {}
        for _, row in ipairs(replies) do
            if isQuickGame(row) == (category == "fast_game") then result[#result + 1] = row end
        end
        callback(result, #result > 0 and "ready" or (quick or status == "ready") and "empty" or status)
    end, active)
end

function Directory.GetServers(project, region, category, callback, active)
    if project == "panopticon" and region == "global" then
        callback({}, "noGlobal")
        return
    end
    local encoded = Directory.Native and Directory.Native.DirectoryPlan(project, region, category)
    local plan = encoded and util.JSONToTable(encoded)
    if not plan then callback({}, "unavailable") return end
    local function resolve(groups)
        if active and not active() then return end
        if project == "panopticon" and (category == "game" or category == "fast_game") then
            panopticonGames(plan, category, groups, callback, active)
            return
        end
        local rows = groups and groups[category]
        if type(rows) == "table" then
            callback(rows, #rows > 0 and "ready" or "empty")
        else
            pingAddresses(plan.addresses, callback, active)
        end
    end
    Directory.FetchCatalog(plan, region, resolve, active)
end

return Directory
