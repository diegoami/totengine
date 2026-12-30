//! Small scripts of our own, one for each thing the interface's description says. The world is the engine's little test
//! save: a map of 8 by 4, a unit of civ 1 at (3, 4)... and so on, with rules of a few lines.

use super::*;
use engine::WorldState;

const RULES: &str = "@COSMIC
3 ; Road movement multiplier
2 ; 1 in x chance Trireme lost
2 ; Food eaten
10 ; Food box
10 ; Shield box
@UNITS
Settlers,nil,0,1.,0,0a,1d,2h,1f,4,0,5,nil,000000000000000
Phalanx,Bro,0,1.,0,1a,2d,1h,1f,2,0,1,Bro,000000000000011
Trireme,nil,2,3.,0,1a,1d,1h,1f,4,2,4,nil,000000000100000
@TERRAIN
Desert,1,2,0,1,0,yes,1,5,5,yes,1,5,3,Pln,no,; Drt
Plains,1,2,1,1,0,yes,1,5,1,For,0,15,0,Grs,no,; Pln
Grassland,1,2,2,1,0,yes,1,5,2,For,0,10,0,Hil,no,; Grs
Forest,2,3,1,2,0,Pln,0,5,0,no,0,0,0,Grs,yes,; For
@IMPROVE
Nothing,1,0,nil
Palace,10,0,Mas
Barracks,4,1,nil
";

fn rules() -> Rules {
    rules_of(RULES)
}

fn rules_of(text: &str) -> Rules {
    let mut text = format!("{text}@CIVILIZE\n");
    for id in tot_kit::ADVANCE_IDS {
        text += &format!("The {id},4,1,nil,nil,0,3 ; {id}\n");
    }
    tot_kit::parse_rules(&text)
}

/// 16 by 16, all plains.
fn world() -> WorldState {
    let mut w = engine::boot(&engine::tests_support::synthetic_save(), 1);
    (w.map.stored_w, w.map.stored_h) = (8, 16);
    let n = 128;
    w.map.terrain = vec![1; n];
    for flags in [
        &mut w.map.river,
        &mut w.map.special,
        &mut w.map.road,
        &mut w.map.rail,
    ] {
        *flags = vec![false; n];
    }
    for bytes in [
        &mut w.map.improvements,
        &mut w.map.visible,
        &mut w.map.fertility,
        &mut w.map.site_bits,
        &mut w.map.landmass,
    ] {
        *bytes = vec![0; n];
    }
    w.map.owner = vec![0xf; n];
    w.map.known_improvements = std::array::from_fn(|_| vec![0; n]);
    w.cities.truncate(1);
    let c = &mut w.cities[0];
    (c.x, c.y, c.owner, c.city_id, c.name) = (8, 8, 1, 1, "Roma".into());
    w.ai_state.alive_mask = 0b111;
    w.ai_state.leader_ids = [0, 0, 1, 2, 3, 4, 5, 6];
    w.human_mask = 2;
    w
}

struct Stage {
    host: LuaHost,
    world: WorldState,
}

impl Stage {
    fn with(files: &[(&str, &str)], seed: u64) -> Self {
        let mut all = ScriptFiles::default();
        for (name, text) in files {
            all.insert(name, machine::bytes_of(text));
        }
        let host = LuaHost::new(Arc::new(all), seed);
        host.set_rules(&rules());
        let world = world();
        Self { host, world }
    }

    fn new(script: &str) -> Self {
        let mut stage = Self::with(&[("events.lua", script)], 1);
        stage.tell(Hook::Start);
        stage
    }

    fn tell(&mut self, hook: Hook<'_>) -> Answer {
        self.host.call(Board::Play(&mut self.world), hook)
    }

    fn told(&self) -> Vec<String> {
        let news = self.host.news().into_iter();
        news.map(|n| match n {
            ScriptNews::Text(t) => t,
            ScriptNews::Pictured(t, pictures) => {
                let all = pictures.iter().map(|p| match p.part {
                    Some(part) => format!("{} {part:?}", p.file),
                    None => p.file.clone(),
                });
                format!("{t} <{}>", all.collect::<Vec<_>>().join(", "))
            }
            ScriptNews::Trouble(t) => format!("! {t}"),
            ScriptNews::Sound(name) => format!("sound {name}"),
            ScriptNews::Music(music) => format!("{music:?}"),
        })
        .collect()
    }
}

/// Runs the lines on the little world; every one of them has to hold.
fn holds(script: &str) -> Stage {
    let stage = Stage::new(script);
    assert_eq!(
        stage.told(),
        Vec::<String>::new(),
        "printed: {:?}",
        stage.host.printed()
    );
    stage
}

#[test]
fn it_is_lua_5_3() {
    holds("assert(_VERSION == 'Lua 5.3' and 7 // 2 == 3 and 3 | 4 == 7 and math.type(3.0) == 'float')");
}

#[test]
fn nothing_of_the_machine_can_be_reached() {
    holds(
        "assert(dofile == nil and loadfile == nil and string.dump == nil and collectgarbage('count') == 0)
        for _, name in ipairs {'execute', 'remove', 'rename', 'getenv', 'exit', 'tmpname'} do assert(os[name] == nil, name) end
        for name in pairs(debug) do assert(name == 'getinfo' or name == 'traceback', name) end
        assert(package.loadlib == nil and package.searchers == nil and package.cpath == nil)
        for _, name in ipairs {'io', 'os', 'ffi', '..\\\\secret', 'C:\\\\Windows\\\\x'} do assert(not pcall(require, name), name) end
        assert(getmetatable(civ.getTribe(1)) == false)
        assert(not pcall(setmetatable, {}, {__gc = print}) and not pcall(setmetatable, {}, {__mode = 'k'}))
        assert(select(2, load('return +')):find('unexpected symbol', 1, true))",
    );
}

