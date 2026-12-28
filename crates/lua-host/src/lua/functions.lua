-- The module "functions" that ToTPP brings, written anew from what scenarios ask of it.
local functions = {}

-- The parts of `text` between the characters of `marks`, as so many values; empty parts are left out.
function functions.split(text, marks)
  local parts = {}
  for part in text:gmatch("[^" .. marks .. "]+") do parts[#parts + 1] = part end
  return table.unpack(parts)
end

function functions.splitlines(text) return functions.split(text, "\r\n") end

function functions.swap(list, a, b) list[a], list[b] = list[b], list[a] end

-- Puts the list into a random order, in its own place.
function functions.shuffle(list)
  for last = #list, 2, -1 do functions.swap(list, math.random(last), last) end
  return list
end

-- ToTPP's module leaves these two in the open as well.
swap, shuffle = functions.swap, functions.shuffle
return functions
