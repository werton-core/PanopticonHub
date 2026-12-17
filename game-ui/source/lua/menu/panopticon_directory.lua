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

local function serverText(value, limit)
    if type(value) == "string" and #value <= limit and value:find("%S") and not value:find("%c") then
        return value
    end
end

local function playerCount(value)
    if type(value) == "number" and value >= 0 and value <= 65535 and value % 1 == 0 then return value end
end

local function pingAddresses(addresses, callback, active, retryMissing, preview)
    if #addresses == 0 or not serverlist or not serverlist.PingServer then
        callback({}, "unavailable")
        return
    end

    local result, waiting, completed = {}, #addresses, false
    local function snapshot()
        local servers = {}
        for index = 1, #addresses do
            if result[index] then servers[#servers + 1] = result[index] end
        end
        return servers
    end
    local function finish()
        if completed or (active and not active()) then return end
        completed = true
        local servers = snapshot()
        callback(servers, #servers > 0 and "ready" or "unavailable")
    end

    local interval = 0.025
    timer.Simple(4 + (#addresses - 1) * interval, finish)
    if preview then
        -- Один пакет вместо перерисовки на каждый ответ. Не ждём таймаута
        -- недоступного хоста, чтобы показать остальные в порядке каталога.
        timer.Simple(0.35 + math.min(0.8, (#addresses - 1) * interval), function()
            if completed or (active and not active()) then return end
            local rows = snapshot()
            if #rows > 0 then preview(rows) end
        end)
    end
    for index, address in ipairs(addresses) do
        local received = false
        local function query()
            if completed or received or (active and not active()) then return end
            serverlist.PingServer(address, function(ping, name, _, map, players, maxplayers, _, password)
                if completed or received or (active and not active()) then return end
                if type(ping) == "number" and ping >= 0 and ping < math.huge and serverText(name, 512) then
                    result[index] = {address = address, name = name, map = serverText(map, 128),
                        players = playerCount(players), maxplayers = playerCount(maxplayers),
                        password = password == true, ping = ping}
                elseif retryMissing then
                    return
                end
                received = true
                waiting = waiting - 1
                if waiting == 0 then finish() end
            end)
        end
        if index == 1 then query() else timer.Simple((index - 1) * interval, query) end
        -- Один повтор в пределах общего таймаута, только для объявленных
        -- и не ответивших адресов. Поздний ответ не дублирует строку.
        if retryMissing then timer.Simple(1.6 + (index - 1) * interval, query) end
    end
end

local snapshots = {}
local regionalCatalogs = {}
local catalogLifetime = 10 * 60 * 1000

local function parseCatalog(body, source)
    local result = body and Directory.Native.DirectoryResponse(body, source)
    return result and util.JSONToTable(result)
end

local function latestCatalog(region, candidate)
    local cacheKey = "panopticon_hub_shinri_catalog_" .. region
    local current = regionalCatalogs[region]
    if current == nil then
        local stored = cookie.GetString(cacheKey, "")
        current = (#stored > 0 and parseCatalog(stored, "cache")) or false
        regionalCatalogs[region] = current
    end
    if candidate and (not current or candidate.catalogUpdatedAt > current.catalogUpdatedAt) then
        current = candidate
        regionalCatalogs[region] = current
        local encoded = util.TableToJSON(current)
        if encoded then cookie.Set(cacheKey, encoded) end
    end
    if not current then return nil, false, false end
    local age = os.time() * 1000 - current.catalogUpdatedAt
    return current.groups, age <= catalogLifetime, age <= 60 * 60 * 1000
end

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
        snapshot.groups = parseCatalog(body, url)
        snapshot.listeners, snapshot.fetchedAt = nil, SysTime()
        for _, notify in ipairs(listeners) do notify(snapshot.groups) end
    end
    timer.Simple(2.5, finish)
    http.Fetch(url, function(body, _, _, status)
        finish(status == 200 and body)
    end, function() finish() end, {Accept = "application/json"})
end

-- В отдельных сетях официальный API отдаёт игровому HTTP-клиенту HTML.
-- Только если зеркало тоже устарело, запрашиваем тот же JSON через Hub.
-- Ожидание не блокирует игровой поток, при уходе с вкладки опрос прекращается.
local function browserCatalog(region, callback, active)
    if not Directory.Native.DirectoryWeb then callback() return end
    local deadline = SysTime() + 13
    local function poll(first)
        if active and not active() then return end
        local encoded = Directory.Native.DirectoryWeb(region, first)
        local parsed = encoded and util.JSONToTable(encoded)
        if parsed and parsed.pending and SysTime() < deadline then
            timer.Simple(0.3, poll)
            return
        end
        callback(parsed and parsed.groups and parsed or nil)
    end
    poll(true)
end

function Directory.FetchCatalog(plan, region, callback, active)
    if not plan.url then callback() return end
    -- Если официальный API медлит, не складываем два сетевых таймаута.
    -- fetchRegion объединит запрос с подписчиком ниже. Быстрый ответ API
    -- не вызывает обращений к зеркалу, в том числе для пустого списка.
    local pending = true
    if plan.fallbackUrl then
        timer.Simple(0.4, function()
            if pending and (not active or active()) then
                fetchRegion(plan.fallbackUrl, function() end)
            end
        end)
    end
    fetchRegion(plan.url, function(result)
        pending = false
        if active and not active() then return end
        if not plan.fallbackUrl then callback(result) return end
        if result then callback(latestCatalog(region, result)) return end
        fetchRegion(plan.fallbackUrl, function(mirror)
            if active and not active() then return end
            local fallback = mirror and mirror.shinri and mirror.shinri[region]
            if fallback and os.time() * 1000 - fallback.catalogUpdatedAt <= catalogLifetime then
                callback(latestCatalog(region, fallback))
                return
            end
            if fallback then latestCatalog(region, fallback) end
            browserCatalog(region, function(web)
                callback(latestCatalog(region, web))
            end, active)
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

local function shinriServers(rows, fresh, callback, active, preview)
    if not rows or #rows == 0 then
        callback({}, fresh and "empty" or "unavailable")
        return
    end
    local addresses = {}
    for index, row in ipairs(rows) do addresses[index] = row.address end
    pingAddresses(addresses, function(replies, status)
        if not fresh then callback(replies, status) return end
        local byAddress, result = {}, {}
        for _, row in ipairs(replies) do byAddress[row.address] = row end
        for index, address in ipairs(addresses) do
            result[index] = byAddress[address] or {address = address, name = address, online = false, connectable = false}
        end
        callback(result, "ready")
    end, active, fresh, preview)
end

local function sameGroup(a, b)
    if not a or not b or #a ~= #b then return false end
    for index, row in ipairs(a) do
        if b[index].address ~= row.address then return false end
    end
    return true
end

local function scanShinri(plan, region, category, callback, active, preview)
    -- Проверяем адреса из недавнего каталога параллельно с обновлением.
    -- При смене состава прекращаем старый опрос, включая отложенные повторы.
    -- В течение часа после успешного запроса можно сразу показать живые
    -- ответы. Для устаревшего списка молчащие адреса в меню не выводим.
    local cached, fresh, recent = latestCatalog(region)
    local rows = recent and cached[category]
    local probing = preview and rows and #rows > 0
    local confirmed, ready, state
    if probing then
        shinriServers(rows, fresh, function(servers, status)
            if confirmed then callback(servers, status) return end
            ready, state = servers, status
            if #servers > 0 then preview(servers) end
        end, function() return probing and (not active or active()) end, preview)
    end
    Directory.FetchCatalog(plan, region, function(groups, current)
        if active and not active() then return end
        local updated = groups and groups[category]
        if probing and current == fresh and sameGroup(rows, updated) then
            confirmed = true
            if ready then callback(ready, state) end
            return
        end
        probing = false
        shinriServers(updated, current, callback, active, preview)
    end, active)
end

function Directory.GetServers(project, region, category, callback, active, preview)
    if project == "panopticon" and region == "global" then
        callback({}, "noGlobal")
        return
    end
    local encoded = Directory.Native and Directory.Native.DirectoryPlan(project, region, category)
    local plan = encoded and util.JSONToTable(encoded)
    if not plan then callback({}, "unavailable") return end
    if project == "shinri" then
        scanShinri(plan, region, category, callback, active, preview)
        return
    end
    local function resolve(groups, fresh)
        if active and not active() then return end
        if project == "panopticon" and (category == "game" or category == "fast_game") then
            panopticonGames(plan, category, groups, callback, active)
            return
        end
        pingAddresses(plan.addresses, callback, active)
    end
    Directory.FetchCatalog(plan, region, resolve, active)
end

return Directory