/// A script reads the texts of its own folder, and by no path anything else, though it is there.
#[test]
fn only_the_scenarios_own_texts_can_be_read() {
    let secret = std::env::current_exe().unwrap();
    let script = r"
        local folder = string.gsub(debug.getinfo(1).source, '@(.*)events.lua', '%1')
        local lines = {}
        for line in io.lines(folder .. '\\Old\\Events.TXT') do lines[#lines + 1] = line end
        assert(#lines == 3 and lines[1] == '@IF' and lines[2] == '' and lines[3] == 'caf\xe9' and #lines[3] == 4)
        local f = io.open('old/events.txt', 'rb')
        assert(f:read() == '@IF' and f:read 'L' == '\n' and f:read(2) == 'ca' and f:read '*a' == 'f\xe9\n')
        assert(f:read 'l' == nil and f:close() and not pcall(f.write, f, 'x'))
        assert(select(2, io.open 'numbers.txt':read('n', 'n')) == -3.5)
        for _, path in ipairs {[[SECRET]], '/etc/passwd', '..\\Rules.txt', 'old/../../x.txt', 'old/../old/events.txt',
            'C:\\Windows\\win.ini', 'C:', '\\\\server\\x', 'file:///etc/passwd', '', '.', 'old', 'missing.txt',
            folder .. '..\\x.txt', 'old/events.txt\0'} do
          assert(io.open(path) == nil and not pcall(io.lines, path), path)
        end
        assert(io.open(nil) == nil)
        for _, mode in ipairs {'w', 'a', 'r+', 'w+', 'wb', 'a+'} do assert(io.open('old/events.txt', mode) == nil, mode) end
        for _, name in ipairs {'close', 'input', 'output', 'popen', 'read', 'tmpfile', 'write'} do
          local ok, why = pcall(io[name], 'x')
          assert(not ok and why:find('cannot use files', 1, true), name)
        end"
        .replace("SECRET", &secret.display().to_string());
    let files = [
        ("events.lua", script.as_str()),
        ("Old/Events.txt", "@IF\r\n\r\ncaf\u{e9}\r\n"),
        ("numbers.txt", " 12 -3.5"),
    ];
    let mut stage = Stage::with(&files, 1);
    stage.tell(Hook::Start);
    assert_eq!(stage.told(), Vec::<String>::new());
}

/// A compiled function can hold anything, so none is taken, though Lua itself would.
#[test]
fn compiled_code_is_refused() {
    let compiled = mlua::Lua::new()
        .load("return 7")
        .into_function()
        .unwrap()
        .dump(true);
    let mut files = ScriptFiles::default();
    files.insert(
        "events.lua",
        b"assert(load(io.open('code.txt'):read 'a') == nil) assert(not pcall(require, 'code'))"
            .to_vec(),
    );
    files.insert("code.txt", compiled.clone());
    files.insert("code.lua", compiled);
    let mut stage = Stage::with(&[], 1);
    stage.host = LuaHost::new(Arc::new(files), 1);
    stage.tell(Hook::Start);
    assert_eq!(stage.told(), Vec::<String>::new());
}

#[test]
fn an_endless_script_ends() {
    for script in [
        "while true do end",
        "while true do pcall(function() while true do end end) end",
        "local function f() xpcall(f, f) f() end f()",
        "coroutine.wrap(function() while true do end end)()",
        "while true do coroutine.resume(coroutine.create(function() while true do end end)) end",
        "string.rep('a', 60000):find('.-.-.-.-.-b')",
        "for i = 1, 1e9 do local s = string.rep('x', 1000000) end",
        "local t = {} for i = 1, 1e9 do table.insert(t, 1, i) end",
        "table.move({}, 1, 1 << 40, 2)",
        "local t = {} for i = 1, 1e6 do t[i] = i end while true do next(t) end",
        "repeat until os.time() < 0",
    ] {
        let stage = Stage::with(&[("events.lua", script)], 1);
        stage.host.shared.allow(20_000_000);
        let Stage { host, mut world } = stage;
        host.call(Board::Play(&mut world), Hook::Start);
        let news = host.news();
        let [ScriptNews::Trouble(text)] = &news[..] else {
            panic!("{script}: {news:?}");
        };
        assert!(
            text.contains("too long")
                || text.contains("not enough memory")
                || text.contains("stack overflow"),
            "{script}: {text}"
        );
    }
}

/// Work that few instructions do on a long text is counted by its length, by whatever name it is called.
#[test]
fn work_on_long_texts_is_counted() {
    let long = "local s = string.rep('a', 1 << 20)";
    for line in [
        "utf8.len(s)",
        "utf8.codepoint(s, 1, 1 << 17)",
        "utf8.offset(s, 1 << 20)",
        "utf8.offset(s, -(1 << 20))",
        "for _ in utf8.codes(s) do end",
        "utf8.codes(s)(string.rep('\\x80', 1 << 20), 0)",
        "utf8.char(table.unpack(codes))",
        "s:upper()",
        "s:lower()",
        "string.reverse(s)",
        "s:byte(1, 1 << 17)",
        "s:sub(2)",
        "string.char(table.unpack(codes))",
        "string.format('%q', s)",
        "string.format('%.1s', s)",
        "string.format(s)",
        "string.pack('z', s)",
        "string.unpack('z', s .. '\\0')",
        "tostring(s):upper()",
    ] {
        let script = format!(
            "{long} local codes = {{}} for i = 1, 1 << 17 do codes[i] = 65 end
             civ.scen.onTurn(function() while true do pcall(function() {line} end) end end)"
        );
        let mut stage = Stage::new(&script);
        assert_eq!(stage.told(), Vec::<String>::new());
        // So few instructions alone would take some thousand rounds, and each round a millisecond.
        stage.host.shared.allow(20_000_000);
        let start = std::time::Instant::now();
        stage.tell(Hook::Turn(1));
        let told = stage.told();
        assert!(told[0].contains("too long"), "{line}: {told:?}");
        // Uncounted it takes many minutes, counted a few seconds, and more on a machine with other work.
        assert!(start.elapsed().as_secs() < 120, "{line}");
    }
    // Nothing is made of an honest script that goes through a long text letter by letter.
    let mut stage = Stage::new(&format!(
        "{long} civ.scen.onTurn(function()
          local n = 0
          for i = 1, 100000 do n = n + s:byte(i) + #s:sub(i, i) + utf8.codepoint(s, i) + utf8.offset(s, 1, i) end
          civ.ui.text(n)
        end)"
    ));
    stage.host.shared.allow(20_000_000);
    stage.tell(Hook::Turn(1));
    let sum: u64 = (1..=100_000).map(|i| 97 + 1 + 97 + i).sum();
    assert_eq!(stage.told(), [sum.to_string()]);
}

/// The functions that count give what Lua's own give, and refuse what they refuse.
#[test]
fn the_functions_that_count_are_luas_own() {
    holds(
        "local s = 'h\\u{e9}\\u{4e2d}x'
        assert(s:upper() == 'H\\u{e9}\\u{4e2d}X' and ('aBc'):lower() == 'abc' and ('abc'):reverse() == 'cba' and string.upper(12) == '12')
        assert(select('#', ('abc'):byte(1, -1)) == 3 and select('#', (''):byte()) == 0 and string.char() == '' and string.char(65, 66) == 'AB')
        assert(('abc'):sub(-2) == 'bc' and ('abc'):sub(5) == '' and ('%5.1f|%s|%q'):format(1.25, 'a', 'b') == '  1.2|a|\"b\"')
        assert(utf8.len(s) == 4 and utf8.len(s, 3) == nil and select(2, utf8.len(s, 3)) == 3 and utf8.len(s, 7, -1) == 1 and utf8.len('') == 0)
        assert(utf8.codepoint(s) == 104 and select('#', utf8.codepoint(s, 1, -1)) == 4 and utf8.codepoint(s, -1) == 120)
        assert(utf8.offset(s, 3) == 4 and utf8.offset(s, -1) == 7 and utf8.offset(s, 0, 5) == 4 and utf8.offset(s, 9) == nil)
        assert(utf8.char(233, 120) == '\\u{e9}x' and utf8.char() == '')
        local seen = {} for at, code in utf8.codes(s) do seen[#seen + 1] = at .. ':' .. code end
        assert(table.concat(seen, ' ') == '1:104 2:233 4:20013 7:120')
        assert(string.unpack('<i4', string.pack('<i4', 77)) == 77 and select('#', string.unpack('z', 'ab\\0')) == 2)
        for _, bad in ipairs {
          function() string.upper() end, function() string.sub({}) end, function() utf8.len() end, function() utf8.codes() end,
          function() utf8.offset() end, function() utf8.codepoint('a', 5) end, function() string.format() end,
          function() string.unpack('i4', 'a') end, function() string.char(256) end, function() for _ in utf8.codes('\\xff') do end end,
        } do assert(not pcall(bad)) end",
    );
}

/// Each call from the game has its own time, whatever lies between them.
#[test]
fn time_between_the_calls_is_nobodys() {
    let mut stage =
        Stage::new("civ.scen.onTurn(function() for i = 1, 20000 do end civ.ui.text('well') end)");
    stage.host.shared.allow_ms(1500);
    std::thread::sleep(std::time::Duration::from_millis(1600));
    stage.tell(Hook::Turn(1));
    assert_eq!(stage.told(), ["well"]);
    assert_eq!(stage.host.gave_up(), None);
}

/// What cannot be counted is stopped by the clock, and no script is called from then on.
#[test]
fn operators_on_long_texts_are_stopped_by_the_clock() {
    for line in ["local x = a .. 'b'", "local x = a == b", "local x = a < b"] {
        let mut stage = Stage::new(&format!(
            "local a, b = string.rep('a', 1 << 24) .. 'x', string.rep('a', 1 << 24) .. 'y'
            civ.scen.onTurn(function() while true do pcall(function() while true do {line} end end) end end)
            civ.scen.onScenarioLoaded(function() for i = 1, 20000 do end civ.ui.text('well') end)"
        ));
        stage.host.shared.allow_ms(300);
        let start = std::time::Instant::now();
        stage.tell(Hook::Turn(1));
        assert!(start.elapsed().as_secs() < 60, "{line}");
        assert_eq!(stage.told(), [format!("! {}", machine::GAVE_UP)], "{line}");
        assert_eq!(stage.host.gave_up(), Some(machine::GAVE_UP));
        assert!(matches!(stage.tell(Hook::ScenarioLoaded), Answer::None));
        assert_eq!(
            stage.told(),
            Vec::<String>::new(),
            "nothing is called any more"
        );
    }
}

#[test]
fn a_greedy_script_ends() {
    for script in [
        "local s = 'x' while true do s = s .. s end",
        "local t = {} while true do t[#t + 1] = {} end",
        "local t = {} while true do t = {t, string.rep('y', 1 << 20)} end",
        "string.rep('x', 1 << 40)",
    ] {
        let stage = Stage::new(script);
        let told = stage.told();
        assert_eq!(told.len(), 1, "{script}: {told:?}");
        assert!(
            told[0].contains("memory")
                || told[0].contains("too long")
                || told[0].contains("too large"),
            "{script}: {told:?}"
        );
    }
}

/// A hook that fails says so once and is asked again; one that runs over is left alone.
#[test]
fn the_game_goes_on_without_a_hook_that_fails() {
    let mut stage = Stage::new(
        "local n = 0
        civ.scen.onTurn(function(turn) n = n + 1 if turn > 5 then civ.ui.text('turn', n) end nothing.at = all end)
        civ.scen.onScenarioLoaded(function() while true do end end)",
    );
    stage.host.shared.allow(1_000_000);
    stage.tell(Hook::Turn(1));
    let told = stage.told();
    assert_eq!(told.len(), 1);
    assert!(
        told[0].starts_with("! A script of this scenario failed (onTurn): events.lua:2:"),
        "{told:?}"
    );
    stage.tell(Hook::Turn(2));
    assert!(stage.told().is_empty(), "the same trouble is told once");
    stage.tell(Hook::Turn(6));
    assert_eq!(stage.told(), ["turn\n3"]);
    stage.tell(Hook::ScenarioLoaded);
    assert!(stage.told()[0].ends_with("The game goes on without it."));
    stage.tell(Hook::ScenarioLoaded);
    assert!(stage.told().is_empty());
    stage.tell(Hook::Turn(7));
    assert_eq!(
        stage.told(),
        ["turn\n4"],
        "the other hook has an allowance of its own"
    );
}

/// Two games of one seed are the same, another seed is another; a question leaves no draw behind.
#[test]
fn draws_and_clock_follow_the_seed() {
    let script = "
        math.randomseed(os.time())
        local seen = {}
        function draw() for i = 1, 5 do seen[#seen + 1] = math.random(1000) end return table.concat(seen, ' ') .. os.date(' %c') end
        civ.scen.onSave(draw)";
    let game = |seed, asked| {
        let mut stage = Stage::with(&[("events.lua", script)], seed);
        stage.tell(Hook::Start);
        if asked {
            let look = stage.world.clone();
            stage.host.call(Board::Look(&look), Hook::Save);
        }
        stage.tell(Hook::Save)
    };
    assert_eq!(game(1, false), game(1, false));
    assert_ne!(game(1, false), game(2, false));
    // A number of the script's own as the seed is another in another game.
    let fixed =
        "math.randomseed(5) civ.scen.onSave(function() return tostring(math.random(30000)) end)";
    let draw = |seed| {
        let mut stage = Stage::with(&[("events.lua", fixed)], seed);
        stage.tell(Hook::Start);
        stage.tell(Hook::Save)
    };
    assert_eq!(draw(1), draw(1));
    assert_ne!(draw(1), draw(2));
    let (Answer::Text(alone), Answer::Text(asked)) = (game(1, false), game(1, true)) else {
        panic!("no text");
    };
    assert!(asked.ends_with(&alone), "{asked} / {alone}");
    holds(
        "for i = 1, 200 do
          local r = math.random()
          assert(r >= 0 and r < 1 and math.random(3) <= 3 and math.random(-2, 2) >= -2)
        end
        local seen = {} for i = 1, 200 do seen[math.random(3)] = true end assert(seen[1] and seen[2] and seen[3])
        assert(math.random(5, 5) == 5 and not pcall(math.random, 0) and not pcall(math.random, 2, 1))
        assert(not pcall(math.random, 2.5))
        assert(os.time {year = 2000, month = 1, day = 1, hour = 0} == 946684800)
        assert(os.date('%Y-%m-%d %H:%M:%S', 951782400) == '2000-02-29 00:00:00')
        assert(os.date('*t', 951782400).yday == 60 and os.date('%A', 951782400) == 'Tuesday')
        assert(os.time() < os.time() and os.clock() <= os.clock())",
    );
}

#[test]
fn tables_are_gone_through_in_one_order() {
    holds(
        "local t = {b = 1, a = 2, [3] = 3, [1.5] = 4, [-1] = 5, [true] = 6, [civ.getTribe(2)] = 7, [civ.getTribe(1)] = 8}
        local order = {}
        for k, v in pairs(t) do order[#order + 1] = v end
        assert(table.concat(order) == '65432187' or error(table.concat(order)))
        local k, seen = nil, {}
        repeat k = next(t, k) if k ~= nil then seen[#seen + 1] = t[k] end until k == nil
        assert(table.concat(seen) == table.concat(order), table.concat(seen))
        assert(next({}) == nil)
        assert(not pcall(next, {}, 1))
        for k in pairs(t) do t[k] = nil end
        assert(next(t) == nil)
        local list, seen = {1, 2, 3, 4}, 0
        for k in pairs(list) do seen = seen + 1 list[k + 1] = nil end assert(seen == 2, 'what goes on the way is passed over')
        local own = setmetatable({}, {__pairs = function() return function(_, k) if not k then return 1, 2 end end end})
        for k, v in pairs(own) do assert(k == 1 and v == 2) end
        assert(not pcall(pairs, nil))
        assert(tostring({}) ~= tostring({}) and tostring(print):find '^function: ' and #string.format('%s', {}) == 15)
        assert(tostring(nil) == 'nil' and tostring(1.5) == '1.5' and not pcall(tostring))
        local list = {5, 3, 9, 1, 1, 7, 2}
        table.sort(list) assert(table.concat(list) == '1123579')
        table.sort(list, function(a, b) return a > b end) assert(table.concat(list) == '9753211')
        local many = {} for i = 1, 1000 do many[i] = {math.random(9), i} end
        table.sort(many, function(a, b) return a[1] < b[1] end)
        for i = 2, 1000 do assert(many[i - 1][1] < many[i][1] or many[i - 1][1] == many[i][1] and many[i - 1][2] < many[i][2]) end",
    );
}

/// Tables, functions and threads as keys (#997): Lua goes through them by their addresses, which are others in every run. Each
/// machine here has its own, so many of them show it.
#[test]
fn keys_without_an_order_get_one_or_are_refused() {
    let same = |source: &str| {
        let run = || {
            // Something else in the way each time, so that addresses move.
            let _in_the_way: Vec<Vec<u8>> = (1..40).map(|n| vec![0; 24 * n]).collect();
            holds(source).world.treasury[1]
        };
        let first = run();
        assert!((0..12).all(|_| run() == first), "{source}");
        first
    };
    // By what their values are.
    assert_eq!(
        same("local t = {} for i = 1, 12 do t[{}] = i end for _, i in pairs(t) do civ.getTribe(1).money = 100 + i break end"),
        101
    );
    // By what they hold, also deeper down and with keys of the same kind in them.
    assert_eq!(
        same(
            "local t = {} for i = 1, 12 do t[{at = {i, {}}, [{}] = 1, [print] = i}] = true end
            for k in pairs(t) do civ.getTribe(1).money = 100 + k.at[1] break end"
        ),
        101
    );
    // By the number they got when their order was first asked for, whatever they hold by then; `next` goes the same way.
    assert_eq!(
        same("local t = {} for i = 1, 9 do t[{i}] = i end for k in pairs(t) do k[1] = 0 t[k] = 10 - t[k] end
            local k, n = nil, 0 repeat k = next(t, k) if k then n = n * 10 + t[k] end until not k or n > 999
            civ.getTribe(1).money = n"),
        9876
    );
    // Functions by where they stand, objects of the interface by what they are, threads by their values.
    same("local t = {[function() return 1 end] = true,
            [function() return 2 end] = true, [coroutine.create(print)] = 1, [coroutine.create(print)] = 2, [{civ.getTribe(2)}] = 1, [{civ.getTribe(1)}] = 1}
        local n = 0 for k, v in pairs(t) do n = n * 7 + ({table = 1, ['function'] = 2, thread = 3})[type(k)] end
        civ.getTribe(1).money = n % 30000");
    // Whoever cannot be told apart is refused, always, and one alone needs no order.
    holds(
        "local t = {[{}] = 1, [{}] = 1}
        local ok, why = pcall(pairs, t) assert(not ok and why:find 'told apart')
        ok, why = pcall(next, t) assert(not ok and why:find 'told apart')
        local round = {} round.round = round
        for k in pairs({[round] = 1, a = 2}) do end
        for k in pairs({[{1}] = 1, [{2}] = 1}) do assert(#k == 1) end",
    );
}

/// Our patterns against Lua's own, over all short patterns of a small alphabet and some longer ones.
#[test]
fn patterns_match_as_luas_own() {
    use mlua::{Function, Lua};
    let own = Stage::new("");
    let ours: Table = own.host.lua.globals().get("string").unwrap();
    let plain = Lua::new();
    let theirs: Table = plain.globals().get("string").unwrap();
    let show = r#"
        local string = ...
        return function(name, ...)
          local all = table.pack(pcall(string[name], ...))
          if not all[1] then return "error" end
          for i = 2, all.n do all[i] = tostring(all[i]) end
          return table.concat(all, "|", 2, all.n)
        end"#;
    let ours: Function = own.host.lua.load(show).call(ours).unwrap();
    let theirs: Function = plain.load(show).call(theirs).unwrap();
    let letters = [
        "a", "b", ".", "%a", "%d", "[ab]", "[^a]", "*", "+", "-", "?", "(", ")", "()", "^", "$",
        "%1", "%b()", "%f[%w]", "%", "[", "]", "%A", "[%d-]", "[a-c]",
    ];
    let mut patterns: Vec<String> = vec![
        "([^\r\n]+)".into(),
        "^(%w+)%s*=%s*(.-)%s*$".into(),
        "((a)(b))%2".into(),
        "%s*(%-?%d+%.?%d*)".into(),
        "[]a]".into(),
        "[^]a]".into(),
        "[%a_][%w_]*".into(),
        "%f[%a]%a+%f[%A]".into(),
        "(()a*())".into(),
        ".-b()".into(),
        "[a-]".into(),
        "[%]]".into(),
        "%z".into(),
        "[[:alpha:]]".into(),
        String::new(),
    ];
    for a in letters {
        for b in letters {
            for c in ["", "a", "*", "(", ")", "%1", "$", "?"] {
                patterns.push(format!("{a}{b}{c}"));
            }
        }
    }
    let texts = ["", "a", "ab", "(ab) 12-b", "aab=bba 3.5]", "x\ny\r\nz_[a]"];
    let mut cases = 0;
    for text in texts {
        for pattern in &patterns {
            own.host.shared.begin();
            for from in [1, 2, -1, 0, 9] {
                for name in ["find", "match"] {
                    let args = (name, text, pattern.as_str(), from);
                    let (a, b): (String, String) =
                        (ours.call(args).unwrap(), theirs.call(args).unwrap());
                    assert_eq!(a, b, "{name} {text:?} {pattern:?} {from}");
                    cases += 1;
                }
            }
            for by in ["<%0>", "%1", "%%", "%2", "%x"] {
                for most in [None, Some(0), Some(1)] {
                    let args = ("gsub", text, pattern.as_str(), by, most);
                    let (a, b): (String, String) =
                        (ours.call(args).unwrap(), theirs.call(args).unwrap());
                    assert_eq!(a, b, "gsub {text:?} {pattern:?} {by:?} {most:?}");
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 500_000, "{cases}");
    holds(
        "local all = {}
        for k, v in string.gmatch('a=1, b=22', '(%w+)=(%w+)') do all[#all + 1] = k .. v end
        assert(table.concat(all, ' ') == 'a1 b22')
        local n = 0 for w in ('abc'):gmatch '' do n = n + 1 end assert(n == 4)
        assert(('hello world'):gsub('o', {o = '0'}) == 'hell0 w0rld')
        assert(('abc'):gsub('%w', function(c) if c == 'b' then return 'X' end end) == 'aXc')
        assert(('a.b'):find('.', 1, true) == 2 and ('a'):find('', 10) == nil)
        assert(not pcall(string.gsub, 'a', 'a', function() return {} end))",
    );
}

#[test]
fn require_finds_the_scenarios_files_and_ours() {
    let mut stage = Stage::with(
        &[
            (
                "Events.lua",
                "local here = string.gsub(debug.getinfo(1).source, '@', '')
                local folder = string.gsub(here, 'events.lua', '')
                assert(string.find(package.path, folder, 1, true) == nil)
                package.path = package.path .. ';' .. folder .. 'Lua\\\\?.lua;' .. civ.getToTDir() .. '\\\\lua\\\\?.lua'
                assert(require('Inner').name == 'Inner' and require 'Inner' == require 'Inner')
                assert(require('beside') == true and require 'functions'.split('a,b;c', ',;') == 'a')
                assert(require 'civlua'.domain.sea == 2)
                local ok, why = pcall(require, 'gen')
                assert(not ok and tostring(why):find(\"module 'gen' is not in the scenario's folder\", 1, true))
                assert(debug.getinfo(1).currentline == 10, debug.getinfo(1).currentline)",
            ),
            ("Lua/inner.lua", "local name = ... return {name = name}"),
            ("beside.lua", "\u{ef}\u{bb}\u{bf}-- a mark of Windows' editors before it\n"),
        ],
        1,
    );
    stage.tell(Hook::Start);
    assert_eq!(stage.told(), Vec::<String>::new());
}

/// The module `civlua` does what its description says.
#[test]
fn civlua_does_as_described() {
    let mut stage = holds(
        "local civlua, func = require 'civlua', require 'functions'
        local state = {}
        for i = 1, 2 do civlua.justOnce(civlua.property(state, 'once'), function() state.n = (state.n or 0) + 1 end) end
        assert(state.n == 1 and state.once == true)
        local tiles, tribes = 0, 0
        for tile in civlua.iterateTiles() do tiles = tiles + 1 assert((tile.x + tile.y) % 2 == 0) end
        for tribe in civlua.iterateTribes() do assert(tribe.id == tribes) tribes = tribes + 1 end
        assert(tiles == 128 and tribes == 8)
        assert(civlua.findUnitType 'Phalanx'.id == 1 and civlua.findUnitType 'phalanx' == nil)
        assert(civlua.findCity 'Roma'.id == 0 and civlua.findTribe 'Testers'.id == 1)
        assert(civlua.findCapital(civ.getTribe(1)) == nil)
        civ.addImprovement(civ.getCity(0), civ.getImprovement(1))
        assert(civlua.findCapital(civ.getTribe(1)) == civ.getCity(0))
        local kind, own, other = civ.getUnitType(1), civ.getTribe(1), civ.getTribe(2)
        local free, city = civ.getTile(2, 2, 0), civ.getTile(8, 8, 0)
        assert(civlua.isValidUnitLocation(kind, own, free) and civlua.isValidUnitLocation(kind, own, city))
        assert(not civlua.isValidUnitLocation(kind, other, city) and not civlua.isValidUnitLocation(kind, own, nil))
        assert(not civlua.isValidUnitLocation(civ.getUnitType(2), own, free))
        local two = civlua.createUnit(kind, own, {{99, 99, 0}, {2, 2, 0}}, {count = 2, veteran = true, homeCity = civ.getCity(0)})
        assert(#two == 2 and two[1].location == free and two[2].veteran and two[1].homeCity.name == 'Roma')
        assert(not civlua.isValidUnitLocation(kind, other, free))
        assert(#civlua.createUnit(kind, own, {}, {inCapital = true, randomize = false}) == 1)
        assert(#civlua.createUnit(kind, own, {{99, 99, 0}}) == 0)
        local kept = {1, 'a \"b\"\\n', {x = true, y = 1.5}, own, free, kind, city = civ.getCity(0), unit = two[1], t = civ.getTech(3),
          i = civ.getImprovement(2), w = civ.getWonder(4), g = civ.getTerrain(0, 1, 2), b = civ.getBaseTerrain(0, 1)}
        local again = civlua.unserialize(civlua.serialize(kept))
        for i = 1, 2 do assert(again[i] == kept[i]) end
        assert(again[3].x == true and again[3].y == 1.5)
        for _, k in ipairs {4, 5, 6, 'city', 'unit', 't', 'i', 'w', 'g', 'b'} do assert(again[k] == kept[k], k) end
        assert(not pcall(civlua.serialize, print))
        assert(select('#', func.splitlines 'a\\r\\nb\\nc') == 3)
        local list = {1, 2, 3} func.shuffle(list) table.sort(list) assert(table.concat(list) == '123')
        civ.scen.onSave(function() return civlua.serialize({n = 7}) end)
        civ.scen.onLoad(function(text) civ.ui.text(tostring(civlua.unserialize(text).n)) end)",
    );
    let Answer::Text(saved) = stage.tell(Hook::Save) else {
        panic!("no text");
    };
    stage.tell(Hook::Load(&saved));
    assert_eq!(stage.told(), ["7"]);
}

#[test]
fn objects_are_what_the_world_has() {
    holds(
        "local w, h, maps = civ.getAtlasDimensions()
        assert(w == 16 and h == 16 and maps == 1 and civ.getMapDimensions() == 16)
        assert(civ.getTile(1, 2, 0) == nil and civ.getTile(2, 2, 1) == nil and civ.getTile(-2, 2, 0) == nil)
        assert(civ.getUnit(99) == nil and civ.getCity(5) == nil and civ.getTribe(8) == nil and civ.getUnitType(3) == nil)
        assert(civ.getTech(100) == nil and civ.getImprovement(40) == nil and civ.getWonder(28) == nil and civ.getMap(1) == nil)
        local u, c, t = civ.getUnit(0), civ.getCity(0), civ.getTribe(1)
        assert(civ.isUnit(u) and civ.isCity(c) and civ.isTribe(t) and not civ.isUnit(c) and not civ.isCity(3) and not civ.isTile(nil))
        assert(civ.isTile(u.location) and civ.isUnitType(u.type) and civ.isBaseTerrain(u.location.baseTerrain))
        assert(civ.isTerrain(u.location.terrain) and civ.isImprovement(civ.getImprovement(1)) and civ.isWonder(civ.getWonder(0)))
        assert(civ.isTech(civ.getTech(0)) and civ.isLeader(t.leader) and civ.isMap(civ.getMap(0)))
        assert(civ.getUnit(0) == u and ({[u] = 5})[civ.getUnit(0)] == 5 and u ~= civ.getUnit(1))
        assert(u.owner == t and u.type.name == 'Settlers' and u.location.x == 3 and u.hitpoints == 20 and u.damage == 0)
        assert(u.order == -1 and u.gotoTile == nil and u.carriedBy == nil and u.nothing == nil)
        assert(c.name == 'Roma' and c.size == 1 and c.owner == t and c.location == civ.getTile(8, 8, 0) and c.location.city == c)
        assert(c.sizeForTribe[t] == 0 and #c.tradeRoutes == 0 and c.tradeRoutes[0] == nil)
        assert(t.name == 'Testers' and t.isHuman and t.active and t.numUnits == 1 and t.numCities == 1)
        assert(not civ.getTribe(2).isHuman and not civ.getTribe(5).active and t.ishuman == nil)
        assert(civ.getTribe(0).name == 'Barbarians' and civ.getTribe(0).leader == nil)
        assert(civ.getPlayerTribe() == t and civ.getCurrentTribe() == nil and civ.getActiveUnit() == nil)
        local seen = 0 for unit in civ.iterateUnits() do assert(unit.id == seen) seen = seen + 1 end assert(seen == 2)
        for city in civ.iterateCities() do assert(city == c) end
        for unit in u.location.units do assert(unit == u) end
        assert(u.location.defender == t and civ.getTile(2, 2, 0).defender == nil and civ.getTile(2, 2, 0).units() == nil)
        assert(tostring(u) == 'Unit<type=Settlers, owner=1, damage=0, moveSpent=' .. u.moveSpent .. ', x=3, y=4, z=0>' or error(tostring(u)))
        assert(civ.getMap(0).width == 16 and civ.getMap(0):getBaseTerrain(1).name == 'Plains')
        assert(civ.getTurn() == 1 and civ.getGameYear() == -4000 and civ.game.difficulty == 4)
        assert(civ.cosmic.roadMultiplier == 3 and civ.cosmic.foodRows == 10 and civ.cosmic.numberOfUnitTypes == 3)
        assert(totpp.version.minor >= 16 and totpp.patches.NothingOfTheKind == false)
        local p = civ.getUnitType(1)
        assert(p.attack == 1 and p.defense == 2 and p.hitpoints == 10 and p.move == 3 and p.cost == 2 and p.role == 1 and p.flags == 3)
        assert(p.prereq.id == 8 and p.expires.id == 8 and civ.getUnitType(0).prereq == nil and p.domain == 0)
        local b = civ.getBaseTerrain(0, 1)
        assert(b.abbrev == 'Pln' and b.moveCost == 1 and b.canIrrigate and b.irrigateTo == nil and not b.canMine)
        assert(b.mineTo == civ.getBaseTerrain(0, 3) and b.transformTo.type == 2 and b.mineTurns == 15 and not b.impassable)
        assert(civ.getBaseTerrain(0, 3).impassable and civ.getTerrain(0, 0, 0).shields == 1 and civ.getTerrain(0, 1, 0).food == 1)
        assert(p:canEnter(civ.getTile(2, 2, 0)) and civ.canEnter(p, u.location))",
    );
}

#[test]
fn what_a_script_sets_is_in_the_world() {
    let stage = holds(
        "local u, c, t, o = civ.getUnit(0), civ.getCity(0), civ.getTribe(1), civ.getTribe(2)
        u.damage, u.veteran, u.homeCity, u.order = 7, true, c, 2
        assert(u.damage == 7 and u.hitpoints == 13 and u.veteran and u.homeCity == c and u.order == 2)
        u.homeCity = nil assert(u.homeCity == nil)
        u.gotoTile = civ.getTile(6, 6, 0) assert(u.gotoTile.x == 6 and u.order == 12)
        u.moveSpent = 1 assert(u.moveSpent == 1)
        u.owner = o assert(u.owner == o)
        c.name, c.shields, c.food, c.originalOwner = 'Nova Roma', 12, -3, o
        assert(c.name == 'Nova Roma' and c.shields == 12 and c.food == -3 and c.originalOwner == o)
        c.currentProduction = civ.getUnitType(1) assert(c.currentProduction == civ.getUnitType(1))
        c.currentProduction = civ.getImprovement(2) assert(c.currentProduction.name == 'Barracks')
        c.currentProduction = civ.getWonder(3) assert(c.currentProduction == civ.getWonder(3))
        c.sizeForTribe[o] = 4 assert(c.sizeForTribe[o] == 4)
        t.money, t.researchProgress, t.researching, t.betrayals = 40000, 9, civ.getTech(5), 2
        assert(t.money == 40000 and t.researchProgress == 9 and t.researching.id == 5 and t.betrayals == 2)
        t.researching = nil assert(t.researching == nil)
        t.treaties[o] = 0x2001 t.attitude[o] = 100 t.reputation[o] = -10
        assert(t.treaties[o] == 0x2001 and o.treaties[t] ~= 0x2001 and t.attitude[o] == 100 and t.reputation[o] == -10)
        t.name, t.adjective = 'Tested', 'Testy' assert(t.name == 'Tested')
        local g = civ.getTile(4, 4, 0)
        g.improvements, g.river, g.owner, g.visibility = 0x90, true, o, 0x82
        assert(g.improvements == -112 and g.river and g.owner == o and g.visibility == -126)
        g.terrainType = 0 assert(g.terrainType % 16 == 0 and g.baseTerrain.name == 'Desert' and g.river)
        g.baseTerrain = civ.getBaseTerrain(0, 2) assert(g.terrain.type == 2 and g.fertility == 0)
        g.visibleImprovements[t] = 4 assert(g.visibleImprovements[t] == 4)
        g.owner = nil assert(g.owner == nil)
        civ.game.rules.flatWorld = true assert(civ.game.rules.flatWorld)
        for _, wrong in ipairs {function() u.id = 3 end, function() u.damage = 1.5 end, function() c.owner = 2 end,
          function() t.isHuman = false end, function() g.x = 2 end, function() civ.cosmic.nothing = 1 end} do
          assert(not pcall(wrong), _)
        end",
    );
    let w = &stage.world;
    assert_eq!((w.units[0].damage, w.units[0].owner), (7, 2));
    assert_eq!((w.treasury[1], w.diplomacy[1][2]), (40_000, 0x2001));
    let tile = w.map.stored_index(4, 4).unwrap();
    assert!(w.map.road[tile] && !w.map.rail[tile] && w.map.improvements[tile] == 0x90);
}

/// A changed rule is what the engine's own accessors read, and the game is given it once.
#[test]
fn a_script_changes_the_rules() {
    let stage = holds(
        "local p, b, g = civ.getUnitType(1), civ.getBaseTerrain(0, 1), civ.getTerrain(0, 1, 0)
        p.attack, p.defense, p.hitpoints, p.firepower, p.move, p.cost, p.role, p.hold = 5, 6, 30, 2, 6, 9, 0, 3
        p.flags, p.prereq, p.expires, p.domain, p.range, p.tribeMayBuild = 5, nil, civ.getTech(8), 1, 2, 6
        assert(p.attack == 5 and p.hitpoints == 30 and p.move == 6 and p.flags == 5 and p.tribeMayBuild == 6)
        b.moveCost, b.defense, b.canIrrigate, b.mineTo, b.impassable, g.food = 3, 4, false, nil, true, 7
        assert(b.moveCost == 3 and not b.canIrrigate and b.mineTo == nil and b.impassable and g.food == 7)
        civ.cosmic.shieldRows = 8 assert(civ.cosmic.shieldRows == 8)
        civ.getImprovement(2).cost, civ.getImprovement(2).upkeep = 7, 3
        totpp.movementMultipliers.railroad = 4 assert(totpp.movementMultipliers.railroad == 4 and totpp.movementMultipliers.road == nil)",
    );
    let r = stage.host.new_rules().expect("changed");
    let unit = (
        r.unit_attack(1),
        r.unit_defense(1),
        r.unit_hits(1),
        r.unit_firepower(1),
    );
    assert_eq!(unit, (Some(5), Some(6), Some(3), Some(2)));
    let more = (
        r.unit_move(1),
        r.unit_cost(1),
        r.unit_role(1),
        r.unit_hold(1),
        r.unit_flags(1),
    );
    assert_eq!(more, (Some(2), Some(9), Some(0), Some(3), Some(5)));
    assert_eq!(
        (r.unit_prereq_raw(1), r.unit_until_raw(1)),
        (Some("nil"), Some("Bro"))
    );
    assert_eq!(
        (r.unit_domain(1), r.unit_range(1), r.unit_civ_mask(0)),
        (Some(1), Some(2), 255)
    );
    assert_eq!(
        (
            r.terrain_move_cost(1),
            r.terrain_defense(1),
            r.terrain_yield(1, 0)
        ),
        (Some(3), Some(4), Some(7))
    );
    assert!(engine::terrain_work::impassable(&r, 1));
    assert_eq!(
        (
            r.cosmic_row(4),
            r.improvement_cost(2),
            r.improvement_upkeep(2)
        ),
        (Some(8), Some(7), Some(3))
    );
    assert_eq!(stage.host.new_rules(), None, "given once");
    assert_eq!(
        holds("civ.getUnitType(1).attack = 1").host.new_rules(),
        None,
        "nothing changed"
    );
}

#[test]
fn acts_go_through_the_engine() {
    let stage = holds(
        "local t, o, kind, at = civ.getTribe(1), civ.getTribe(2), civ.getUnitType(1), civ.getTile(2, 2, 0)
        local u = civ.createUnit(kind, o, at)
        assert(u.owner == o and u.type == kind and u.location == at and at.defender == o and not u.veteran and u.order == -1)
        u:teleport(civ.getTile(6, 2, 0)) assert(u.location.x == 6 and at.defender == nil and at.improvements & 1 == 0 and u.location.improvements & 1 == 1)
        civ.teleportUnit(u, at) assert(u.location == at)
        civ.deleteUnit(u) assert(at.defender == nil and civ.getUnit(u.id) == nil)
        assert(not t:hasTech(civ.getTech(4)))
        t:giveTech(civ.getTech(4)) assert(civ.hasTech(t, civ.getTech(4)) and civ.getTech(4).researched)
        civ.takeTech(t, civ.getTech(4)) assert(not t:hasTech(civ.getTech(4)))
        civ.giveTech(civ.getTribe(5), civ.getTech(4)) assert(not civ.getTribe(5):hasTech(civ.getTech(4)), 'nobody lives there')
        local c = civ.getCity(0)
        c:addImprovement(civ.getImprovement(2)) assert(c:hasImprovement(civ.getImprovement(2)))
        civ.removeImprovement(c, civ.getImprovement(2)) assert(not civ.hasImprovement(c, civ.getImprovement(2)))
        local n = civ.createCity(o, civ.getTile(2, 12, 0))
        assert(n.owner == o and n.size == 1 and civ.createCity(o, n.location) == nil)
        n.size = 4 civ.captureCity(n, t) assert(n.owner == t and n.size < 4)
        civ.deleteCity(n) assert(civ.getTile(2, 12, 0).city == nil and n.owner == t)
        t.treaties[o], o.treaties[t] = 1, 1
        civ.makeAggression(t, o) assert(t.treaties[o] & 0x2000 ~= 0)
        civ.getWonder(3):destroy() assert(civ.getWonder(3).destroyed and civ.getWonder(3).city == nil)
        civ.getWonder(4).city = c assert(civ.getWonder(4).city == c)
        civ.enableTechGroup(t, 3, 2) assert(not pcall(civ.enableTechGroup, t, 8, 0) and not pcall(civ.enableTechGroup, t, 1, 3))
        o:kill() assert(not o.active and o.numUnits == 0)
        assert(not pcall(civ.createUnit, 1, t, at) and not pcall(civ.deleteUnit, nil))
        civ.playVideo('x.avi') civ.sleep(100) civ.ui.redrawMap() civ.ui.centerView(at)
        civ.endGame(true)",
    );
    assert!(stage.world.game_over.is_some_and(|over| over.endscreens));
}

/// Texts and boxes reach the person's screen; nobody is asked yet, so the first option is taken.
#[test]
fn boxes_are_told_and_answered() {
    let stage = Stage::new(
        "civ.ui.text('one', 'two')
        local d = civ.ui.createDialog()
        d.title, d.width = 'Title', 300
        assert(civ.isDialog(d) and d.title == 'Title' and d.width == 300)
        d:addText('What now?') d:addOption('Nothing', 5) d:addOption('Much', 6)
        d:addCheckbox('Tick', 1, true) d:addCheckbox('Tock', 2)
        d:addImage(civ.ui.loadImage('x.bmp', 0, 0, 8, 8))
        assert(d:show() == 5 and d:getCheckboxState(1) and not d:getCheckboxState(2))
        assert(not pcall(d.show, d))
        local e = civ.ui.createDialog() e:addText('Known.') assert(e:show() == 0)",
    );
    assert_eq!(
        stage.told(),
        [
            "one\ntwo",
            "Title\nWhat now?\nNothing <x.bmp [0, 0, 8, 8]>",
            "Known."
        ]
    );
}

/// Whether a nuclear weapon goes off, and the attacks a type and a unit have.
#[test]
fn nuclear_weapons_and_attacks_are_asked_for() {
    let mut stage = Stage::new(
        "civ.scen.onUseNuclearWeapon(function(unit, tile)
          civ.ui.text(unit.id .. ' at ' .. tile.x .. ',' .. tile.y)
          return tile.x == 4
        end)
        civ.scen.onTurn(function(turn)
          local kind, unit = civ.getUnitType(1), civ.getUnit(0)
          if turn == 1 then
            assert(kind.attacksPerTurn == nil and not pcall(function() kind.attacksPerTurn = 1 end))
          else
            assert(civ.getUnitType(0).attacksPerTurn == 2 and kind.attacksPerTurn == 0)
            kind.attacksPerTurn = 7
            assert(kind.attacksPerTurn == 7 and civ.getUnitType(0).attacksPerTurn == 2)
            assert(unit.attackSpent == 0)
            unit.attackSpent = 3
            assert(unit.attackSpent == 3)
          end
        end)",
    );
    for (x, may) in [(4, true), (6, false)] {
        let hook = Hook::UseNuclearWeapon {
            unit: 0,
            at: (x, 2),
        };
        assert_eq!(stage.tell(hook), Answer::Yes(may));
    }
    assert_eq!(stage.told(), ["0 at 4,2", "0 at 6,2"]);
    stage.tell(Hook::Turn(1));
    let mut rules = rules();
    let table = tot_kit::parse_rules("@ATTACKS\n2\n");
    let table = table.section("ATTACKS").unwrap().clone();
    rules.sections.insert("ATTACKS".into(), table);
    stage.host.set_rules(&rules);
    engine::tests_support::limits_attacks(&mut stage.world);
    stage.tell(Hook::Turn(2));
    assert_eq!(stage.told(), Vec::<String>::new());
    let rules = stage.host.new_rules().unwrap();
    assert_eq!(stage.world.attack_limit(&rules, 1), Some(7));
    assert_eq!(stage.world.attacks_made(0), 3);
}

/// ToTPP's further advances: as many as the rules ask for, by their numbers, and written as `X68`. Older games have a
/// hundred.
#[test]
fn scripts_know_the_further_advances() {
    let mut rules = rules_of(&format!("{RULES}@COSMIC2\nNumberOfTechs, 160\n"));
    let table = rules.sections.get_mut("CIVILIZE").unwrap();
    for id in 100..170 {
        let needs = tot_kit::advance_id(id - 1);
        let row = [&format!("Colony {id}"), "4", "1", &needs, "nil", "0", "3"];
        table.rows.push(row.map(String::from).to_vec());
        table.comments.push(String::new());
    }
    let script = "civ.scen.onTurn(function(turn)
          local t, new, last = civ.getTribe(1), civ.getTech(104), civ.getTech(159)
          if turn == 1 then assert(new == nil and civ.getTech(99) and not civ.getTech(100)) return end
          assert(new.id == 104 and new.name == 'Colony 104' and new.prereq1 == civ.getTech(103))
          assert(last and civ.getTech(160) == nil and not t:hasTech(last))
          t:giveTech(last) assert(t:hasTech(last) and last.researched)
          t:takeTech(last) assert(not t:hasTech(last))
          t:giveTech(new) t.researching = last assert(t.researching == last)
          civ.getUnitType(1).prereq = new assert(civ.getUnitType(1).prereq == new)
          civ.getImprovement(2).prereq = civ.getTech(100)
        end)";
    let mut stage = Stage::new(script);
    stage.host.set_rules(&rules);
    stage.tell(Hook::Turn(1));
    engine::tests_support::has_all_advances(&mut stage.world);
    stage.tell(Hook::Turn(2));
    assert_eq!(stage.told(), Vec::<String>::new());
    let new = stage.host.new_rules().unwrap();
    assert_eq!(new.unit_prereq_raw(1), Some("X68"));
    assert_eq!(new.improvement_prereq_raw(2), Some("X64"));
    assert_eq!(stage.world.techs[1][104 / 8] & 1, 1);
    assert_eq!(stage.world.research[1].target, 159);
}

/// A box brings its pictures by the names the script gave, whether there are such files or not.
#[test]
fn boxes_have_pictures() {
    let mut stage = Stage::new(
        "civ.scen.onTurn(function(turn)
          local d = civ.ui.createDialog()
          local one = civ.ui.loadImage('Pictures\\\\one.bmp')
          assert(civ.isImage(one) and one == civ.ui.loadImage('Pictures\\\\one.bmp', nil, nil, nil, nil))
          assert(one ~= civ.ui.loadImage('Pictures\\\\two.bmp'))
          d.title = 'News'
          d:addImage(one)
          d:addImage(civ.ui.loadImage('../out.gif', 1, 2, 30, 40))
          assert(not pcall(d.addImage, d, 'Pictures\\\\one.bmp') and not pcall(d.addImage, d))
          assert(not pcall(civ.ui.loadImage) and not pcall(civ.ui.loadImage, 'a.bmp', -1, 0, 5, 5))
          if turn == 2 then for i = 1, 20 do d:addImage(one) end end
          if turn == 3 then for i = 1, 5000 do civ.ui.loadImage(i .. '.bmp') end end
          d:show()
          civ.ui.text('plain')
        end)",
    );
    stage.tell(Hook::Turn(1));
    let both = "News <Pictures\\one.bmp, ../out.gif [1, 2, 30, 40]>";
    assert_eq!(stage.told(), [both, "plain"]);
    stage.tell(Hook::Turn(2));
    assert_eq!(stage.told()[0].matches(".bmp").count(), 7, "eight at most");
    stage.tell(Hook::Turn(3));
    assert!(stage.told()[0].contains("too many pictures"));
}

/// An object is the same one in every call, so a script can keep things about it in a table.
#[test]
fn an_object_is_the_key_it_was() {
    let mut stage = Stage::new(
        "local about = {}
        civ.scen.onTurn(function(turn)
          for _, thing in ipairs {civ.getUnit(0), civ.getCity(0), civ.getTribe(1), civ.getUnitType(1), civ.getTile(8, 8, 0), civ.getTile(8, 8, 0).terrain} do
            about[thing] = (about[thing] or 0) + 1
            assert(about[thing] == turn)
          end
        end)",
    );
    for turn in 1..4 {
        stage.tell(Hook::Turn(turn));
    }
    assert_eq!(stage.told(), Vec::<String>::new());
}

/// A walk through the units meets those that are there, also where one walk is in another and units come and go on the way;
/// and what is painted or paid on the way is seen at once.
#[test]
fn a_walk_meets_the_units_that_are_there() {
    let mut stage = Stage::new(
        "civ.scen.onTurn(function()
          local kind, tribe, home = civ.getUnitType(1), civ.getTribe(1), civ.getCity(0).location
          local new = {}
          for i = 1, 4 do new[i] = civ.createUnit(kind, tribe, home) end
          local function walk(at)
            local ids = {}
            for unit in civ.iterateUnits() do
              ids[#ids + 1] = unit.id
              if at then at(unit) end
            end
            return table.concat(ids, ' ')
          end
          assert(walk() == '0 1 2 3 4 5' and walk() == '0 1 2 3 4 5')
          assert(walk(function(unit) assert(#walk() == 11) end) == '0 1 2 3 4 5')
          -- The next one goes, and nothing is asked in between.
          local last = civ.createUnit(kind, tribe, home)
          assert(walk() == '0 1 2 3 4 5 6')
          assert(walk(function(unit) if unit == new[4] then civ.deleteUnit(last) end end) == '0 1 2 3 4 5')
          assert(walk() == '0 1 2 3 4 5')
          -- One that is ahead goes, and what was asked right after it does not bring it back.
          assert(walk(function(unit)
            if unit == new[1] then civ.deleteUnit(new[3]) assert(civ.getUnit(0).owner == tribe) end
          end) == '0 1 2 3 5')
          -- One that comes is met if its slot is still ahead: the first here, not the second.
          assert(walk(function(unit) if unit == new[2] then civ.createUnit(kind, tribe, home) end end) == '0 1 2 3 4 5')
          civ.deleteUnit(new[3])
          assert(walk(function(unit) if unit == new[4] then civ.createUnit(kind, tribe, home) end end) == '0 1 2 3 5')
          local tile, plains, grass = civ.getTile(2, 2, 0), civ.getTerrain(0, 1, 0), civ.getTerrain(0, 2, 0)
          assert(walk(function(unit)
            tile.terrain = plains assert(tile.terrain == plains)
            tile.terrain = grass assert(tile.terrain == grass and tile.terrain.type == 2)
            tribe.money = unit.id assert(tribe.money == unit.id and civ.getUnit(0).owner == tribe)
          end) == '0 1 2 3 4 5')
          for i = 1, #new do civ.deleteUnit(civ.getUnit(1 + i)) end
          local unit, other = civ.getUnit(0), civ.getTribe(2)
          unit.owner = other assert(unit.owner == other)
          unit.owner = tribe assert(unit.owner == tribe)
          assert(walk() == '0 1' and civ.getTile(1, 0, 0) == nil and civ.getTile(1, 0, 0) == nil)
          assert(civ.isUnit(home) == false and civ.isUnit(home) == false and civ.getTribe(9) == nil)
          assert(home ~= tile and home == civ.getCity(0).location and new[1] ~= kind)
        end)",
    );
    for turn in 1..3 {
        stage.tell(Hook::Turn(turn));
    }
    assert_eq!(stage.told(), Vec::<String>::new());
}

/// What the host has said once is said again until the world can have changed, by whatever hand.
#[test]
fn what_is_kept_is_what_stands() {
    let mut stage = Stage::new(
        "local unit, city, home = civ.getUnit(0), civ.getCity(0), nil
        local function count() local n = 0 for _ in civ.iterateUnits() do n = n + 1 end return n end
        civ.scen.onTurn(function(turn)
          assert(unit.damage == turn and unit.nothing == nil and unit[1] == nil)
          unit.damage = 5
          assert(unit.damage == 5)
          local before = count()
          home = home or city.location
          local new = civ.createUnit(civ.getUnitType(1), civ.getTribe(1), home)
          assert(count() == before + 1 and civ.getUnit(new.id) == new)
          assert(home.visibleImprovements[civ.getTribe(1)] == 0)
          home.visibleImprovements[civ.getTribe(1)] = 4
          assert(home.visibleImprovements[civ.getTribe(1)] == 4)
          home.visibleImprovements[civ.getTribe(1)] = 0
          civ.deleteUnit(new)
          assert(count() == before and civ.getUnit(new.id) == nil)
          assert(civ.getTile(1, 0, 0) == nil and civ.getTile(2.0, 0, 0) == civ.getTile(2, 0, 0) and civ.getTile(2, 0, 9) == nil)
          assert(not pcall(function() unit.owner = 'nobody' end) and unit.owner.id == 1)
          civ.game.barbarianActivity = 2
          assert(civ.isUnit(unit) and not civ.isUnit(city) and not civ.isUnit(3) and civ.canEnter(civ.getUnitType(1), home))
          unit.damage = turn + 1
        end)
        civ.scen.onUnitKilled(function(loser) civ.ui.text(loser.damage) loser.damage = 7 end)",
    );
    stage.world.units[0].damage = 1;
    stage.world.units[0].owner = 1;
    for turn in 1..4 {
        stage.tell(Hook::Turn(turn));
    }
    // The game's own hand, between two calls.
    stage.world.units[0].damage = 9;
    let (loser, winner) = (0, 0);
    stage.tell(Hook::UnitKilled { loser, winner });
    stage.world.units[0].damage = 4;
    stage.tell(Hook::Turn(4));
    assert_eq!(stage.told(), ["9"]);
}

#[test]
fn a_question_changes_nothing() {
    let stage = Stage::new(
        "civ.scen.onSave(function() assert(civ.getTribe(1).money) civ.getTribe(1).money = 5 end)",
    );
    let (world, money) = (stage.world.clone(), stage.world.treasury[1]);
    stage.host.call(Board::Look(&world), Hook::Save);
    assert_eq!(world.treasury[1], money);
    assert!(stage.told()[0].contains("nothing can be changed"));
}

/// A person's game with scripts, on the engine's little scenario.
mod games {
    use super::*;
    use engine::campaign::AiPolicy;
    use engine::events::EventEngine;
    use engine::human::{Command, Decision, Entity, HumanSession, Phase, Request};

    const SCRIPT: &str = "
        local civlua = require 'civlua'
        local state = {turns = 0, seen = {}}
        civ.scen.onLoad(function(text) state = civlua.unserialize(text) end)
        civ.scen.onSave(function() return civlua.serialize(state) end)
        civ.scen.onScenarioLoaded(function() civ.ui.text('Loaded on turn ' .. civ.getTurn()) end)
        civ.scen.onTurn(function(turn)
          state.turns = state.turns + 1
          state.seen[turn] = math.random(1000000)
          civ.getTribe(1).money = 100 * turn + math.random(50)
          civ.getUnitType(1).cost = 3 + turn % 2
          civ.ui.text('Turn ' .. turn .. ' of ' .. civ.getTribe(1).name)
          if turn == 4 then civ.createUnit(civ.getUnitType(1), civ.getTribe(1), civ.getTile(6, 2, 0)).homeCity = nil end
        end)";

    fn game_rules() -> Rules {
        tot_kit::parse_rules(concat!(
            include_str!("../../engine/tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../../engine/tests/fixtures/builtin-settings.txt")
        ))
    }

    fn save() -> Vec<u8> {
        let mut bytes = engine::tests_support::synthetic_save_bytes();
        bytes[660] = 0x50;
        bytes.extend([0; 1453 + 60 + 100]);
        bytes
    }

    fn events(script: Option<&str>) -> Option<EventEngine> {
        let mut files = ScriptFiles::default();
        if let Some(script) = script {
            files.insert("events.lua", machine::bytes_of(script));
        }
        let scripts = Some(source(files));
        Some(EventEngine::new(Default::default()).with_scripts(scripts))
    }

    fn begin(script: Option<&str>, seed: u64) -> HumanSession {
        let events = events(script);
        let mut s = HumanSession::scenario(
            "d.scn",
            &save(),
            game_rules(),
            events,
            1,
            AiPolicy::BuiltIn1,
            seed,
        )
        .unwrap();
        s.ask_corrections().unwrap();
        send(&mut s, Command::OpeningEvents);
        s
    }

    fn send(s: &mut HumanSession, command: Command) {
        let (id, revision) = (s.next_request_id().unwrap(), s.view().revision);
        let request = Request {
            civ: 1,
            revision,
            id,
            command,
        };
        s.submit(request).unwrap();
    }

    /// Answers what the game itself asks.
    fn settle(s: &mut HumanSession) {
        while let Some(decision) = s.view().decision {
            let command = match decision {
                Decision::Research { id, available, .. } => Command::Research {
                    decision: id,
                    advance: available[0],
                },
                Decision::Government { id, eligible } => Command::Government {
                    decision: id,
                    government: eligible[0],
                },
                Decision::Rates { id, opening, .. } => Command::ReviewRates {
                    decision: id,
                    science: opening[2],
                    tax: opening[0],
                },
                other => panic!("{other:?}"),
            };
            send(s, command);
        }
    }

    fn end_turn(s: &mut HumanSession) {
        settle(s);
        send(s, Command::EndTurn);
        for _ in 0..50 {
            s.advance(256);
        }
    }

    fn again(text: &str, script: Option<&str>) -> Result<HumanSession, String> {
        HumanSession::restore_with(game_rules(), "d", text, Some((&save(), events(script))))
    }

    /// What a scenario does when it begins comes once and in the original's order, whoever the player is: loaded, the scripts'
    /// turn, the turn's events, and then the player's own turn, with nobody's before it. The next round is whole.
    #[test]
    fn the_opening_comes_once_before_the_players_turn() {
        let script = "
            local function say(what, turn, tribe) civ.ui.text(what .. ' ' .. turn .. (tribe and ' ' .. tribe.id or '')) end
            civ.scen.onScenarioLoaded(function() say('script loaded', civ.getTurn()) end)
            civ.scen.onTurn(function(turn)
              say('script turn', turn)
              if turn == 1 then civ.createUnit(civ.getUnitType(1), civ.getTribe(2), civ.getTile(6, 2, 0)) end
            end)
            civ.scen.onTribeTurnBegin(function(turn, tribe) say('begins', turn, tribe) end)
            civ.scen.onTribeTurnEnd(function(turn, tribe) say('ends', turn, tribe) end)";
        let file = "@IF\nSCENARIOLOADED\n@THEN\nTEXT\nevent loaded\nENDTEXT\n@ENDIF\n\
            @IF\nTURN\nturn=1\n@THEN\nTEXT\nevent turn 1\nENDTEXT\n@ENDIF\n\
            @IF\nTURN\nturn=1\n@THEN\nDELAY\ndelay=1\nTEXT\nput off\nENDTEXT\nCHANGEMONEY\nreceiver=Anybody\namount=1\n@ENDIF\n\
            @IF\nTURN\nturn=1\n@THEN\nDELAY\ndelay=2\nTEXT\nput off longer\nENDTEXT\n@ENDIF\n\
            @IF\nTURN\nturn=2\n@THEN\nTEXT\nevent turn 2\nENDTEXT\n@ENDIF\n";
        for person in [1, 2] {
            let mut files = ScriptFiles::default();
            files.insert("events.lua", machine::bytes_of(script));
            let events = EventEngine::new(tot_kit::parse_events(file).unwrap());
            let events = Some(events.with_scripts(Some(source(files))));
            let policy = AiPolicy::BuiltIn1;
            let start =
                HumanSession::scenario("d.scn", &save(), game_rules(), events, person, policy, 3);
            let mut s = start.unwrap();
            let order = |s: &mut HumanSession, command: Command| {
                let (id, revision) = (s.next_request_id().unwrap(), s.view().revision);
                let request = Request {
                    civ: person,
                    revision,
                    id,
                    command,
                };
                s.submit(request).unwrap();
            };
            let units = s.view().units.len();
            s.ask_corrections().unwrap();
            order(&mut s, Command::OpeningEvents);
            while s.phase() == Phase::Opponents {
                s.advance(1);
            }
            let own = usize::from(person == 2);
            assert_eq!(s.view().units.len(), units + own);
            let all = |s: &HumanSession| s.view().event_texts.clone();
            let first = [
                "event loaded".into(),
                "script loaded 1".into(),
                "script turn 1".into(),
                "event turn 1".into(),
                format!("begins 1 {person}"),
            ];
            assert_eq!(all(&s), first);
            while let Some(decision) = s.view().decision {
                let Decision::Research { id, available, .. } = decision else {
                    panic!("{decision:?}");
                };
                order(
                    &mut s,
                    Command::Research {
                        decision: id,
                        advance: available[0],
                    },
                );
            }
            // The view keeps the latest ones only, and says how many there have been.
            let mut news = all(&s);
            let mut told = s.view().event_serial;
            order(&mut s, Command::EndTurn);
            loop {
                let v = s.view();
                let fresh = (v.event_serial - told) as usize;
                news.extend_from_slice(&v.event_texts[v.event_texts.len() - fresh..]);
                told = v.event_serial;
                if v.phase != Phase::Opponents {
                    break;
                }
                s.advance(1);
            }
            let count = |text: &str| news.iter().filter(|t| *t == text).count();
            let once = [
                "event loaded",
                "script loaded 1",
                "script turn 1",
                "event turn 1",
                "script turn 2",
            ];
            assert_eq!(once.map(count), [1; 5], "{news:?}");
            // Civ 2 has its turn after civ 1 in the first round, and civ 1 none after civ 2.
            let begun = [
                count("begins 1 1"),
                count("begins 1 2"),
                count("begins 2 1"),
            ];
            assert_eq!(begun, [usize::from(person == 1), 1, 1], "{news:?}");
            assert_eq!(count("script loaded 2"), 0);
            assert_eq!(count("put off longer"), 0, "counted once a turn");
            // What was put off comes before onTurn, and TURN after it (`TOTPP.dll`, `0x47452a`).
            let place = |text: &str| news.iter().position(|t| t == text);
            let order = ["put off", "script turn 2", "event turn 2"].map(place);
            assert!(order[0].is_some() && order.is_sorted(), "{news:?}");
        }
    }

    /// A second machine with the same scripts chooses the music on a copy of the board. It draws, counts, kills and pays, and the
    /// game with its own scripts, which draw from the same functions, ends each turn as its twin that was never asked.
    #[test]
    fn the_choice_of_music_leaves_no_trace_in_the_game() {
        let script = "local n = 0
            civ.scen.onTurn(function (turn)
                n = n + 1
                civ.getTribe(1).money = 100 + math.random(1000) + n
            end)
            civ.scen.onSelectMusic(function (track)
                n = n + 100
                math.randomseed(track)
                civ.getTribe(1).money = math.random(7)
                for u in civ.iterateUnits() do civ.deleteUnit(u) end
                civ.playSound('no.wav')
                civ.ui.text('no')
                civ.playMusic('Piece ' .. n .. '.mp3')
                return track
            end)";
        let mut files = ScriptFiles::default();
        files.insert("events.lua", script.as_bytes().to_vec());
        let aside = LuaHost::new(files.into(), 5);
        let (mut asked, mut twin) = (begin(Some(script), 9), begin(Some(script), 9));
        aside.set_rules(asked.rules_in_force());
        asked.ask_aside(&aside, Hook::Start);
        for turn in 1..=4 {
            let before = asked.view();
            let answer = asked.ask_aside(&aside, Hook::SelectMusic(7));
            drop(answer);
            let wanted = engine::events::Music::File(format!("Piece {}.mp3", turn * 100));
            let news = aside.news();
            assert!(news.contains(&ScriptNews::Music(wanted)), "{news:?}");
            assert_eq!(asked.view(), before);
            end_turn(&mut asked);
            end_turn(&mut twin);
            assert_eq!(asked.checkpoint("d"), twin.checkpoint("d"));
            assert_eq!(asked.scenario_sounds().0, 0);
            assert_eq!(asked.scenario_music(), None);
        }
        assert!(
            asked.view().observation.treasury > 100,
            "the game's own scripts draw"
        );
    }

    /// `civ.playMusic` in the game itself, by number and by name.
    #[test]
    fn a_script_asks_for_a_piece() {
        use engine::events::Music;
        let script = "civ.scen.onTurn(function (turn)
                if turn % 2 == 0 then civ.playMusic(3) else civ.playMusic('My Song.mp3') end
                civ.playSound('Horn.wav')
            end)";
        let mut s = begin(Some(script), 9);
        let (first, _) = s.scenario_music().unwrap();
        for _ in 0..2 {
            end_turn(&mut s);
            let turn = s.view().observation.turn;
            let wanted = if turn % 2 == 0 {
                Music::Track(3)
            } else {
                Music::File("My Song.mp3".into())
            };
            assert_eq!(s.scenario_music().unwrap().1, &wanted);
        }
        assert_eq!(s.scenario_music().unwrap().0, first + 2);
        assert_eq!(s.scenario_sounds().1.last().unwrap(), "Horn.wav");
    }

    /// Played, saved, loaded and played on is the same as played at one go; another seed is another game.
    #[test]
    fn a_saved_game_goes_on_with_its_scripts() {
        let mut s = begin(Some(SCRIPT), 9);
        let texts = s.view().event_texts;
        assert_eq!(texts, ["Loaded on turn 1", "Turn 1 of Testers"]);
        for _ in 0..4 {
            end_turn(&mut s);
        }
        let units = s
            .view()
            .observation
            .units
            .iter()
            .filter(|u| u.owner == 1)
            .count();
        assert_eq!((s.view().observation.turn, units), (5, 2));
        assert!(
            (500..=550).contains(&s.view().observation.treasury),
            "{}",
            s.view().observation.treasury
        );
        let text = s.checkpoint("d");
        let marks = text.lines().rev().nth(1).unwrap();
        assert!(
            marks.starts_with("scripts ") && marks.contains(" rules "),
            "{marks}"
        );
        assert_eq!(s.checkpoint("d"), text, "to save is no event");
        let mut loaded = again(&text, Some(SCRIPT)).unwrap();
        assert_eq!(loaded.checkpoint("d"), text);
        end_turn(&mut s);
        end_turn(&mut loaded);
        assert_eq!(s.checkpoint("d"), loaded.checkpoint("d"));
        assert!(s.view().event_texts.contains(&"Turn 6 of Testers".into()));
        // Every part of the state is in the marks.
        for (from, to) in [
            ("math.random(1000000)", "math.random(2000000)"),
            ("3 + turn % 2", "4 + turn % 2"),
        ] {
            assert!(SCRIPT.contains(from));
            let other = again(&text, Some(&SCRIPT.replace(from, to)));
            if from.starts_with("math") {
                // The scripts' own memory alone: the game goes on, and says so.
                let texts = other.unwrap().view().event_texts;
                assert!(texts.last().unwrap().contains("remember"), "{texts:?}");
            } else {
                assert!(other.is_err(), "{from}");
            }
        }
        assert!(!loaded
            .view()
            .event_texts
            .iter()
            .any(|t| t.contains("remember")));
        assert!(again(&text, None).is_err());
        let mut other = begin(Some(SCRIPT), 10);
        (0..4).for_each(|_| end_turn(&mut other));
        assert_ne!(other.checkpoint("d").lines().rev().nth(1), Some(marks));
    }

    /// The same scenario without scripts, or by a game that did not ask for them, is what it was.
    #[test]
    fn a_game_without_scripts_knows_nothing_of_them() {
        let play = |events, ask: bool| {
            let mut s = HumanSession::scenario(
                "d.scn",
                &save(),
                game_rules(),
                events,
                1,
                AiPolicy::BuiltIn1,
                9,
            )
            .unwrap();
            if ask {
                s.ask_corrections().unwrap();
            }
            (0..3).for_each(|_| end_turn(&mut s));
            s.checkpoint("d")
        };
        let without = play(events(None), false);
        let others = without.replacen("\nadvance", "\ninput 1 0 1 corrections 1059\nadvance", 1);
        assert!(others != without && !engine::scripts::asked_for(&others));
        assert!(!without.contains("scripts "));
        assert_eq!(
            play(events(Some(SCRIPT)), false),
            without,
            "scripts that nobody asked for"
        );
        assert!(again(&without, Some(SCRIPT)).is_ok_and(|s| s.checkpoint("d") == without));
        assert!(!engine::scripts::asked_for(&without));
        let with = play(events(Some(SCRIPT)), true);
        assert!(engine::scripts::asked_for(&with) && with.contains("\nscripts "));
    }

    /// Each civ's turn begins, has its cities worked, moves its units and ends, civ after civ, and so with the barbarians
    /// first; the round the scenario begins on works no city.
    #[test]
    fn a_round_has_the_order_of_the_original() {
        let script = "
            local log, box, town = {}, nil, nil
            civ.scen.onScenarioLoaded(function() town = civ.createCity(civ.getTribe(1), civ.getTile(2, 2, 0)) end)
            local function note(what, turn, tribe) log[#log + 1] = what .. turn .. '.' .. tribe.id end
            civ.scen.onTurn(function(turn) log[#log + 1] = 'turn' .. turn end)
            civ.scen.onTribeTurnBegin(function(turn, tribe)
              note('begin', turn, tribe)
              if tribe.id == 1 then box = town.shields end
            end)
            civ.scen.onCityProcessingComplete(function(turn, tribe)
              note('cities', turn, tribe)
              if tribe.id == 1 then log[#log + 1] = tostring(box ~= town.shields) end
            end)
            civ.scen.onTribeTurnEnd(function(turn, tribe) note('end', turn, tribe) assert(civ.getCurrentTribe() == tribe) end)
            civ.scen.onSave(function() return table.concat(log, ' ') end)
            civ.scen.onKeyPress(function() end)";
        let script = format!("{script}\nlocal save = nil civ.scen.onTurn(function(turn) log[#log + 1] = 'turn' .. turn if turn == 3 then civ.ui.text(table.concat(log, ' ')) end end)");
        let mut s = begin(Some(&script), 9);
        end_turn(&mut s);
        end_turn(&mut s);
        let texts = s.view().event_texts;
        assert_eq!(
            texts,
            ["turn1 begin1.1 cities1.1 false end1.1 begin1.2 cities1.2 end1.2 \
              turn2 begin2.0 cities2.0 end2.0 begin2.1 cities2.1 true end2.1 begin2.2 cities2.2 end2.2 turn3"]
        );
        let text = s.checkpoint("d");
        assert_eq!(again(&text, Some(&script)).unwrap().checkpoint("d"), text);
    }

    /// What a script lets cities build is what the person is offered and what the computer builds.
    #[test]
    fn scripts_decide_what_is_built() {
        let script = "
            civ.scen.onScenarioLoaded(function()
              for i = 1, 2 do civ.createCity(civ.getTribe(i), civ.getTile(4 * i - 2, 2, 0)) end
            end)
            -- Unit 5 becomes a defender in the second turn, and the computer has to hear of it.
            civ.scen.onTurn(function(turn) if turn == 2 then civ.getUnitType(5).role = 1 end end)
            civ.scen.onCanBuild(function(default, city, item) return item == civ.getUnitType(5) or item == civ.getImprovement(3) end)";
        for policy in [AiPolicy::AiV1, AiPolicy::BuiltIn1] {
            let events = events(Some(script));
            let mut s =
                HumanSession::scenario("d.scn", &save(), game_rules(), events, 1, policy, 9)
                    .unwrap();
            s.ask_corrections().unwrap();
            assert_eq!(s.view().production_choices[0].1, [-3, 5]);
            send(&mut s, Command::OpeningEvents);
            (0..3).for_each(|_| end_turn(&mut s));
            let log = s.order_log().to_string();
            let built: Vec<&str> = log.lines().filter(|l| l.contains(" C 2 prod ")).collect();
            assert!(!built.is_empty(), "{policy:?} {log}");
            for line in built {
                let item = line.split(' ').nth(6).unwrap();
                assert!(
                    ["5", "-3"].contains(&item) && line.ends_with("= prod-set"),
                    "{policy:?} {line}"
                );
            }
        }
    }

    /// ToTPP's limit is where the byte of a city's item ends. More are refused with a sentence, and a game without the
    /// scripts goes on.
    #[test]
    fn more_unit_types_than_there_are_numbers_are_refused() {
        let with = |types: usize| {
            let text = concat!(
                include_str!("../../engine/tests/fixtures/campaign-rules.txt"),
                "\n",
                include_str!("../../engine/tests/fixtures/builtin-settings.txt")
            );
            let more = types - game_rules().unit_types();
            let row = "Far, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000\n";
            let (units, rest) = text.split_once("\n@IMPROVE").unwrap();
            let text = format!("{}\n{}\n@IMPROVE{rest}", units.trim_end(), row.repeat(more));
            let rules = tot_kit::parse_rules(&text);
            assert_eq!(rules.unit_types(), types);
            let events = events(Some(""));
            let policy = AiPolicy::BuiltIn1;
            let s = HumanSession::scenario("d.scn", &save(), rules, events, 1, policy, 9);
            let mut s = s.unwrap();
            let asked = s.ask_corrections();
            (asked, s.phase())
        };
        assert!(with(189).0.is_ok());
        let (refused, phase) = with(190);
        assert!(refused.unwrap_err().contains("more than 189 types"));
        assert_eq!(phase, engine::human::Phase::Human);
    }

    /// What is asked for a person's eyes leaves the game as it is: one that is looked at often, one never, and the save.
    #[test]
    fn looks_do_not_change_the_game() {
        let script = "
            local n, state = 0, {}
            civ.scen.onScenarioLoaded(function()
              for i = 1, 2 do civ.createCity(civ.getTribe(i), civ.getTile(4 * i - 2, 2, 0)) end
            end)
            civ.scen.onSave(function() return tostring(n) end)
            civ.scen.onCanBuild(function(default, city, item) n = n + 1 return default(city, item) end)
            civ.scen.onCalculateCityYield(function(city) if civ.getTribe(1).money > 40 then error('rich') end return 1, 1, 0, 0, 0 end)";
        let play = |looks: usize| {
            let mut s = begin(Some(script), 3);
            for _ in 0..3 {
                for _ in 0..looks {
                    s.view();
                    let city = s.view().observation.cities[0].index;
                    let _ = s.preview_production(engine::human::Entity { slot: city, id: 1 }, 1);
                }
                end_turn(&mut s);
            }
            s
        };
        let (never, often) = (play(0), play(60));
        assert_eq!(never.order_log(), often.order_log());
        let text = often.checkpoint("d");
        assert!(again(&text, Some(script)).is_ok());
    }

    /// A hook stops where it asks the person something, goes on with the answer, and may ask again. The saved game has it all.
    #[test]
    fn a_script_asks_the_person() {
        let script = "
            local function ask(title, ...)
              local d = civ.ui.createDialog()
              d.title = title d:addText('What now?')
              for i, option in ipairs {...} do d:addOption(option, 10 * i) end
              d:addCheckbox('Tick', 1, true) d:addCheckbox('Tock', 2)
              local got = d:show()
              return got .. tostring(d:getCheckboxState(1)) .. tostring(d:getCheckboxState(2))
            end
            civ.scen.onTurn(function(turn)
              if turn ~= 2 then return end
              local first = ask('One', 'a', 'b')
              civ.getTribe(1).money = civ.getTribe(1).money + 1000
              civ.ui.text(first .. ' ' .. ask('Two', 'a', 'b', 'c') .. ' ' .. civ.getTurn())
            end)
            civ.scen.onTribeTurnBegin(function(turn, tribe)
              if turn == 2 and tribe.id == 2 then civ.ui.text(ask('Three') .. civ.getCurrentTribe().id) end
            end)
            -- What the game waits for cannot wait: the first answer.
            civ.scen.onCanBuild(function(default, city, item) return ask('No', 'a', 'b') == '10truefalse' end)
            civ.scen.onKeyPress(function(key)
              civ.ui.text(key .. ' ' .. tostring(civ.getActiveUnit() and civ.getActiveUnit().id))
              coroutine.wrap(function() civ.ui.text('within ' .. ask('Inner', 'a', 'b')) end)()
              if key == 75 then civ.ui.text(ask('Key', 'yes', 'no')) end
              if key == 76 then coroutine.yield(1) end
            end)";
        let mut s = begin(Some(script), 3);
        let id = s.next_request_id().unwrap();
        let revision = s.view().revision;
        s.submit(Request {
            civ: 1,
            revision,
            id,
            command: Command::EndTurn,
        })
        .unwrap();
        let asked = |s: &mut HumanSession| {
            for _ in 0..200 {
                s.advance(1);
            }
            match s.view().decision {
                Some(Decision::Script { id, question }) => (id, question),
                other => panic!("{other:?}"),
            }
        };
        let (decision, question) = asked(&mut s);
        assert_eq!(
            (question.title.as_str(), &question.text[..]),
            ("One", &["What now?".into()][..])
        );
        assert_eq!(question.options, ["a", "b"]);
        assert_eq!(
            question.boxes,
            [("Tick".to_string(), true), ("Tock".to_string(), false)]
        );
        assert_eq!(question.first_answer(), (0, 1));
        let answer = |option, boxes| Command::AnswerScript {
            decision,
            option,
            boxes,
        };
        let refused = |s: &mut HumanSession, command| {
            let id = s.next_request_id().unwrap();
            let revision = s.view().revision;
            assert!(s
                .submit(Request {
                    civ: 1,
                    revision,
                    id,
                    command
                })
                .is_err());
        };
        refused(&mut s, Command::EndTurn);
        refused(&mut s, answer(2, 0));
        refused(
            &mut s,
            Command::AnswerScript {
                decision: decision + 1,
                option: 0,
                boxes: 0,
            },
        );
        let money = s.view().observation.treasury;
        send(&mut s, answer(1, 2));
        // The hook has gone on up to its next question, and the turn it stands in goes on after that.
        assert_eq!(s.view().observation.treasury, money + 1000);
        let (decision, question) = asked(&mut s);
        assert_eq!(
            (question.title.as_str(), question.options.len()),
            ("Two", 3)
        );
        let halfway = s.checkpoint("d");
        assert_eq!(
            again(&halfway, Some(script)).unwrap().checkpoint("d"),
            halfway
        );
        send(
            &mut s,
            Command::AnswerScript {
                decision,
                option: 2,
                boxes: 1,
            },
        );
        assert!(s
            .view()
            .event_texts
            .contains(&"20falsetrue 30truefalse 2".into()));
        if let Some(Decision::Research { id, available, .. }) = s.view().decision {
            let advance = available[0];
            send(
                &mut s,
                Command::Research {
                    decision: id,
                    advance,
                },
            );
        }
        let key = |code, unit| Command::PressKey { code, unit };
        send(&mut s, key(65, None));
        assert!(s.view().event_texts.ends_with(&[
            "65 nil".into(),
            "Inner\nWhat now?\na".into(),
            "within 10truefalse".into()
        ]));
        let unit = s.view().units[0];
        send(&mut s, key(75, Some(unit)));
        let (decision, question) = asked(&mut s);
        assert_eq!(question.title, "Key");
        assert!(s.view().event_texts.contains(&format!("75 {}", unit.slot)));
        send(
            &mut s,
            Command::AnswerScript {
                decision,
                option: 1,
                boxes: 0,
            },
        );
        assert_eq!(s.view().event_texts.last().unwrap(), "20falsefalse");
        send(&mut s, key(76, None));
        let failure = s.view().event_texts.last().unwrap().clone();
        assert!(
            failure.contains("attempt to yield from outside a coroutine"),
            "{failure}"
        );
        send(&mut s, Command::EndTurn);
        let (decision, question) = asked(&mut s);
        assert_eq!(
            (question.title.as_str(), question.options.len()),
            ("Three", 0)
        );
        send(
            &mut s,
            Command::AnswerScript {
                decision,
                option: 0,
                boxes: 3,
            },
        );
        assert!(
            s.view().event_texts.contains(&"0truetrue2".into()),
            "{:?}",
            s.view().event_texts
        );
        let text = s.checkpoint("d");
        assert_eq!(again(&text, Some(script)).unwrap().checkpoint("d"), text);
        // Without a function for them keys do nothing.
        let mut s = begin(Some(""), 3);
        refused(&mut s, key(65, None));
    }

    /// The unit that acted last in a turn is told of anew in the next, and what the city pass at the start of the person's
    /// turn has made is among that turn's notices.
    #[test]
    fn a_new_turn_begins_anew() {
        let script = "
            civ.scen.onScenarioLoaded(function()
              local city = civ.createCity(civ.getTribe(1), civ.getTile(2, 2, 0))
              city.currentProduction, city.shields = civ.getUnitType(2), 500
              for unit in civ.iterateUnits() do civ.deleteUnit(unit) end
              civ.createUnit(civ.getUnitType(2), civ.getTribe(1), city.location)
            end)
            civ.scen.onActivateUnit(function(unit) civ.ui.text('acts ' .. unit.id) end)";
        let mut s = begin(Some(script), 3);
        let mut told = 0;
        for turn in 1..4 {
            let v = s.view();
            let made =
                |n: &engine::human::Notice| matches!(n, engine::human::Notice::Production(..));
            // The shields that are left over are lost with a unit, so there is one.
            assert_eq!(
                v.notices.iter().any(made),
                turn == 2,
                "{turn} {:?}",
                v.notices
            );
            settle(&mut s);
            let unit = v.units[0];
            send(&mut s, Command::Skip { unit });
            let acts = |t: &&String| **t == format!("acts {}", unit.slot);
            told += s.view().event_texts.iter().filter(acts).count();
            end_turn(&mut s);
        }
        assert_eq!(told, 3);
    }

    /// The computer player that buys what it needs learns of changed rules too, and orders nothing over and over that a
    /// script does not let a city build.
    #[test]
    fn scripts_and_the_second_player() {
        let script = "
            civ.scen.onScenarioLoaded(function()
              for i = 1, 2 do
                civ.createCity(civ.getTribe(i), civ.getTile(4 * i - 2, 2, 0))
                civ.getTribe(i).money = 5000
              end
              civ.getUnitType(5).role = 1
            end)
            civ.scen.onCanBuild(function(default, city, item) return item == civ.getUnitType(5) end)";
        let save = save();
        let input = engine::human::ScenarioInput {
            path: "d.scn",
            snapshot: &save,
            rules: game_rules(),
            events: events(Some(script)),
        };
        let bots = engine::lineup::LineUp::parse("builtin-2").unwrap();
        let mut s = HumanSession::watch_scenario(input, 1, bots, 9).unwrap();
        while s.view().observation.turn < 6 && s.watch_step().is_some() {}
        let log = s.order_log().to_string();
        let prod = log.lines().filter(|l| l.contains(" prod "));
        let (good, bad): (Vec<&str>, Vec<&str>) = prod.partition(|l| l.ends_with("= prod-set"));
        assert!(!good.is_empty(), "{log}");
        assert!(
            good.iter().all(|l| l.split(' ').nth(6) == Some("5")),
            "{good:?}"
        );
        assert!(bad.len() <= 20, "{} {bad:?}", bad.len());
    }

    /// Where only the clock could end a script the game ends too: no order, no step, and the sentence is told.
    #[test]
    fn a_game_does_not_outlive_its_clock() {
        fn soon(files: ScriptFiles) -> ScriptSource {
            ScriptSource {
                files: files.into(),
                start: |files, seed| {
                    let host = LuaHost::new(files, seed);
                    host.shared.allow_ms(1000);
                    std::sync::Arc::new(host)
                },
            }
        }
        let endless = "
            local a = string.rep('a', 1 << 24)
            civ.scen.onTurn(function(turn) while turn == 3 do local x = a .. 'b' end end)
            civ.scen.onKeyPress(function(key) while key == 49 do local x = a .. 'b' end end)";
        let events = || {
            let mut files = ScriptFiles::default();
            files.insert("events.lua", machine::bytes_of(endless));
            Some(EventEngine::new(Default::default()).with_scripts(Some(soon(files))))
        };
        let input = engine::human::ScenarioInput {
            path: "d.scn",
            snapshot: &save(),
            rules: game_rules(),
            events: events(),
        };
        let bots = engine::lineup::LineUp::parse("builtin-1").unwrap();
        let mut s = HumanSession::watch_scenario(input, 1, bots, 9).unwrap();
        for _ in 0..10_000 {
            if s.advance(1) == 0 {
                break;
            }
        }
        assert_eq!(s.view().phase, engine::human::Phase::GameOver);
        assert_eq!(s.gave_up(), Some(machine::GAVE_UP));
        assert_eq!(s.view().observation.turn, 3);
        assert_eq!(s.view().event_texts.last().unwrap(), machine::GAVE_UP);
        assert!(s.watch_step().is_none());

        let policy = AiPolicy::BuiltIn1;
        let begun = HumanSession::scenario("d.scn", &save(), game_rules(), events(), 1, policy, 9);
        let mut s = begun.unwrap();
        s.ask_corrections().unwrap();
        send(&mut s, Command::OpeningEvents);
        settle(&mut s);
        send(
            &mut s,
            Command::PressKey {
                code: 50,
                unit: None,
            },
        );
        assert_eq!(s.gave_up(), None);
        let saved = s.checkpoint("d");
        for code in [49, 50] {
            let request = Request {
                civ: 1,
                revision: s.view().revision,
                id: s.next_request_id().unwrap(),
                command: Command::PressKey { code, unit: None },
            };
            assert_eq!(s.submit(request).unwrap_err(), machine::GAVE_UP);
            assert_eq!(s.view().phase, engine::human::Phase::GameOver);
            assert_eq!(s.view().event_texts.last().unwrap(), machine::GAVE_UP);
        }
        // The last save before it loads, and goes on.
        let scenario = Some((&save()[..], events()));
        let mut s = HumanSession::restore_with(game_rules(), "d", &saved, scenario).unwrap();
        assert_eq!((s.gave_up(), s.checkpoint("d")), (None, saved));
        send(
            &mut s,
            Command::PressKey {
                code: 50,
                unit: None,
            },
        );
    }

    /// The unit a person has in hand is told at once and once: not again at its order, nor where a script has chosen it.
    #[test]
    fn scripts_hear_of_the_unit_in_hand() {
        let script = "
            local mine = {}
            civ.scen.onScenarioLoaded(function()
              for x = 4, 6, 2 do mine[#mine + 1] = civ.createUnit(civ.getUnitType(2), civ.getTribe(1), civ.getTile(x, 2, 0)) end
            end)
            civ.scen.onActivateUnit(function(unit, source)
              if unit.owner.id ~= 1 then return end
              assert(civ.getActiveUnit() == unit and civ.getCurrentTribe().id == 1)
              civ.ui.text(unit.id .. ' ' .. tostring(source))
              if source and unit == mine[1] then mine[2]:activate() end
            end)
            civ.scen.onKeyPress(function(key) mine[key]:activate() end)";
        let mut s = begin(Some(script), 9);
        settle(&mut s);
        assert!(s.scripts_hear_units());
        let mut mine = s.view().units.clone();
        let mine = mine.split_off(mine.len() - 3);
        let mut heard = s.view().event_serial;
        let mut told = |s: &HumanSession| {
            let v = s.view();
            let new = (v.event_serial - heard) as usize;
            heard = v.event_serial;
            v.event_texts[v.event_texts.len() - new.min(v.event_texts.len())..].join(", ")
        };
        let line = |unit: Entity, chosen: bool| format!("{} {chosen}", unit.slot);
        let pick = |unit, chosen| Command::PickUnit { unit, chosen };
        send(&mut s, pick(mine[0], false));
        assert_eq!(told(&s), line(mine[0], false));
        send(&mut s, pick(mine[0], true));
        send(&mut s, Command::Skip { unit: mine[0] });
        assert_eq!(told(&s), "", "it is still the same");
        // The script takes another unit instead, and hears nothing of that.
        send(&mut s, pick(mine[1], true));
        assert_eq!(told(&s), line(mine[1], true));
        assert_eq!(s.unit_of_scripts(), Some(mine[2]));
        send(&mut s, Command::Skip { unit: mine[2] });
        assert_eq!(told(&s), "");
        send(
            &mut s,
            Command::PressKey {
                code: 1,
                unit: Some(mine[2]),
            },
        );
        send(&mut s, Command::Skip { unit: mine[1] });
        assert_eq!(told(&s), "");
        end_turn(&mut s);
        settle(&mut s);
        told(&s);
        send(&mut s, pick(mine[1], false));
        assert_eq!(told(&s), line(mine[1], false), "each turn anew");
        let request = Request {
            civ: 1,
            revision: s.view().revision,
            id: s.next_request_id().unwrap(),
            command: pick(
                Entity {
                    slot: mine[0].slot,
                    id: 9999,
                },
                false,
            ),
        };
        assert!(s.submit(request).is_err());
        let saved = s.checkpoint("d");
        assert_eq!(again(&saved, Some(script)).unwrap().checkpoint("d"), saved);
        assert!(!begin(Some("civ.scen.onTurn(function() end)"), 9).scripts_hear_units());
    }

    /// Whom the scripts let no one talk to is offered no talks, and to look for it leaves no trace.
    #[test]
    fn scripts_forbid_talks() {
        let offered = |script: &str| {
            let mut bytes = engine::tests_support::synthetic_peace_save(50);
            bytes[660] = 0x50;
            bytes.extend([0; 1453 + 60 + 100]);
            let events = events(Some(script));
            let policy = AiPolicy::BuiltIn1;
            let mut s = HumanSession::scenario("p.scn", &bytes, game_rules(), events, 1, policy, 9);
            let s = s.as_mut().unwrap();
            s.ask_corrections().unwrap();
            let contacts = s.view().contacts;
            assert_eq!(s.checkpoint("d"), s.checkpoint("d"));
            contacts.iter().filter(|c| c.peace_talks_available).count()
        };
        let ban = "civ.scen.onNegotiation(function(talker, listener) return not (talker.isHuman and listener.id == 2) end)";
        assert_eq!((offered(""), offered(ban)), (1, 0));
        assert_eq!(
            offered("civ.scen.onNegotiation(function() return true end)"),
            1
        );
    }

    /// The end of the game by a script is the end by an event; a script that fails at the start leaves a game that plays.
    #[test]
    fn a_script_ends_the_game_or_fails() {
        let mut s = begin(
            Some("civ.scen.onTurn(function(turn) if turn == 2 then civ.endGame(true) end end)"),
            1,
        );
        end_turn(&mut s);
        assert!(s.view().game_over.is_some());
        let mut s = begin(Some("this is not Lua"), 1);
        assert!(s.view().event_texts[0]
            .starts_with("A script of this scenario failed (at the start): events.lua:1:"));
        end_turn(&mut s);
        assert_eq!(s.view().observation.turn, 2);
        let text = s.checkpoint("d");
        assert_eq!(
            again(&text, Some("this is not Lua"))
                .unwrap()
                .checkpoint("d"),
            text
        );
    }

    /// A script hears of each unit before its order, once, and of each end of the game, which it can call off.
    #[test]
    fn scripts_hear_who_acts_and_that_it_ends() {
        let script = "
            local told, ended = {}, {}
            civ.scen.onScenarioLoaded(function()
              for x = 4, 8, 2 do civ.createUnit(civ.getUnitType(2), civ.getTribe(2), civ.getTile(x, 2, 0)) end
            end)
            civ.scen.onActivateUnit(function(unit, source, repeats)
              assert(civ.getActiveUnit() == unit and unit.owner == civ.getCurrentTribe() and source == false)
              told[#told + 1] = unit.owner.id .. ':' .. unit.id .. (repeats and 'r' or '')
            end)
            civ.scen.onGameEnds(function(reason) ended[#ended + 1] = reason return civ.getTurn() > 3 end)
            civ.scen.onTurn(function(turn)
              civ.ui.text(table.concat(told, ' ') .. '|' .. table.concat(ended, ' '))
              told = {}
              if turn > 2 then civ.endGame(false) end
            end)";
        for policy in [AiPolicy::AiV1, AiPolicy::BuiltIn1] {
            let events = events(Some(script));
            let mut s =
                HumanSession::scenario("d.scn", &save(), game_rules(), events, 1, policy, 9)
                    .unwrap();
            s.ask_corrections().unwrap();
            send(&mut s, Command::OpeningEvents);
            let mut texts = Vec::new();
            for over in [false, false, true] {
                end_turn(&mut s);
                texts.push(s.view().event_texts.join(" "));
                assert_eq!(s.view().game_over.is_some(), over, "{texts:?}");
            }
            // Everyone the log has an order for was told, in that order, but no one twice in a row.
            let mut acted: Vec<String> = Vec::new();
            let log = s.order_log().to_string();
            for line in log.lines().filter(|l| l.starts_with("T 1 C 2 ")) {
                let words: Vec<&str> = line.split(' ').collect();
                if ["move", "skip", "fortify", "goto"].contains(&words[4]) {
                    acted.push(format!("2:{}", words[5]));
                }
            }
            acted.dedup();
            assert!(!acted.is_empty(), "{policy:?} {log}");
            assert_eq!(
                texts[0],
                format!("{}|", acted.join(" ")),
                "{policy:?} {log}"
            );
            assert!(
                texts[1].ends_with('|') && texts[2].ends_with("|6"),
                "{texts:?}"
            );
        }
    }
}

/// Each hook gets the objects its description names, and gives back what it says.
#[test]
fn hooks_get_their_objects() {
    let mut stage = Stage::new(
        "local function tell(...) civ.ui.text(table.concat({...}, ' ')) end
        civ.scen.onUnitKilled(function(loser, winner) tell(loser.id, loser.owner.id, winner.id, winner.type.name, loser.location.x) end)
        civ.scen.onCityTaken(function(city, defender) tell(city.name, city.owner.id, defender.id) end)
        civ.scen.onCityProduction(function(city, prod)
          tell(city.name, prod.name or prod.type.name, tostring(civ.isUnit(prod)), tostring(civ.isImprovement(prod)), tostring(civ.isWonder(prod)))
        end)
        civ.scen.onCityFounded(function(city) tell('new', city.name) return function() error 'not called' end end)
        civ.scen.onCityDestroyed(function(city) tell('gone', city.name) kept = city end)
        civ.scen.onBribeUnit(function(unit, previousOwner) tell(unit.owner.id, previousOwner.id) end)
        civ.scen.onNegotiation(function(talker, listener) if talker.id < 3 then return talker.id < listener.id end end)
        civ.scen.onSchism(function(tribe) return tribe.id == 1 end)
        civ.scen.onTurn(function() tell(kept.name, tostring(kept.location.city), civ.getCurrentTribe().id) end)",
    );
    let city = 0;
    for hook in [
        Hook::UnitKilled {
            loser: 1,
            winner: 0,
        },
        Hook::CityTaken { city, from: 2 },
        Hook::CityProduction {
            city,
            item: 1,
            unit: Some(1),
        },
        Hook::CityProduction {
            city,
            item: -2,
            unit: None,
        },
        Hook::CityFounded { city },
        Hook::CityDestroyed { city },
        Hook::BribeUnit { unit: 0, from: 2 },
    ] {
        assert_eq!(stage.tell(hook), Answer::None);
    }
    // Another may use the slot's record.
    (stage.world.cities[0].city_id, stage.world.cities[0].name) = (0, "Nobody".into());
    stage.host.turn_of(4);
    stage.tell(Hook::Turn(3));
    assert_eq!(
        stage.told(),
        [
            "1 2 0 Settlers 5",
            "Roma 1 2",
            "Roma Phalanx true false false",
            "Roma Barracks false true false",
            "new Roma",
            "gone Roma",
            "1 2",
            "Roma nil 4",
        ]
    );
    let mut talk = |talker, listener| stage.tell(Hook::Negotiation { talker, listener });
    let answers = [talk(1, 2), talk(2, 1), talk(3, 1)];
    // To say nothing is to say no.
    assert_eq!(
        answers,
        [Answer::Yes(true), Answer::Yes(false), Answer::Yes(false)]
    );
    let schism = [stage.tell(Hook::Schism(1)), stage.tell(Hook::Schism(2))];
    assert_eq!(schism, [Answer::Yes(true), Answer::Yes(false)]);
    // What a city may build: the script has the game's own answer at hand, and the last word.
    let script = "civ.scen.onCanBuild(function(default, city, item)
        assert(city.name == 'Roma' and city:canBuild(item) == default(city, item))
        if civ.isWonder(item) then return true end
        if item == civ.getImprovement(2) then return end
        return default(city, item) end)";
    let build = |script: &str| {
        let mut stage = Stage::new(script);
        stage.world.wonders[1] = -2;
        let host: Arc<LuaHost> = Arc::new(LuaHost::new(stage.host.shared.files.clone(), 1));
        host.set_rules(&rules());
        host.call(Board::Play(&mut stage.world), Hook::Start);
        stage.world.give_scripts(host.clone());
        let may = |item| stage.world.can_set_production(&rules(), 1, 0, item);
        let all = [0, 1, 2, -1, -2, -41].map(may);
        assert_eq!(host.news(), []);
        assert!(
            !stage.world.can_set_production(&rules(), 2, 0, 0),
            "another's city"
        );
        all
    };
    // Settlers, a Phalanx without Bronze Working, a Trireme, a Palace without Masonry, Barracks, a lost wonder.
    assert_eq!(build(""), [true, false, true, false, true, false]);
    assert_eq!(build(script), [true, false, true, false, false, true]);
    // Without a hook, and where it fails, all is allowed.
    let mut other = Stage::new("civ.scen.onSchism(function(tribe) return tribe.nothing.at end)");
    let hook = Hook::Negotiation {
        talker: 1,
        listener: 2,
    };
    assert_eq!(other.tell(hook), Answer::None);
    assert_eq!(other.tell(Hook::Schism(1)), Answer::None);
}

/// Battles that a script takes a hand in, fought by the engine.
mod battles {
    use super::*;

    /// Unit 0 of civ 1 at (6, 6) attacks unit 1 of civ 2 at (6, 8), ten hit points each and more to the attacker.
    fn field(script: &str, seed: u32) -> Stage {
        let mut stage = Stage::new(script);
        let w = &mut stage.world;
        w.game_flags |= 0x10;
        w.combat_rng = engine::combat::CrtRand::new(seed);
        for (i, (x, y, owner)) in [(6, 6, 1), (6, 8, 2)].into_iter().enumerate() {
            let u = &mut w.units[i];
            (u.x, u.y, u.owner, u.type_id) = (x, y, owner, 1);
            (u.moves_left, u.damage, u.veteran, u.orders) = (3, 0, false, 0xff);
        }
        stage
    }

    /// Fights it and says who lives.
    fn fight(stage: Stage) -> (Stage, [bool; 2]) {
        fight_by(&rules(), stage)
    }

    fn fight_by(rules: &Rules, stage: Stage) -> (Stage, [bool; 2]) {
        let Stage { host, mut world } = stage;
        let host = Arc::new(host);
        world.give_scripts(host.clone());
        let battle = world.attack(rules, 0, 6, 8).unwrap();
        let lives = [world.units[0].id != 0, world.units[1].id != 0];
        assert_eq!(battle.outcome.attacker_won, !lives[1]);
        world.give_scripts(Arc::new(LuaHost::new(Default::default(), 0)));
        let host = Arc::into_inner(host).expect("the world has let go of it");
        (Stage { host, world }, lives)
    }

    const TOLD: &str = "civ.scen.onUnitKilled(function(loser, winner) civ.ui.text('dead', loser.id, winner.id, loser.hitpoints) end)";

    /// The description's own example: five rounds, every other one the script's.
    #[test]
    fn a_script_fights_the_rounds_it_wants() {
        let script = "
            civ.scen.onInitiateCombat(function(attacker, defender, attackerDie, attackerPower, defenderDie, defenderPower, isSneakAttack)
              assert(attacker.id == 0 and defender.id == 1 and attackerPower == 1 and defenderPower == 1 and isSneakAttack == false)
              return coroutine.create(function()
                local round = 0
                while round < 5 and attacker.hitpoints >= 0 and defender.hitpoints >= 0 do
                  if round % 2 == 0 then
                    attacker.damage = attacker.damage + 2
                    assert(coroutine.yield(true, defender) == nil)
                  else
                    local result = coroutine.yield(false, attackerDie * 1000, attackerPower * 3)
                    assert(result.winner == attacker and result.attackerRoll > result.defenderRoll and result.reroll == false)
                    assert(result.attackerRoll < attackerDie * 1000 and result.defenderRoll < defenderDie)
                  end
                  round = round + 1
                end
                civ.ui.text(round, attacker.damage, defender.damage)
              end)
            end)";
        let (stage, lives) = fight(field(&format!("{script}\n{TOLD}"), 5));
        assert_eq!(
            (stage.told(), lives),
            (vec!["5\n6\n6".to_string()], [true, true])
        );
        assert_eq!(
            (stage.world.units[0].damage, stage.world.units[1].damage),
            (6, 6)
        );
        assert_eq!(
            stage.world.units[0].moves_left, 0,
            "the attack has cost its move"
        );
    }

    /// Nobody, one or both can be dead at the end; the defender is told of first.
    #[test]
    fn the_end_is_what_the_script_leaves() {
        let own = |a: i32, d: i32| {
            format!(
                "civ.scen.onInitiateCombat(function(attacker, defender)
                  return coroutine.create(function() attacker.damage, defender.damage = {a}, {d} coroutine.yield(true, attacker) end)
                end)\n{TOLD}"
            )
        };
        for (a, d, told, lives) in [
            (3, 4, vec![], [true, true]),
            (3, 10, vec!["dead\n1\n0\n0"], [true, false]),
            (12, 4, vec!["dead\n0\n1\n0"], [false, true]),
            (
                10,
                10,
                vec!["dead\n1\n0\n0", "dead\n0\n1\n0"],
                [false, false],
            ),
        ] {
            let (stage, left) = fight(field(&own(a, d), 5));
            assert_eq!(
                (stage.told(), left),
                (told.iter().map(|t| t.to_string()).collect(), lives),
                "{a} {d}"
            );
        }
        // What the script leaves out stays; a number that is none ends the battle with a sentence.
        for (yielded, dead) in [("false", 1), ("false, nil, 9", 1), ("false, 1.5", 0)] {
            let script = format!(
                "civ.scen.onInitiateCombat(function() return coroutine.create(function() while true do
                  local r = coroutine.yield({yielded}) if r.winner.hitpoints == 0 or civ.getUnit(0).hitpoints * civ.getUnit(1).hitpoints == 0 then return end
                end end) end)"
            );
            let (stage, lives) = fight(field(&script, 5));
            assert_eq!(
                lives.iter().filter(|l| !**l).count(),
                dead,
                "{yielded}: {:?}",
                stage.told()
            );
        }
        // One without an end is ended.
        let endless = "civ.scen.onInitiateCombat(function(a, d) return coroutine.create(function() while true do coroutine.yield(true, a) end end) end)";
        assert_eq!(fight(field(endless, 5)).1, [true, true]);
        // The script takes one away itself.
        let gone = "civ.scen.onInitiateCombat(function(a, d) civ.deleteUnit(d) end)";
        let mut stage = field(gone, 5);
        let host = Arc::new(LuaHost::new(stage.host.shared.files.clone(), 1));
        host.set_rules(&rules());
        host.call(Board::Play(&mut stage.world), Hook::Start);
        stage.world.give_scripts(host);
        assert!(stage.world.attack(&rules(), 0, 6, 8).is_none());
        assert_eq!(
            (stage.world.units[0].id != 0, stage.world.units[1].id),
            (true, 0)
        );
    }

    /// The older hook with the game's own function is the game's own battle, draw for draw; another answer ends it.
    #[test]
    fn the_games_own_function_is_the_games_battle() {
        let own = "civ.scen.onResolveCombat(function(default, defender, attacker)
            assert(defender.id == 1 and attacker.id == 0) return default(defender, attacker) end)";
        let coroutine = "civ.scen.onInitiateCombat(function(attacker, defender) return coroutine.create(function()
            while attacker.hitpoints > 0 and defender.hitpoints > 0 do coroutine.yield(false) end end) end)";
        let mut won = 0;
        let hurt = |script: &str, seed| {
            let mut stage = field(script, seed);
            stage.world.units[1].damage = 8;
            stage
        };
        for seed in 0..300 {
            let (plain, lives) = fight(hurt("", seed));
            won += usize::from(lives[0]);
            for script in [own, coroutine] {
                let (stage, same) = fight(hurt(script, seed));
                assert_eq!(stage.told(), Vec::<String>::new());
                assert_eq!(
                    (stage.world.checksum(), same),
                    (plain.world.checksum(), lives),
                    "{seed}"
                );
                assert_eq!(stage.world.combat_rng, plain.world.combat_rng);
            }
        }
        assert!((20..280).contains(&won), "{won}");
        // Barbarians at a city throw twice where they win the first throw. An even second throw is the attacker's in the
        // original and the defender's in ToTPP's own round, so most battles are the same and not all.
        let raid = |script: &str, seed| {
            let mut stage = hurt(script, seed);
            let w = &mut stage.world;
            w.units[0].owner = 0;
            w.units[1].damage = 9;
            (w.human_mask, w.difficulty) = (4, 5);
            (w.cities[0].x, w.cities[0].owner, w.city_counts[2]) = (6, 2, 3);
            let other = w.cities[0].clone();
            w.cities.push(other);
            (w.cities[1].x, w.cities[1].y, w.cities[1].city_id) = (2, 2, 2);
            stage
        };
        let (mut lost, mut same) = (0, 0);
        for seed in 0..100 {
            let (plain, lives) = fight(raid("", seed));
            lost += usize::from(!lives[1]);
            let (by_own, own_lives) = fight(raid(own, seed));
            let (by_rounds, lives) = fight(raid(coroutine, seed));
            assert_eq!(own_lives, lives);
            let ends = [&plain, &by_own, &by_rounds].map(|s| s.world.checksum());
            assert_eq!(ends[1], ends[2]);
            same += usize::from(ends[0] == ends[1]);
        }
        assert!((80..100).contains(&same), "{same}");
        assert!((1..100).contains(&lost), "{lost}");
        // Two that cannot hurt each other have no round, whatever the script says.
        let harmless = rules_of(&RULES.replace(
            "Phalanx,Bro,0,1.,0,1a,2d,1h,1f",
            "Phalanx,Bro,0,1.,0,1a,2d,1h,0f",
        ));
        let stage = field("civ.scen.onResolveCombat(function() return true end)", 5);
        let before = stage.world.combat_rng.clone();
        let (stage, lives) = fight_by(&harmless, stage);
        assert_eq!((stage.world.combat_rng, lives), (before, [true, true]));
        let (_, lives) = fight(field(
            "civ.scen.onResolveCombat(function() return false end)",
            1,
        ));
        assert_eq!(lives, [true, true]);
    }
}

/// What a script says of a city, of who defends it, and of who may found one.
mod cities {
    use super::*;
    use engine::huts::HutOutcome;

    /// The world with a city that works two tiles, told by the script. A script counts in `n` how often it is asked.
    fn ruled(script: &str) -> (WorldState, Arc<LuaHost>) {
        let Stage { host, mut world } = Stage::new(script);
        let host = Arc::new(host);
        let c = &mut world.cities[0];
        (c.size, c.worked, c.buildings, c.route_count) = (1, 0b11 | 1 << 20, [0; 5], 0);
        world.give_scripts(host.clone());
        (world, host)
    }

    /// The five numbers of the description, each at its place. A script is asked when a city is counted and at no other time.
    #[test]
    fn a_script_changes_what_a_city_yields() {
        let count = |world: &mut WorldState| {
            world.refresh_city_totals(&rules(), 0, false).unwrap();
            world.city_output(&rules(), 0)
        };
        let (mut plain, _) = ruled("");
        let before = count(&mut plain);
        let base = plain.worked_yield(&rules(), 0);
        let script = |said: &str| {
            format!(
                "local n = 0
                civ.scen.onCalculateCityYield(function(city, food, shields, trade)
                  assert(city.name == 'Roma' and food == {} and shields == {} and trade == {})
                  n = n + 1
                  civ.getTribe(3).money = n
                  {said}
                end)",
                base[0], base[1], base[2]
            )
        };
        let (mut world, host) = ruled(&script("return 2, 10, 3, 20, 4"));
        let uncounted = ruled("").0.city_output(&rules(), 0);
        assert_eq!(world.city_output(&rules(), 0), uncounted);
        let after = count(&mut world);
        assert_eq!(after.food, before.food + 2);
        assert_eq!(after.shields + after.waste, base[1] + 10 + 3);
        assert_eq!(after.trade + after.corruption, base[2] + 20 + 4);
        // Another city's route goes by what is there before the last of the five.
        let route = i32::from(world.pre_route_trade(&rules(), 0));
        assert_eq!(route + 4, after.trade);
        // A trial in a copy of the world asks nobody and keeps what was said.
        assert_eq!(count(&mut world.clone()), after);
        assert_eq!(world.treasury[3], 1);
        count(&mut world);
        assert_eq!((world.treasury[3], host.news().len()), (2, 0));
        // Another city in its place has nothing of it.
        world.cities[0].city_id = 77;
        assert_eq!(world.city_output(&rules(), 0), before);
        // A factory works on what comes before the waste and not on what comes after it.
        let made = |said: &str| {
            let (mut world, _) = ruled(&script(said));
            world.cities[0].buildings[1] = 0x80;
            let made = count(&mut world);
            made.shields + made.waste
        };
        let plain = made("return 0, 0, 0, 0, 0");
        assert!(made("return 0, 10, 0, 0, 0") > plain + 10);
        assert_eq!(made("return 0, 0, 10, 0, 0"), plain + 10);
        // No less than nothing, and four numbers are none.
        let (mut world, _) = ruled(&script("return -100, 0, -100, 0, -100"));
        let after = count(&mut world);
        assert_eq!((after.food, after.shields, after.trade), (0, 0, 0));
        let (mut world, host) = ruled(&script("return 1, 1, 1, 1"));
        assert_eq!(count(&mut world), before);
        assert!(matches!(&host.news()[..], [ScriptNews::Trouble(_)]));
        // One that asks the person first is counted as before, until there is an answer.
        let ask = "local d = civ.ui.createDialog() d:addOption('a', 1) d:addOption('b', 2)
            return d:show() * 100, 0, 0, 0, 0";
        let (mut world, host) = ruled(&script(ask));
        assert_eq!(count(&mut world), before);
        assert_eq!(host.question().unwrap().options, ["a", "b"]);
        host.answer(&mut world, 1, 0);
        assert_eq!(host.question(), None);
        assert_eq!(world.city_output(&rules(), 0).food, before.food + 200);
    }

    /// Two units of civ 2 stand at (6, 8), and unit 0 of civ 1 comes from (6, 6).
    fn siege(script: &str) -> (WorldState, Arc<LuaHost>) {
        let (mut world, host) = ruled(script);
        world.combat_rng = engine::combat::CrtRand::new(5);
        for (i, (y, owner, kind)) in [(6, 1, 1), (8, 2, 1), (8, 2, 0)].into_iter().enumerate() {
            if world.units.len() == i {
                let next = world.units[0].clone();
                world.units.push(next);
            }
            let u = &mut world.units[i];
            (u.id, u.x, u.y, u.owner, u.type_id) = (i as u32 + 1, 6, y, owner, kind);
            (u.moves_left, u.damage, u.orders, u.stack_pos) = (3, 0, 0xff, i as u16);
        }
        world.units.truncate(3);
        world.game_flags |= 0x10;
        (world, host)
    }

    #[test]
    fn a_script_chooses_the_defender() {
        let script = "civ.scen.onChooseDefender(function(default, tile, attacker, isCombat)
              local own = default(tile, attacker)
              civ.ui.text(own.id, attacker.id, tile.x, tile.y, tostring(isCombat))
              for unit in tile.units do if unit ~= own then return unit end end
            end)";
        let (mut world, host) = siege(script);
        let told = |host: &LuaHost| match &host.news()[..] {
            [ScriptNews::Text(text)] => text.clone(),
            other => panic!("{other:?}"),
        };
        let odds = |w: &WorldState| w.attack_odds(&rules(), 0, (6, 8)).unwrap().defender;
        assert_eq!(odds(&siege("").0), Some(1));
        assert_eq!((odds(&world), host.news()), (Some(2), Vec::new()));
        world.attack(&rules(), 0, 6, 8).unwrap();
        assert_eq!(told(&host), "1\n0\n6\n8\ntrue");
        assert!(world.units[2].damage != 0 && world.units[1].damage == 0 || world.units[2].id == 0);
        // One who is not there cannot defend, and nothing is a failure.
        for (answer, troubles) in [("attacker", 0), ("nil", 1)] {
            let (mut world, host) = siege(&format!(
                "civ.scen.onChooseDefender(function(default, tile, attacker) return {answer} end)"
            ));
            assert_eq!(odds(&world), Some(1));
            host.news();
            world.attack(&rules(), 0, 6, 8).unwrap();
            assert_eq!(host.news().len(), 0, "told once");
            assert!(
                host.failures[1].lock().unwrap().count.len() == troubles,
                "{answer}"
            );
        }
    }

    /// A map has the pattern of its seed until it has resources of its own; then a script sets them, and a city yields by
    /// them. Grassland never has one.
    #[test]
    fn a_script_sets_resources() {
        let script = "
            local map = civ.getMap(0)
            local plain, one = civ.getTerrain(map, 1, 0), civ.getTerrain(map, 1, 1)
            local before = {}
            local function all() local n = 0 for x = 0, 14, 2 do for y = 0, 14, 2 do
              n = n * 3 % 100003 + civ.getTile(x, y, 0).terrain.resource end end return n end
            civ.scen.onTurn(function(turn)
              if turn == 1 then
                before = all()
                assert(map.customResources == false)
                for x = 0, 14, 2 do for y = 0, 14, 2 do
                  local tile = civ.getTile(x, y, 0)
                  local other = tile.terrain.resource == 1 and plain or one
                  assert(not pcall(function() tile.terrain = other end))
                end end
                map:copyDefaultResources()
                assert(map.customResources and all() == before)
              else
                local tile = civ.getTile(8, 6, 0)
                tile.terrain = one
                assert(tile.terrain == one and tile.terrain.resource == 1 and all() ~= before)
                tile.terrain = civ.getTerrain(map, 2, 1)
                assert(tile.terrain.type == 2 and tile.terrain.resource == 0)
                tile.terrain = plain
              end
            end)";
        let (mut world, host) = ruled(script);
        let sum = world.checksum();
        host.call(Board::Play(&mut world), Hook::Turn(1));
        assert_eq!(host.news(), []);
        assert_ne!(world.checksum(), sum, "they are part of the world");
        let copy = world.clone();
        host.call(Board::Play(&mut world), Hook::Turn(2));
        assert_eq!(host.news(), []);
        assert_eq!(copy.checksum(), copy.clone().checksum());
        let tile = world.map.stored_index(8, 6).unwrap();
        assert_eq!(world.script_resource(tile), 0);
    }

    /// With ToTPP's sixteen grounds the resources stand sixteen rows on, for the script that sets one and the city that works it.
    #[test]
    fn a_script_sets_the_yield_of_a_resource() {
        let script = "local terrain = civ.getTerrain(civ.getMap(0), 1, 1)
            civ.scen.onTurn(function() terrain.food = 2 assert(terrain.food == 2) end)";
        for grounds in [11, 16] {
            let mut rules = rules();
            let rows = &mut rules.sections.get_mut("TERRAIN").unwrap().rows;
            let plain = rows[1].clone();
            *rows = vec![plain; 3 * grounds];
            let mut stage = Stage::new(script);
            engine::tests_support::reads_sixteen_grounds(&mut stage.world);
            stage.host.set_rules(&rules);
            stage.tell(Hook::Turn(1));
            assert_eq!(stage.told(), Vec::<String>::new());
            let new = stage.host.new_rules().unwrap();
            let changed: Vec<usize> = (0..3 * grounds)
                .filter(|&row| new.terrain_yield(row, 0) != rules.terrain_yield(row, 0))
                .collect();
            assert_eq!(changed, [grounds + 1]);
            let w = &mut stage.world;
            w.map.special.fill(false);
            w.cities[0].worked = (1 << 21) - 1;
            let mut found = 0;
            for seed in 0..64 {
                w.map.resource_seed = seed;
                let output = |rules: &Rules| w.worked_yield(rules, 0)[0];
                let resources = (0..21).filter(|&k| w.cities[0].worked >> k & 1 != 0);
                let rich = resources
                    .filter(|&k| w.tile_yield(&new, 0, k)[0] != w.tile_yield(&rules, 0, k)[0]);
                let rich = rich.count();
                found += rich;
                assert_eq!(output(&new) - output(&rules), rich as i32);
            }
            assert!(found > 0, "no city works such a tile");
        }
    }

    /// Trade routes: three to a city, those behind a removed one move up, and the partner's trade comes in.
    #[test]
    fn a_script_makes_and_ends_trade_routes() {
        let script = "civ.scen.onTurn(function()
              local city, other = civ.getCity(0), civ.getCity(1)
              local function goods() local all = {}
                for i = 0, city.numTradeRoutes - 1 do
                  local route = city.tradeRoutes[i]
                  assert(route.from == city and route.to == other and civ.isTradeRoute(route))
                  all[#all + 1] = route.commodity.id
                end
                return table.concat(all, ' ')
              end
              city:popTradeRoute()
              for id = 3, 5 do city:addTradeRoute(other, civ.getCommodity(id)) end
              assert(goods() == '3 4 5' and city.numTradeRoutes == 3)
              local ok, why = pcall(city.addTradeRoute, city, other, civ.getCommodity(6))
              assert(not ok and tostring(why):find('maximum number per city is 3', 1, true))
              city:removeTradeRoute(0)
              assert(goods() == '4 5')
              ok, why = pcall(city.removeTradeRoute, city, 2)
              assert(not ok and tostring(why):find('trade route 2, it is not in use', 1, true))
              assert(not pcall(city.removeTradeRoute, city, -1) and not pcall(city.addTradeRoute, city, other, 3))
              city.tradeRoutes[1]:remove()
              assert(goods() == '4')
              city:popTradeRoute() city:popTradeRoute()
              assert(goods() == '')
              city:addTradeRoute(other, civ.getCommodity(7))
            end)";
        let (mut world, host) = ruled(script);
        let mut other = world.cities[0].clone();
        (other.x, other.y, other.city_id, other.route_trade) = (2, 2, 2, 400);
        world.cities.push(other);
        let earned = |w: &WorldState| {
            let made = w.city_output(&rules(), 0);
            made.trade + made.corruption
        };
        let before = earned(&world);
        host.call(Board::Play(&mut world), Hook::Turn(1));
        assert_eq!(host.news(), []);
        assert_eq!(
            (world.cities[0].route_count, world.cities[1].route_count),
            (1, 0)
        );
        assert_eq!(
            (
                world.cities[0].route_partners[0],
                world.cities[0].route_commodities[0]
            ),
            (1, 7)
        );
        // Half of (400 + 4) / 8, as within one civ.
        assert_eq!(earned(&world), before + 25);
    }

    #[test]
    fn a_script_moves_a_city() {
        let script = "civ.scen.onTurn(function()
              local city, from, to = civ.getCity(0), civ.getTile(8, 8, 0), civ.getTile(4, 4, 0)
              to.improvements = -48
              assert(city:relocate(to) == true and city.location == to and to.city == city and from.city == nil)
              assert(to.improvements == 0x12 and from.improvements == 0x10)
              assert(city:relocate(to) == false)
            end)";
        let (mut world, host) = ruled(script);
        let home = world.map.stored_index(8, 8).unwrap();
        world.map.improvements[home] = 0x12;
        host.call(Board::Play(&mut world), Hook::Turn(1));
        assert_eq!(host.news(), []);
        assert_eq!((world.cities[0].x, world.cities[0].y), (4, 4));
    }

    #[test]
    fn a_script_forbids_cities_and_grants_tribes() {
        let script = |yes: &str| {
            format!("civ.scen.onCanFoundCity(function(unit, advancedTribe) return advancedTribe == {yes} end)")
        };
        let settler = |script: &str| {
            let (mut world, _) = siege(script);
            (world.units[0].type_id, world.units[0].x) = (0, 2);
            world
        };
        assert!(settler("").found_city(&rules(), 0).is_ok());
        assert!(settler(&script("false")).found_city(&rules(), 0).is_ok());
        let mut world = settler(&script("true"));
        let refused = world.found_city(&rules(), 0);
        assert_eq!(refused, Err("this scenario allows no city here"));
        // The ground is worth nothing here, so no tribe settles unless the script lets it.
        let tribes = |script: &str| {
            let mut tribes = 0;
            for seed in 0..200 {
                let mut world = settler(script);
                world.cities[0].city_id = 0;
                world.city_counts = [0; 8];
                world.turn = 100;
                world.combat_rng = engine::combat::CrtRand::new(seed);
                let found = world.enter_hut(&rules(), 0);
                tribes += usize::from(matches!(found, HutOutcome::City(_)));
            }
            tribes
        };
        assert_eq!((tribes(""), tribes(&script("false"))), (0, 0));
        assert!(tribes(&script("true")) > 0);
    }

    #[test]
    fn a_script_sets_the_price() {
        let price = |script: &str| {
            let (mut world, _) = ruled(script);
            (world.cities[0].building, world.cities[0].shield_box) = (1, 0);
            world.quote_hurry(&rules(), 1, 0).map(|q| q.price)
        };
        let own = price("").unwrap();
        assert!(own > 0);
        let script =
            "civ.scen.onGetRushBuyCost(function(city, cost) return cost * 2 + #city.name end)";
        assert_eq!(price(script), Ok(2 * own + 4));
        assert_eq!(
            price("civ.scen.onGetRushBuyCost(function() return -5 end)"),
            Ok(0)
        );
    }

    /// Unit types beyond 127 are items below the last wonder's in the same byte, in games with scripts and nowhere else.
    #[test]
    fn cities_build_units_beyond_the_byte() {
        let far = "Far,nil,0,1.,0,3a,1d,1h,1f,2,0,0,nil,000000000000000\n";
        let text = RULES.replace("@TERRAIN", &format!("{}@TERRAIN", far.repeat(147)));
        let rules = rules_of(&text);
        let (mut world, host) = ruled("");
        host.set_rules(&rules);
        let item = 149_u8 as i8;
        assert_eq!(item, -107);
        (world.cities[0].building, world.cities[0].shield_box) = (item, 500);
        let mut older = world.clone();
        assert!(!older.can_set_production(&rules, 1, 0, item));
        assert_eq!(older.production_step(&rules, 0), None);
        engine::tests_support::plays_by_scripts(&mut world);
        assert!(world.can_set_production(&rules, 1, 0, item));
        assert!(!world.can_set_production(&rules, 1, 0, 150_u8 as i8));
        let view = world.city_production_view(&rules, 1, 0).unwrap();
        assert_eq!(view.required, Some(20));
        let made = world.production_step(&rules, 0);
        let Some(engine::production::Built::Unit(unit)) = made else {
            panic!("{made:?}");
        };
        assert_eq!(
            (world.units[unit].type_id, world.cities[0].shield_box),
            (149, 482)
        );
        let script = "civ.scen.onTurn(function() local city = civ.getCity(0)
              assert(city.currentProduction == civ.getUnitType(149))
              city.currentProduction = civ.getUnitType(130)
            end)";
        let mut stage = Stage::new(script);
        stage.host.set_rules(&rules);
        stage.world.cities[0].building = item;
        stage.tell(Hook::Turn(1));
        assert_eq!(stage.told(), Vec::<String>::new());
        assert_eq!(stage.world.cities[0].building, 130_u8 as i8);
    }
}

/// What the person is asked, straight from the host.
mod questions {
    use super::*;

    fn asked(host: &LuaHost) -> Option<String> {
        host.question().map(|q| q.options.join(" "))
    }

    const ASK: &str = "local function ask(...) local d = civ.ui.createDialog()
        for i, o in ipairs {...} do d:addOption(o, i) end return d:show() end\n";

    /// Several hooks wait in their order; what one asks next comes before the others, and each finds its own tribe.
    #[test]
    fn questions_wait_in_their_order() {
        let script = format!(
            "{ASK} civ.scen.onTurn(function(turn)
            local first = ask(turn .. 'a', 'x') local second = ask(turn .. 'b', 'x')
            civ.ui.text(turn, first, second, civ.getCurrentTribe().id) end)"
        );
        let mut stage = Stage::new(&script);
        for civ in [1, 2] {
            stage.host.turn_of(civ);
            stage.tell(Hook::Turn(civ.into()));
        }
        stage.host.turn_of(3);
        for expected in ["1a x", "1b x", "2a x", "2b x"] {
            assert_eq!(asked(&stage.host).as_deref(), Some(expected));
            stage.host.answer(&mut stage.world, 1, 0);
        }
        assert_eq!(asked(&stage.host), None);
        assert_eq!(stage.told(), ["1\n2\n2\n1", "2\n2\n2\n2"]);
        assert_eq!(stage.host.shared.current_tribe.load(Relaxed), 3);
        // In a game of computers the first option is taken.
        let mut stage = Stage::new(&script);
        stage.world.human_mask = 0;
        stage.host.turn_of(1);
        stage.tell(Hook::Turn(1));
        assert_eq!(asked(&stage.host), None);
        assert_eq!(stage.told().last().unwrap(), "1\n1\n1\n1");
    }

    /// A script that stops its hook by itself has no question, whatever it hands out.
    #[test]
    fn only_a_box_is_a_question() {
        let mut stage = Stage::new(
            "civ.scen.onTurn(function() local d = civ.ui.createDialog()
              d:addOption('a', 1) d:addOption('b', 2) coroutine.yield({}, d) end)",
        );
        stage.tell(Hook::Turn(1));
        assert_eq!(asked(&stage.host), None);
        assert!(stage.told()[0].contains("attempt to yield from outside a coroutine"));
    }

    /// What was answered for a person's eyes is not the game's answer.
    #[test]
    fn looks_and_the_game_are_answered_apart() {
        let stage = Stage::new(
            "local n = 0 civ.scen.onCanBuild(function(default, city, item)
              if item == civ.getUnitType(0) then n = n + 1 end return n == 1 end)",
        );
        let may = || stage.host.may_build(&stage.world, 0, 0);
        assert_eq!([may(), may()], [Some(true); 2]);
        stage.host.asks_for(Whom::Game);
        assert_eq!([may(), may()], [Some(false); 2]);
        stage.host.asks_for(Whom::Looks);
        assert_eq!(may(), Some(true));
    }

    /// The eyes ask for all cities of a civ at once, the game for each as it comes to it.
    #[test]
    fn the_eyes_ask_for_all_cities_at_once() {
        let mut stage = Stage::new(
            "local asked = {}
            civ.scen.onCanBuild(function(default, city, item)
              if item == civ.getUnitType(0) then asked[#asked + 1] = city.id end return city.id == 1 end)
            civ.scen.onTurn(function() civ.ui.text(table.concat(asked, ' ')) asked = {} end)",
        );
        let first = stage.world.cities[0].clone();
        for (at, owner) in [(1u16, first.owner), (2, 2)] {
            let mut city = first.clone();
            (city.city_id, city.owner, city.x) = (90 + u32::from(at), owner, 2 * at);
            stage.world.cities.push(city);
        }
        let may = |stage: &Stage, city| stage.host.may_build(&stage.world, city, 0);
        for (whom, asked) in [(Whom::Looks, "1 0"), (Whom::Game, "1"), (Whom::Order, "1")] {
            stage.host.asks_for(whom);
            assert_eq!(may(&stage, 1), Some(true));
            stage.tell(Hook::Turn(1));
            assert_eq!(stage.told().pop().unwrap(), asked);
            // Each city has the answer that was given for it.
            let answers = [0, 1, 2].map(|c| may(&stage, c));
            assert_eq!(answers, [Some(false), Some(true), Some(false)]);
            stage.tell(Hook::Turn(2));
            assert_eq!(stage.told().pop().unwrap(), "0 1 2");
        }
    }

    /// A battle leaves the kept answers; what happens to a city, a new turn and an order do not.
    #[test]
    fn what_cities_may_build_is_kept_through_battles() {
        let mut stage = Stage::new(
            "local n = 0
            civ.scen.onCanBuild(function(default, city, item) if item == civ.getUnitType(0) then n = n + 1 end return n % 2 == 1 end)
            civ.scen.onUnitKilled(function() end)
            civ.scen.onCityTaken(function() end)",
        );
        stage.host.asks_for(Whom::Game);
        let may = |stage: &Stage| stage.host.may_build(&stage.world, 0, 0);
        assert_eq!(may(&stage), Some(true));
        let (loser, winner) = (0, 1);
        stage.tell(Hook::UnitKilled { loser, winner });
        assert_eq!(may(&stage), Some(true));
        stage.tell(Hook::CityTaken { city: 0, from: 2 });
        assert_eq!(may(&stage), Some(false));
        stage.host.turn_of(1);
        assert_eq!(may(&stage), Some(true));
        stage.host.asks_for(Whom::Order);
        assert_eq!(may(&stage), Some(false));
        stage.tell(Hook::UnitKilled { loser, winner });
        assert_eq!(may(&stage), Some(true));
    }
}
