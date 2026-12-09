local Recent = {}

local cookieName = "panopticon_hub_server_history"
local maxEntries = 48
local entries = {}
local byAddress = {}
local validAddress

local function safeText(value, limit)
    if type(value) == "string" and #value <= limit and value:find("%S") and not value:find("%c") then
        return value
    end
end

local function count(value)
    if type(value) == "number" and value >= 0 and value <= 65535 then return math.floor(value) end
end

local function update(row, info)
    local name = safeText(info.name, 512)
    local fields = {
        name = name ~= row.address and name or nil,
        map = safeText(info.map, 128),
        players = count(info.players or info.online),
        maxplayers = count(info.maxplayers or info.maxPlayers),
        project = (info.project == "panopticon" or info.project == "shinri") and info.project or nil,
        region = (info.region == "cis" or info.region == "global") and info.region or nil,
    }
    if type(info.password) == "boolean" then fields.password = info.password end
    local changed = false
    for key, value in pairs(fields) do
        if row[key] ~= value then
            row[key] = value
            changed = true
        end
    end
    return changed
end

local function save()
    cookie.Set(cookieName, util.TableToJSON(entries))
end

function Recent.Init(validate)
    validAddress = validate
    local stored = cookie.GetString(cookieName, "")
    local decoded = #stored <= 128 * 1024 and util.JSONToTable(stored)
    if type(decoded) ~= "table" then return end
    for _, info in ipairs(decoded) do
        if type(info) == "table" and validAddress(info.address) and not byAddress[info.address] then
            local stamp = tonumber(info.visited)
            if stamp and stamp > 0 and stamp < 253402300800 then
                local row = {address = info.address, visited = math.floor(stamp)}
                update(row, info)
                entries[#entries + 1] = row
                byAddress[row.address] = row
                if #entries >= maxEntries then break end
            end
        end
    end
end

function Recent.Record(info)
    local address = info.address
    if not validAddress(address) then return end
    local row = byAddress[address]
    if row then
        for index, value in ipairs(entries) do
            if value == row then table.remove(entries, index) break end
        end
    else
        row = {address = address}
        byAddress[address] = row
    end
    update(row, info)
    row.visited = os.time()
    table.insert(entries, 1, row)
    if #entries > maxEntries then
        byAddress[table.remove(entries).address] = nil
    end
    save()
end

function Recent.Update(info)
    local row = byAddress[info.address]
    if row and update(row, info) then save() end
end

function Recent.Scope(address)
    local row = byAddress[address] or {}
    return row.project, row.region
end

function Recent.Get(directory, callback, active)
    if #entries == 0 then callback({}, "empty") return end
    local pending = {}
    for _, row in ipairs(entries) do pending[#pending + 1] = row.address end
    directory.PingAddresses(pending, function(replies)
        if active and not active() then return end
        local online, changed = {}, false
        for _, info in ipairs(replies) do
            local row = byAddress[info.address]
            if row then
                online[info.address] = info
                changed = update(row, info) or changed
            end
        end
        if changed then save() end
        local result = {}
        for _, row in ipairs(entries) do
            local live = online[row.address]
            result[#result + 1] = {
                address = row.address, name = row.name or row.address, map = row.map,
                players = row.players, maxplayers = row.maxplayers, password = row.password,
                project = row.project or "panopticon", region = row.region, visited = row.visited,
                online = live ~= nil, connectable = live ~= nil, ping = live and live.ping,
            }
        end
        callback(result, "ready")
    end, active)
end

return Recent
