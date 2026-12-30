-- What a script finds when it begins. Run once, with the host's own functions, before anything of the scenario's.
-- `W` holds the way to the world: the host puts new functions there for each call and takes them away after it.
local W, host = ...

local type, select, error, rawget = type, select, error, rawget
local pack, unpack = table.pack, table.unpack
local rawtostring = tostring

-- Caught errors do not catch the end of a script's allowance.
local rawpcall, rawxpcall, rawresume = pcall, xpcall, coroutine.resume
local function passed(ok, ...)
  -- To clear up after an error can take a thousand times what an instruction does.
  if not ok then host.charge(200000) end
  host.check()
  return ok, ...
end
-- It is asked before as well: a function that is its own handler would else unwind without end.
pcall = function(f, ...)
  host.check()
  return passed(rawpcall(f, ...))
end
xpcall = function(f, handler, ...)
  host.check()
  return passed(rawxpcall(f, handler, ...))
end
coroutine.resume = function(co, ...)
  host.check()
  return passed(rawresume(co, ...))
end

-- Tables and functions are named by a number of their own and not by their address.
local names, named = setmetatable({}, {__mode = "k"}), 0
local function name_of(v)
  if not names[v] then
    named = named + 1
    names[v] = named
  end
  return names[v]
end

-- The same order each time: Lua's own hangs on addresses and on the hour. Keys that are tables, functions or threads have no
-- order of their own. They go by the number they have already, else by what they and their values hold; if two still
-- cannot be told apart, no order would be the same in the next run, and the script hears so.
local hostkeys, where, charge_for = host.keys, host.where, host.charge
local rawsort, concat, rawformat = table.sort, table.concat, string.format
local DEEP = 4
local function told(v, deep)
  local kind = type(v)
  if kind == "string" then return rawformat("%d:%s", #v, v) end
  if kind == "userdata" then return "object " .. rawtostring(v) end
  if kind ~= "table" and kind ~= "function" and kind ~= "thread" then return kind .. " " .. rawtostring(v) end
  if names[v] then return rawformat("known %012d", names[v]) end
  if kind == "function" then return "function " .. where(v) end
  if kind == "thread" then return "thread" end
  if deep == 0 then return "table ..." end
  local order, plain = hostkeys(v)
  local parts = {}
  for i = 1, #order do
    local part = told(order[i], deep - 1) .. "=" .. told(rawget(v, order[i]), deep - 1)
    parts[i] = part
    charge_for(1 + #part // 8)
  end
  if plain < #order then
    local rest = {unpack(parts, plain + 1)}
    rawsort(rest)
    for i = 1, #rest do parts[plain + i] = rest[i] end
  end
  return "table {" .. concat(parts, ",") .. "}"
end
-- Whatever order Lua has them in, the same number of steps is taken: they count against the script's allowance.
local function keys(t)
  local order, plain = hostkeys(t)
  if #order - plain < 2 then return order end
  local alike = {}
  for i = plain + 1, #order do
    local text = told(order[i], DEEP)
    local group = alike[text] or {}
    alike[text] = group
    group[#group + 1] = order[i]
  end
  local texts, key_of = {}, {}
  for i = plain + 1, #order do
    local text = told(order[i], DEEP)
    if #alike[text] > 1 then text = text .. "=" .. told(rawget(t, order[i]), DEEP) end
    if key_of[text] ~= nil then
      error("two tables or functions that are keys of one table cannot be told apart, so they have no order", 3)
    end
    key_of[text] = order[i]
    texts[#texts + 1] = text
  end
  charge_for(8 * #texts)
  rawsort(texts)
  for i = 1, #texts do order[plain + i] = key_of[texts[i]] end
  for i = plain + 1, #order do name_of(order[i]) end
  return order
end
pairs = function(t)
  local meta = getmetatable(t)
  local own = type(meta) == "table" and rawget(meta, "__pairs")
  if own then
    local f, s, i = own(t)
    return f, s, i
  end
  if type(t) ~= "table" then
    error("bad argument #1 to 'pairs' (table expected, got " .. type(t) .. ")", 2)
  end
  local order, i = keys(t), 0
  return function()
    while true do
      i = i + 1
      local key = order[i]
      if key == nil then return nil end
      local value = rawget(t, key)
      if value ~= nil then return key, value end
    end
  end, t, nil
end
next = function(t, key)
  if type(t) ~= "table" then
    error("bad argument #1 to 'next' (table expected, got " .. type(t) .. ")", 2)
  end
  local order = keys(t)
  local at = key == nil and 1
  for i = 1, at and 0 or #order do
    if order[i] == key then
      at = i + 1
      break
    end
  end
  if not at then error("invalid key to 'next'", 2) end
  local found = order[at]
  if found == nil then return nil end
  return found, rawget(t, found)
end

tostring = function(...)
  if select("#", ...) == 0 then
    error("bad argument #1 to 'tostring' (value expected)", 2)
  end
  local v = ...
  local kind = type(v)
  if kind == "table" or kind == "function" or kind == "thread" then
    local meta = getmetatable(v)
    if not (type(meta) == "table" and meta.__tostring) then
      return string.format("%s: %08x", kind, name_of(v))
    end
  end
  return rawtostring(v)
end
-- What goes over a long text in one instruction is counted by its length. Short ones are not worth the asking.
local function long(size)
  if size >= 1024 then host.charge(size // 4) end
end
string.format = function(form, ...)
  local all = pack(...)
  for i = 1, all.n do
    local kind = type(all[i])
    if kind == "table" or kind == "function" or kind == "thread" or kind == "userdata" then
      all[i] = tostring(all[i])
    end
  end
  local size = 0
  for i = 1, all.n do
    if type(all[i]) == "string" then size = size + #all[i] end
  end
  long(size + (type(form) == "string" and #form or 0))
  local text = rawformat(form, unpack(all, 1, all.n))
  long(#text)
  return text
end
print = function(...)
  local all = pack(...)
  for i = 1, all.n do all[i] = tostring(all[i]) end
  host.print(table.concat(all, "\t"))
end

-- What goes over many places in one instruction is counted.
local charge = host.charge
local rawinsert, rawremove, rawconcat, rawmove = table.insert, table.remove, table.concat, table.move
local function far(from, to)
  if math.type(from) == "integer" and math.type(to) == "integer" and to > from then charge(to - from) end
end
table.insert = function(t, ...)
  if select("#", ...) == 2 then far((...), #t) end
  return rawinsert(t, ...)
end
table.remove = function(t, ...)
  if select("#", ...) > 0 then far((...), #t) end
  return rawremove(t, ...)
end
table.concat = function(t, ...)
  if type(t) == "table" then far(0, #t) end
  local text = rawconcat(t, ...)
  charge(#text // 16)
  return text
end
table.move = function(t, from, to, ...)
  far(from, to)
  return rawmove(t, from, to, ...)
end
table.unpack = function(t, i, j)
  if j then far(i or 1, j) end
  return unpack(t, i or 1, j or #t)
end
local rawrep = string.rep
string.rep = function(s, n, sep)
  if math.type(n) == "integer" and n > 0 then
    charge((#s + (sep and #sep or 0) + 1) * n // 16)
  end
  return rawrep(s, n, sep)
end
string.dump = nil
-- By what they read ...
for _, name in ipairs {"upper", "lower", "reverse"} do
  local raw = string[name]
  string[name] = function(s, ...)
    if type(s) == "string" then long(#s) end
    return raw(s, ...)
  end
end
-- ... or by what they give, for a script may take a long text apart one letter after the other.
local function given(...)
  local size = select("#", ...)
  if size == 1 then
    local only = ...
    if type(only) == "string" then size = #only end
  end
  long(size)
  return ...
end
for _, name in ipairs {"byte", "char", "sub"} do
  local raw = string[name]
  string[name] = function(...) return given(raw(...)) end
end
local rawpack, rawunpack = string.pack, string.unpack
string.pack = function(...) return given(rawpack(...)) end
string.unpack = function(form, ...)
  local all = pack(rawunpack(form, ...))
  local size = type(form) == "string" and #form or 0
  for i = 1, all.n do
    if type(all[i]) == "string" then size = size + #all[i] end
  end
  long(size)
  return unpack(all, 1, all.n)
end

-- Of a text in UTF-8, the way from one place to another. Places below 0 count from the end.
local function way(s, from, to)
  if type(s) ~= "string" then return end
  from, to = tonumber(from), tonumber(to)
  if not from or not to then return end
  if from < 0 then from = #s + from + 1 end
  if to < 0 then to = #s + to + 1 end
  long(math.floor(math.max(0, math.min(to, #s) - math.max(from, 1) + 1)))
end
local rawlen, rawcodepoint, rawoffset, rawcodes, rawchar =
  utf8.len, utf8.codepoint, utf8.offset, utf8.codes, utf8.char
utf8.char = function(...) return given(rawchar(...)) end
utf8.len = function(s, from, to, ...)
  way(s, from or 1, to or -1)
  return rawlen(s, from, to, ...)
end
utf8.codepoint = function(s, from, to, ...)
  way(s, from or 1, to or from or 1)
  return rawcodepoint(s, from, to, ...)
end
utf8.offset = function(s, n, from, ...)
  local found = rawoffset(s, n, from, ...)
  -- Without a third number it begins at the first letter, or behind the last.
  local at = tonumber(from) or tonumber(n) > 0 and 1 or #s + 1
  if at < 0 then at = #s + at + 1 end
  long(math.floor(found and math.abs(found - at) or #s))
  return found
end
utf8.codes = function(...)
  local step, s, first = rawcodes(...)
  return function(s, at)
    local next, code = step(s, at)
    long(type(s) == "string" and (next or #s) - at or 0)
    return next, code
  end, s, first
end

-- Lua's sort picks its middle by the clock in large tables; this one is a merge, always the same.
table.sort = function(t, before)
  before = before or function(a, b) return a < b end
  local n = #t
  local from, to = t, {}
  local size = 1
  while size < n do
    for low = 1, n, 2 * size do
      local a, middle, last = low, low + size, low + 2 * size - 1
      if last > n then last = n end
      local b = middle
      for i = low, last do
        if a < middle and a <= last and (b > last or not before(from[b], from[a])) then
          to[i] = from[a]
          a = a + 1
        else
          to[i] = from[b]
          b = b + 1
        end
      end
    end
    from, to = to, from == t and {} or from
    size = 2 * size
  end
  if from ~= t then
    for i = 1, n do t[i] = from[i] end
  end
end

local rawsetmeta = setmetatable
setmetatable = function(t, meta)
  if type(meta) == "table" and (rawget(meta, "__gc") or rawget(meta, "__mode")) then
    error("a scenario's script cannot use __gc or __mode", 2)
  end
  return rawsetmeta(t, meta)
end
collectgarbage = function() return 0 end

-- Nothing of the machine: no files, no programs, no other libraries.
dofile, loadfile = nil, nil
load = host.load
package = {path = host.path, loaded = {}, config = "\\\n;\n?\n!\n-\n"}
require = function(name)
  local loaded = package.loaded
  if loaded[name] ~= nil then return loaded[name] end
  local chunk = host.find(name, package.path)
  local value = chunk(name)
  if value ~= nil then
    loaded[name] = value
  elseif loaded[name] == nil then
    loaded[name] = true
  end
  return loaded[name]
end
for _, name in ipairs {"coroutine", "math", "string", "table", "utf8"} do
  package.loaded[name] = _G[name]
end

-- The texts of the scenario's own folder can be read, and nothing can be written.
local function opened(path)
  local text = type(path) == "string" and host.text(path)
  if not text then return nil, tostring(path) .. ": there is no such file in the scenario's folder", 2 end
  -- As a file opened for text reads on Windows.
  text = text:gsub("\r\n", "\n")
  local at = 1
  local file = {}
  local function one(how)
    how = type(how) == "string" and how:gsub("^%*", ""):sub(1, 1) or how
    if math.type(how) == "integer" then
      if at > #text then return how == 0 and "" or nil end
      at = at + how
      return text:sub(at - how, at - 1)
    elseif how == "a" then
      local rest = text:sub(at)
      at = #text + 1
      return rest
    elseif how == "n" then
      local from, to = text:find("^%s*[+-]?[%w.]+", at)
      if not from then return nil end
      at = to + 1
      return tonumber(text:sub(from, to))
    elseif how ~= "l" and how ~= "L" then
      error("bad argument to 'read' (invalid format)", 3)
    elseif at > #text then
      return nil
    end
    local stop = text:find("\n", at, true) or #text + 1
    local line = text:sub(at, how == "L" and stop or stop - 1)
    at = stop + 1
    return line
  end
  function file:read(...)
    if select("#", ...) == 0 then return one "l" end
    local all = pack(...)
    for i = 1, all.n do all[i] = one(all[i]) end
    return unpack(all, 1, all.n)
  end
  function file:lines(how) return function() return one(how or "l") end end
  function file:close() return true end
  function file:write() error("a scenario's script cannot write files", 2) end
  return file
end
io = {
  open = function(path, mode)
    if mode and not mode:find "^r[bt]?$" then return nil, path .. ": a scenario's script cannot write files", 13 end
    return opened(path)
  end,
  lines = function(path, how)
    local file, why = opened(path)
    if not file then error(why, 2) end
    return file:lines(how)
  end,
}
for _, name in ipairs {"close", "input", "output", "popen", "read", "tmpfile", "write"} do
  io[name] = function() error("io." .. name .. ": a scenario's script cannot use files", 2) end
end

-- The objects: what a name of theirs means is the host's to say.
-- A script asks for the same things many times over: Warring States for the place and the owner of each unit, millions of
-- times a turn. What the host has said is kept until the world can have changed: `W.stale` is set where a call into the
-- script ends, and before each thing it sets or does.
local methods, said, none = {}, {}, {}
-- Settings that move nobody and give nothing to anyone, and what they leave as it is, of whatever object it is asked.
local small = {
  terrain = true, money = true, researchProgress = true, food = true, shields = true, trade = true,
  irrigateBonus = true, mineBonus = true,
}
local unmoved = {
  owner = true, type = true, id = true, x = true, y = true, z = true, location = true, homeCity = true,
  nextUnit = true, nextCity = true, ["civ.getUnit"] = true, ["civ.getCity"] = true,
}
-- The other names in `said`.
local moved = {}
local function kept(about)
  if W.stale then
    W.stale = nil
    said, moved = {}, {}
  end
  local here = said[about]
  if not here then
    here = {}
    said[about] = here
    if not unmoved[about] then moved[#moved + 1] = about end
  end
  return here
end
local meta = {
  -- This runs more often than all else together, so what is known is found without another call.
  __index = function(object, name)
    if not W.stale then
      local here = said[name]
      if here then
        local value = here[object]
        if value ~= nil then
          if value == none then return nil end
          return value
        end
      end
    end
    if type(name) ~= "string" then return W.get(object, name) end
    local here = kept(name)
    local value = here[object]
    if value == nil then
      if methods[name] and W.can(object, name) then
        value = methods[name]
      else
        value = W.get(object, name)
      end
      if value == nil then value = none end
      here[object] = value
    end
    if value == none then return nil end
    return value
  end,
  __newindex = function(object, name, value)
    if small[name] and not W.stale then
      -- Warring States paints tens of thousands of squares a turn.
      for i = 1, #moved do said[moved[i]] = nil end
      moved = {}
    else
      W.stale = true
    end
    W.set(object, name, value)
  end,
  __tostring = function(object) return W.name(object) end,
  __len = function(object) return W.get(object, "#") end,
}

-- What only looks leaves the world as it is.
local looks = {canBuild = true, canEnter = true, chooseDefender = true}
local function act(name)
  if name:find "^get" or name:find "^is" or name:find "^has" or looks[name] then
    return function(...) return W.act(name, ...) end
  end
  return function(...)
    W.stale = true
    return W.act(name, ...)
  end
end
-- One that gives the same for the same whole number, or for the same object, until something changes.
local function kept_act(name)
  local about = "civ." .. name
  return function(...)
    local which = ...
    if not W.stale then
      local here = said[about]
      local value = here and which ~= nil and here[which]
      if value and select("#", ...) == 1 then
        if value == none then return nil end
        return value
      end
    end
    if select("#", ...) ~= 1 or math.type(which) ~= "integer" and type(which) ~= "userdata" then
      return W.act(name, ...)
    end
    local here = kept(about)
    local value = here[which]
    if value == nil then
      value = W.act(name, which)
      if value == nil then value = none end
      here[which] = value
    end
    if value == none then return nil end
    return value
  end
end

local hooks = {}
local function hook(name)
  return function(f)
    if type(f) ~= "function" then
      error("civ.scen." .. name .. " expects a function", 2)
    end
    hooks[name] = f
  end
end

-- A list of values that are looked up and set by name in the host.
local function shelf(which, more)
  return rawsetmeta(more or {}, {
    __index = function(_, name) return W.get(which, name) end,
    __newindex = function(_, name, value)
      W.stale = true
      W.set(which, name, value)
    end,
  })
end

-- Goes through the cities or units. A walk that nothing disturbs leaves a list for the next ones; one in which a script
-- changes something asks for each from there on, for the list may no longer hold.
local function each(step)
  return function()
    local list, i, at = nil, 0, -1
    return function()
      if list then
        if W.stale or list ~= said[step] then
          at = list.at[i] or at
          list = nil
        end
      elseif i == 0 then
        list = kept(step)
        if not list.at then list.at = {} end
      end
      if not list then
        local found
        at, found = W.act(step, at)
        i = 1
        return found
      end
      i = i + 1
      local found = list[i]
      if found == nil then
        if list.done then return nil end
        list.at[i], found = W.act(step, list.at[i - 1] or -1)
        if found == nil then list.done = true end
        list[i] = found
      end
      return found
    end
  end
end

civ = {scen = {}, ui = {}}
for name in host.words "acts" do civ[name] = act(name) end
for name in host.words "ui" do civ.ui[name] = act("ui." .. name) end
for name in host.words "hooks" do civ.scen[name] = hook(name) end
for name in host.words "methods" do methods[name] = act(name) end
for _, name in ipairs {"getCity", "getUnit"} do civ[name] = kept_act(name) end
-- What a thing is, and the things of which there are as many from beginning to end.
for _, name in ipairs {
  "getImprovement", "getMap", "getTech", "getTribe", "getUnitType", "getWonder",
  "isCity", "isImprovement", "isTile", "isTribe", "isUnit", "isUnitType", "isWonder",
} do
  local ask, always = act(name), {}
  civ[name] = function(...)
    local which = ...
    local value = which ~= nil and always[which]
    if value and select("#", ...) == 1 then
      if value == none then return false end
      return value
    end
    value = ask(...)
    if select("#", ...) == 1 and value ~= nil and (math.type(which) == "integer" or type(which) == "userdata") then
      always[which] = value or none
    end
    return value
  end
end
-- Whether there is such a tile never changes.
local tiles, far_tile = {}, civ.getTile
civ.getTile = function(...)
  local x, y, z = ...
  local known = tiles[z]
  known = known and known[y]
  known = known and known[x]
  if known ~= nil and select("#", ...) == 3 then return known or nil end
  if select("#", ...) ~= 3 or math.type(x) ~= "integer" or math.type(y) ~= "integer" or math.type(z) ~= "integer"
    or x < 0 or y < 0 or z < 0 or x > 1023 or y > 1023 or z > 3
  then
    return far_tile(...)
  end
  local tile = far_tile(x, y, z)
  local map = tiles[z] or {}
  tiles[z] = map
  local row = map[y] or {}
  map[y] = row
  row[x] = tile or false
  return tile
end
civ.iterateCities, civ.iterateUnits = each "nextCity", each "nextUnit"
civ.getMapDimensions = civ.getAtlasDimensions
methods.getTerrain = act "terrainOf"
civ.cosmic = shelf "cosmic"
civ.game = shelf("game", {rules = shelf "gameRules"})
civ.scen.params = shelf "params"
civ.scen.compatibility = shelf "compatibility"
totpp = {
  version = {major = 0, minor = 18, patch = 4},
  patches = shelf "patches",
  movementMultipliers = shelf "multipliers",
  roadTrade = shelf "roadTrade",
  mod = shelf "mod",
}

-- A box with something to answer stops the hook where it stands, if the person is there and the hook can stop: the host
-- runs it in `W.thread`. What is asked from within another coroutine or a function of the libraries gets the first answer.
local waits, asks, show = {}, act "asks", act "show"
local running, stoppable, stop = coroutine.running, coroutine.isyieldable, coroutine.yield
methods.show = function(dialog, ...)
  local own = W.thread
  if own and running() == own and stoppable() and asks(dialog) then stop(waits, dialog) end
  return show(dialog, ...)
end

host.words = nil
return meta, hooks, {
  resolveCombat = act "resolveCombat",
  canBuild = act "canBuild",
  chooseDefender = act "chooseDefender",
}, waits
