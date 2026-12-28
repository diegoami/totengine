-- The module "civlua" that ToTPP brings, written anew from its description and what scenarios ask of it.
local functions = require "functions"
local civlua = {
  domain = {ground = 0, air = 1, sea = 2},
  terrain = {desert = 0, plains = 1, grassland = 2, forest = 3, hills = 4, mountains = 5, tundra = 6, glacier = 7,
             swamp = 8, jungle = 9, ocean = 10},
}

-- A place in a table that can be read and set later.
function civlua.property(holder, key)
  return {get = function() return holder[key] end, set = function(value) holder[key] = value end}
end

-- `action` happens once: `done` remembers it.
function civlua.justOnce(done, action)
  if done.get() then return end
  action()
  done.set(true)
end

function civlua.iterateTiles()
  local width, height, maps = civ.getAtlasDimensions()
  local x, y, z = -2, 0, 0
  return function()
    x = x + 2
    if x >= width then
      y = y + 1
      if y >= height then y, z = 0, z + 1 end
      if z >= maps then return nil end
      x = y % 2
    end
    return civ.getTile(x, y, z)
  end
end

function civlua.iterateTribes()
  local id = -1
  return function()
    id = id + 1
    if id < 8 then return civ.getTribe(id) end
  end
end

local function named(name, iterator)
  for object in iterator do
    if object.name == name then return object end
  end
end

function civlua.findCity(name) return named(name, civ.iterateCities()) end
function civlua.findTribe(name) return named(name, civlua.iterateTribes()) end
function civlua.findUnitType(name)
  local id = -1
  return named(name, function()
    id = id + 1
    if id < civ.cosmic.numberOfUnitTypes then return civ.getUnitType(id) end
  end)
end

function civlua.findCapital(tribe)
  for city in civ.iterateCities() do
    if city.owner == tribe and city:hasImprovement(civ.getImprovement(1)) then return city end
  end
end

-- May a unit of this type and owner stand there?
function civlua.isValidUnitLocation(kind, tribe, tile)
  if not tile or not kind:canEnter(tile) then return false end
  if tile.defender and tile.defender ~= tribe then return false end
  local city, water = tile.city, tile.terrainType % 16 == civlua.terrain.ocean
  local own = city ~= nil and city.owner == tribe
  if kind.domain == civlua.domain.sea then return water or own and city.coastal end
  if water and kind.domain ~= civlua.domain.air then return false end
  return city == nil or own
end

-- The action CreateUnit: up to `count` units, each on the first of the places that will do.
function civlua.createUnit(kind, tribe, places, options)
  options = options or {}
  local made = {}
  for _ = 1, options.count or 1 do
    local tile
    if options.inCapital then
      local capital = civlua.findCapital(tribe)
      if capital and civlua.isValidUnitLocation(kind, tribe, capital.location) then tile = capital.location end
    else
      if options.randomize then functions.shuffle(places) end
      for _, place in ipairs(places) do
        local there = civ.getTile(table.unpack(place))
        if civlua.isValidUnitLocation(kind, tribe, there) then
          tile = there
          break
        end
      end
    end
    if tile then
      local unit = civ.createUnit(kind, tribe, tile)
      -- The game has no room for more units.
      if not unit then break end
      unit.veteran = options.veteran
      unit.homeCity = options.homeCity
      made[#made + 1] = unit
    end
  end
  return made
end

-- How each object is found again. The order matters nowhere: an object is of one kind.
local found = {
  {civ.isTile, "civ.getTile(%d, %d, %d)", "x", "y", "z"},
  {civ.isTerrain, "civ.getTerrain(%d, %d, %d)", "map", "type", "resource"},
  {civ.isBaseTerrain, "civ.getBaseTerrain(%d, %d)", "map", "type"},
  {civ.isUnit, "civ.getUnit(%d)", "id"},
  {civ.isCity, "civ.getCity(%d)", "id"},
  {civ.isTribe, "civ.getTribe(%d)", "id"},
  {civ.isUnitType, "civ.getUnitType(%d)", "id"},
  {civ.isImprovement, "civ.getImprovement(%d)", "id"},
  {civ.isTech, "civ.getTech(%d)", "id"},
  {civ.isWonder, "civ.getWonder(%d)", "id"},
}

local function write(value, out)
  local kind = type(value)
  if kind == "number" or kind == "boolean" then
    out[#out + 1] = tostring(value)
  elseif kind == "string" then
    out[#out + 1] = string.format("%q", value)
  elseif kind == "table" then
    out[#out + 1] = "{\n"
    for key, held in pairs(value) do
      out[#out + 1] = "["
      write(key, out)
      out[#out + 1] = "] = "
      write(held, out)
      out[#out + 1] = ",\n"
    end
    out[#out + 1] = "}"
  else
    for _, way in ipairs(found) do
      if way[1](value) then
        local parts = {}
        for i = 3, #way do parts[#parts + 1] = value[way[i]] end
        out[#out + 1] = string.format(way[2], table.unpack(parts))
        return
      end
    end
    error("cannot serialize a " .. kind)
  end
end

-- `value` as a text that gives it back.
function civlua.serialize(value)
  local out = {"return "}
  write(value, out)
  return table.concat(out)
end

function civlua.unserialize(text) return load(text)() end

return civlua
