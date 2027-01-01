const {chromium}=require('playwright');
const fs=require('fs'),path=require('path');
const demo=process.env.TOTENGINE_OPEN_DEMO==='1';
const startLabel=demo?'Start open demo':'Start game (Original rules)';
const unitChoice=demo?'Guards':'Warriors';
const origin=process.env.TOTENGINE_CLIENT_ORIGIN||'http://127.0.0.1:8773';
const out=process.env.TOTENGINE_CLIENT_REPORT||'/tmp/totengine-client';
fs.mkdirSync(out,{recursive:true});
(async()=>{
 const browser=await chromium.launch({headless:true,args:['--no-sandbox'],executablePath:process.env.TOTENGINE_BROWSER_EXECUTABLE});
 const page=await browser.newPage({viewport:{width:1024,height:768}});page.on('pageerror',e=>console.error('PAGEERROR',e));
 await page.goto(origin);
 async function idle(){await page.waitForFunction(()=>typeof frame!=='undefined'&&frame&&!busy&&paintedRevision===frame.revision)}
 async function state(){await idle();return page.evaluate(()=>frame)}
 async function resizeViewport(width,height){
  const previous=page.viewportSize();
  if(previous.width===width&&previous.height===height){await idle();return}
  const display=page.waitForResponse(response=>response.url().endsWith('/input')&&response.request().postDataJSON()?.input?.type==='display');
  await page.setViewportSize({width,height});
  await display;
  const wanted=Math.min(1792,Math.max(1024,Math.floor(width*768/height)));
  // Resize reports are asynchronous. Await the acknowledged logical stage
  // before sending a key; an in-flight display update deliberately drops it.
  await page.waitForFunction(w=>frame?.width===w&&!busy&&!pendingDisplay&&paintedRevision===frame.revision,wanted);
 }
 async function key(k){await idle();await page.keyboard.press(k);await idle()}
 async function click(label){
  const f=await state(),t=f.draws.find(d=>d.kind==='text'&&d.text===label);
  if(!t)throw Error('Missing '+label+' '+f.status);
  const rect=await page.locator('#game').boundingBox();
  await page.mouse.click(rect.x+(t.x+18)*rect.width/f.width,rect.y+(t.y+9)*rect.height/768);
  await idle();
 }
 // A specialist is a face in the citizens' strip: 1 an entertainer, 2 a tax collector, 3 a scientist.
 async function face(role){
  const f=await state(),t=f.draws.find(d=>d.kind==='sprite'&&(new RegExp('^face-\\d-'+(7+role)+'$').test(d.sprite)||d.sprite==='citizen-'+role));
  if(!t)throw Error('Missing specialist '+role);
  const rect=await page.locator('#game').boundingBox();
  await page.mouse.click(rect.x+(t.x+t.w/2)*rect.width/f.width,rect.y+(t.y+t.h/2)*rect.height/768);
  await idle();
 }
 // The list of production begins at what is built now: up from there first, then down.
 async function chooseItem(name){
  const chosen=f=>f.draws.find(d=>d.kind==='text'&&d.text?.startsWith('●'))?.text;
  for(const arrow of ['ArrowUp','ArrowDown'])for(let n=0,last;n<150;n++){
   const now=chosen(await state());
   if(now?.includes(name))return;
   if(now&&now===last)break;
   last=now;await key(arrow);
  }
  throw Error('not in the list: '+name);
 }
 async function openCity(){
  // A city just founded shows its window by itself.
  if((await state()).draws.some(d=>d.text==='Currently producing:'))return;
  // Decision 0009 / #439: the city opens from its map tile (double-click),
  // as in the original; the sidebar "Manage city" button is gone.
  let f=await state();
  let city=f.draws.find(d=>d.kind==='sprite'&&d.sprite&&d.sprite.startsWith('city-'));
  if(!city){await key('c');f=await state();city=f.draws.find(d=>d.kind==='sprite'&&d.sprite&&d.sprite.startsWith('city-'))}
  if(!city)throw Error('no own city sprite to open');
  const rect=await page.locator('#game').boundingBox();
  await page.mouse.dblclick(rect.x+(city.x+city.w/2)*rect.width/f.width,rect.y+(city.y+city.h*.6)*rect.height/768);
  await idle();
 }
 async function fill(value){await idle();await page.locator('#entry').fill(value);await page.waitForFunction(v=>frame.entry?.value===v&&!busy,value);await idle()}
 function has(f,t){return f.draws.some(d=>d.kind==='text'&&d.text===t)}
 function turnOf(f){return f.turn}
 async function research(){if(has(await state(),'Choose research')){await key('ArrowDown');await key('Enter');await page.waitForFunction(()=>frame.status==='research-set')}}
 async function save(name){await fill(name);await key('Enter')}
 async function restoreFocus(){
  const posted=page.waitForRequest(request=>request.url().endsWith('/input')&&request.method()==='POST'&&request.postDataJSON()?.input?.type==='focus'&&request.postDataJSON().input.focused===true);
  await page.evaluate(()=>dispatchEvent(new Event('focus')));await posted;await idle();
 }
 // What the first form asked for has its place behind Options.
 async function options(){if(!has(await state(),'Generated seed'))await click('Options')}
 await options();
 // Hold an actual request, then blur while busy. The focus transition must
 // reach the controller after the request instead of being dropped.
 await idle();
 let releaseRequest, requestStarted;
 const started=new Promise(resolve=>{requestStarted=resolve});
 const held=new Promise(resolve=>{releaseRequest=resolve});
 await page.route('**/input',async route=>{requestStarted();await held;await route.continue()},{times:1});
 await page.evaluate(()=>{send({type:'focus',focused:true})});
 await started;
 const blurPosted=page.waitForRequest(request=>request.url().endsWith('/input')&&request.method()==='POST'&&request.postDataJSON()?.input?.type==='focus'&&request.postDataJSON().input.focused===false);
 await page.evaluate(()=>dispatchEvent(new Event('blur')));
 releaseRequest();
 await blurPosted;
 await page.waitForFunction(()=>!busy&&pendingFocus===null);
 await key('Tab');
 if((await state()).status!=='Window is unfocused; input ignored')throw Error('busy blur did not reach controller');
 await restoreFocus();
 // An older focus /state response must not overwrite a later busy blur (#146).
 let releasePost,postStarted,releaseState,stateStarted;
 const postReady=new Promise(resolve=>{postStarted=resolve}),postHeld=new Promise(resolve=>{releasePost=resolve});
 const stateReady=new Promise(resolve=>{stateStarted=resolve}),stateHeld=new Promise(resolve=>{releaseState=resolve});
 let postCaptured=false,stateCaptured=false;
 const holdFocusRequests=async route=>{
  if(route.request().url().endsWith('/input')&&!postCaptured){postCaptured=true;postStarted();await postHeld;await route.continue()}
  else if(route.request().url().endsWith('/state')&&!stateCaptured){stateCaptured=true;const response=await route.fetch();stateStarted();await stateHeld;await route.fulfill({response})}
  else await route.continue();
 };
 await page.route('**/*',holdFocusRequests);
 await page.evaluate(()=>{send({type:'focus',focused:true})});await postReady;
 await page.evaluate(()=>dispatchEvent(new Event('focus')));await stateReady;
 const latestBlurPosted=page.waitForRequest(request=>request.url().endsWith('/input')&&request.method()==='POST'&&request.postDataJSON()?.input?.type==='focus'&&request.postDataJSON().input.focused===false,{timeout:3000});
 await page.evaluate(()=>dispatchEvent(new Event('blur')));
 if(!await page.evaluate(()=>pendingFocus===false))throw Error('later blur was not queued');
 const stateDone=page.waitForResponse(response=>response.url().endsWith('/state'));
 releaseState();await stateDone;
 await page.evaluate(()=>new Promise(resolve=>setTimeout(resolve,0)));
 releasePost();await latestBlurPosted;await page.waitForFunction(()=>!busy&&pendingFocus===null);
 const setupPhase=(await state()).phase;
 await click(startLabel);
 if((await state()).phase!==setupPhase||(await state()).status!=='Window is unfocused; input ignored')throw Error('delayed focus defeated newer blur');
 await page.unroute('**/*',holdFocusRequests);
 await restoreFocus();
 const knowledge=process.env.TOTENGINE_KNOWLEDGE_PREFLIGHT;
 if(knowledge){
  await click('Open scenario (experimental)');
  for(let n=0;n<40&&!has(await state(),knowledge);n++)await key('PageDown');
  await click(knowledge);
  await click((await state()).draws.find(d=>d.text?.startsWith('What is different here')).text);
  let t='';
  // Every page of it, until the button to begin is there again.
  for(let n=0;n<20;n++){
   const f=await state();
   if(has(f,'Play alone [Enter]')||has(f,'Play together [Enter]'))break;
   t+=f.draws.filter(d=>d.kind==='text').map(d=>d.text).join(' ').replace(/\s+/g,' ')+' ';
   await key('Enter');
  }
  if(!t.includes('begins with the map as they knew it'))throw Error('saved-knowledge policy missing from the start box');
  if(!t.includes("ToTEngine's own last screen"))throw Error('the start box lost the ending disclosure');
  await page.screenshot({path:out+'/knowledge-preflight.png'});
  await key('Escape');await key('Escape');
  if((await state()).phase!==setupPhase)throw Error('cancelled preflight changed setup');
 }
 await options();await click('Generated seed');await fill('7');await click(startLabel);
 // The required-choice dialog opens asynchronously after the start click.
 await page.waitForFunction(()=>frame.draws.some(d=>d.kind==='text'&&d.text==='Save game'),{timeout:30000});
 await click('Save game');await save('research');await research();
 await key('F3');
 const s3=await state();if(!s3.draws.some(d=>d.text?.startsWith('Foreign Minister'))||!['No known contacts.','We have not yet made contact with other civilizations.'].some(none=>has(s3,none)))throw Error('F3 contact panel missing');
 await key('Escape');
 await key('b');await click('Save game');await save('founding');await fill('athenx');await page.keyboard.press('Backspace');await page.keyboard.type('a');await page.waitForFunction(()=>frame.entry?.value==='athena'&&!busy);await key('Enter');
 // Decision 0009 / #439: the city opens from its tile; the map screen has
 // no city buttons, so choose production in the city window and close it.
 await openCity();await click('Choose production');
 await chooseItem(unitChoice);
 await key('Enter');
 // Close the city before saving: the captured production budget ends with
 // the workspace, so the checkpoint is the map state the old route saved.
 await key('Escape');await key('Control+s');await save('normal');
 await page.screenshot({path:out+'/browser-map.png'});
 for(let n=0;n<10;n++){
  await research();const turn=turnOf(await state());
  await key('Control+n');if(has(await state(),'End your turn with movable units?'))await key('Enter');
  await page.waitForFunction(turn=>frame.phase==='Human'&&frame.turn===turn+1,turn,{timeout:30000});await idle();
 }
 await research();await key('Control+s');await save('tenrounds');
 await resizeViewport(1440,1000);await page.screenshot({path:out+'/browser-round11-1440.png'});
 const final=await state();console.log(JSON.stringify({phase:final.phase,status:final.status,turn:turnOf(final)}));
 // Resume through real dialog input; checkpoints must preserve pending choices.
 await resizeViewport(1024,768);
 async function load(name){await key('Control+l');await fill(name);await key('Enter')}
 await load('research');await research();await key('b');await click('Save game');await save('researchnext');
 await loadPending('founding');await fill('athena');await key('Enter');await openCity();
 await click('Choose production');
 await chooseItem(unitChoice);
 await key('Enter');await key('Escape');await key('Control+s');await save('foundingnext');
 await load('normal');await key('Control+n');if(has(await state(),'End your turn with movable units?'))await key('Enter');
 await page.waitForFunction(()=>frame.phase==='Human'&&frame.turn===2);await idle();
 await research();await key('Control+s');await save('normalnext');
 async function loadPending(name){if(has(await state(),'Name your city'))await key('Escape');await load(name)}
 const peace=process.env.TOTENGINE_PEACE_FIXTURES;
 if(peace){
  const path=require('path'),saves=process.env.TOTENGINE_CLIENT_SAVES;
  if(!saves)throw Error('set TOTENGINE_CLIENT_SAVES');
  for(const [name,result] of [['accept','accepted'],['refuse','refused']]){
   const slot='peace'+name,pending=slot+'pending';
   const read=name=>fs.readFileSync(path.join(saves,name+'.cth'));
   fs.copyFileSync(path.join(peace,'peace-'+name+'.cth'),path.join(saves,slot+'.cth'));
   await load(slot);await research();await key('F3');await click('Offer Peace');
   await click('Review peace proposal');await key('Escape');await click('Review peace proposal');
   await click('Save game');await save(pending);
   for(const run of ['direct','resumed']){
    if(run==='resumed'){await click('Load game');await save(pending)}
    await click('Send peace proposal');
    if(!(await state()).draws.some(d=>d.text?.startsWith('The proposal was '+result+'.')))throw Error('peace result differs '+slot);
    await click('Save game');await save(slot+run);
   }
   if(!read(slot+'direct').equals(read(slot+'resumed')))throw Error('peace replay differs '+slot);
   await click('Return to contacts');await key('Escape');
  }
  await load('normal');
 }
 const victory=process.env.TOTENGINE_VICTORY_FIXTURES;
 if(victory){
  const path=require('path'),saves=process.env.TOTENGINE_CLIENT_SAVES;
  if(!saves)throw Error('set TOTENGINE_CLIENT_SAVES');
  const initial=path.join(victory,'victoryinitial.cth');
  if(fs.existsSync(initial)){
   fs.copyFileSync(initial,path.join(saves,'victoryinitial.cth'));
   await load('victoryinitial');await idle();
   if(!has(await state(),'Choose research'))throw Error('saved initial view lost required research');
   await click('Save game');await save('savedviewinitial');
   if(!fs.readFileSync(path.join(saves,'savedviewinitial.cth')).equals(fs.readFileSync(initial)))throw Error('saved initial view checkpoint differs');
   await page.screenshot({path:out+'/saved-view-initial.png'});
   await research();await key('Control+s');await save('savedviewplayed');
   if(!fs.readFileSync(path.join(saves,'savedviewplayed.cth')).equals(fs.readFileSync(path.join(victory,'victorystart.cth'))))throw Error('saved-view engine continuation differs');
  }
  fs.copyFileSync(path.join(victory,'victorystart.cth'),path.join(saves,'victorystart.cth'));
  await load('victorystart');await key('Control+n');
  if(has(await state(),'End your turn with movable units?'))await key('Enter');
  await page.waitForFunction(()=>frame.phase==='GameOver');await idle();
  for(const expected of ['Video not played:','Controlled victory.','Game over: scenario ENDGAME.']){
   if(!(await state()).draws.some(d=>d.text?.includes(expected)))throw Error('missing ending box '+expected);
   await key('Enter');
  }
  await page.screenshot({path:out+'/victory.png'});
  await key('Control+n');await key('Control+s');await save('victoryafter');
  const expected=fs.readFileSync(path.join(victory,'victoryend.cth'));
  if(!fs.readFileSync(path.join(saves,'victoryafter.cth')).equals(expected))throw Error('terminal checkpoint differs');
  await load('victoryafter');
  if((await state()).phase!=='GameOver')throw Error('terminal state lost on load');
  for(let i=0;i<3;i++)await key('Enter');
  await key('Control+s');await save('victoryrestored');
  if(!fs.readFileSync(path.join(saves,'victoryrestored.cth')).equals(expected))throw Error('restored ending checkpoint differs');
  await load('normal');
 }
 const production=process.env.TOTENGINE_PRODUCTION_FIXTURES;
 if(production){
  const path=require('path'),saves=process.env.TOTENGINE_CLIENT_SAVES;
  if(!saves)throw Error('set TOTENGINE_CLIENT_SAVES');
  for(const route of JSON.parse(fs.readFileSync(path.join(production,'route.json'),'utf8'))){
   const name='production'+route.name;
   fs.copyFileSync(path.join(production,route.name+'-before.cth'),path.join(saves,name+'.cth'));
   await load(name);
   for(const [at,input] of route.inputs.entries()){
    if(input.type==='key')await key(input.key.replace('Ctrl+','Control+'));
    // A double click opens the city; after a load the map may stand elsewhere than it was recorded.
    else if(input.type==='click'){if(route.inputs[at+1]?.type!=='double_click'){await page.mouse.click(input.x,input.y);await idle()}}
    else if(input.type==='double_click')await openCity();
    else throw Error('unsupported production route input');
   }
   await page.screenshot({path:out+'/'+name+'.png'});
   await key('Control+s');await save(name+'after');
   if(!fs.readFileSync(path.join(saves,name+'after.cth')).equals(fs.readFileSync(path.join(production,route.name+'-after.cth'))))throw Error('production checkpoint differs '+route.name);
   // Replay the persisted result before following another route.
   await load(name+'after');
  }
 }
 const citizens=process.env.TOTENGINE_CITIZENS_FIXTURES;
 if(citizens){
  const path=require('path'),saves=process.env.TOTENGINE_CLIENT_SAVES;
  if(!saves)throw Error('set TOTENGINE_CLIENT_SAVES');
  fs.copyFileSync(path.join(citizens,'mature.cth'),path.join(saves,'mature.cth'));
  const meta=JSON.parse(fs.readFileSync(path.join(citizens,'route.json'),'utf8'));
  async function compare(name,expected){await key('Control+s');await save(name);if(!fs.readFileSync(path.join(saves,name+'.cth')).equals(fs.readFileSync(path.join(citizens,expected+'.cth'))))throw Error('citizen checkpoint differs '+name)}
  await load('mature');await openCity();
  if(!has(await state(),'Currently producing:'))throw Error('current production label missing');
  if(!(await state()).draws.some(d=>d.text==='Population 150,000'))throw Error('mature city missing');
  const x=467+[1,2,1,0,-1,-2,-1,0,2,2,-2,-2,1,3,3,1,-1,-3,-3,-1,0][meta.worker_tile]*52;
  const y=432+[-1,0,1,2,1,0,-1,-2,-2,2,2,-2,-3,-1,1,3,3,1,-1,-3,0][meta.worker_tile]*29;
  await page.mouse.click(x,y);await idle();await compare('cityentertainer','after-entertainer');
  await face(1);await compare('citytax','after-tax');
  await face(2);await compare('cityscience','after-science');
  await face(3);await compare('citycycle','after-cycle');
  await click('Choose production');await key('ArrowDown');await key('Escape');
  await page.screenshot({path:out+'/city-citizens.png'});
  await click('Arrange the workers');await load('citycycle');
  for(let i=0;i<21;i++){if(has(await state(),meta.worker_at))break;await key('ArrowRight')}
  await key('Space');await compare('cityresume','after-resume');
  await key('Escape');await openCity();
  if(process.env.TOTENGINE_NAVIGATION_FIXTURE){
   fs.copyFileSync(process.env.TOTENGINE_NAVIGATION_FIXTURE,path.join(saves,'navigation.cth'));await load('navigation');
   const first=(await state()).draws.find(d=>d.size===20&&d.y===96).text;
   await key('PageDown');if((await state()).draws.find(d=>d.size===20&&d.y===96).text===first)throw Error('city navigation did not change city');
   await key('PageUp');await key('Control+s');await save('citynavigation');
   if(!fs.readFileSync(path.join(saves,'citynavigation.cth')).equals(fs.readFileSync(process.env.TOTENGINE_NAVIGATION_FIXTURE)))throw Error('navigation mutated gameplay');
  }
  await key('Escape');
 }
 if(process.env.TOTENGINE_SELECTION_FIXTURES)await require('./check_client_selection.cjs').run({page,resizeViewport,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_SELECTION_FIXTURES,saves:process.env.TOTENGINE_CLIENT_SAVES,out});
 const movement=process.env.TOTENGINE_MOVEMENT_FIXTURES;
 if(movement){
  const path=require('path'),saves=process.env.TOTENGINE_CLIENT_SAVES;
  fs.copyFileSync(path.join(movement,'before.cth'),path.join(saves,'movement.cth'));
  const route=JSON.parse(fs.readFileSync(path.join(movement,'route.json'),'utf8'));
  async function actor(){for(let i=0;i<100;i++){if((await state()).draws.some(d=>d.text?.endsWith(' #'+route.actor)))return;await key('w')}throw Error('warrior absent')}
  await load('movement');await actor();
  if(has(await state(),'Moving [V]'))await key('v');
  await key('c');
  await page.mouse.click(380,365);await idle();
  // The key of the unit on that tile stands right of its name in the band, with the same words.
  const f=await state(),unitKey=f.draws.filter(d=>d.text?.endsWith(' #'+route.actor)).at(-1),box=await page.locator('#game').boundingBox();
  await page.mouse.click(box.x+(unitKey.x+18)*box.width/f.width,box.y+(unitKey.y+9)*box.height/768);await idle();
  if(!has(await state(),'Moving [V]'))throw Error('Activate did not enter Moving');
  // Blink must change pixels while leaving the revision and input counter alone.
  const revision=(await state()).revision, counterBefore=await page.evaluate(()=>counter);
  const captures=new Set();
  for(let i=0;i<8;i++){captures.add(await page.evaluate(()=>canvas.toDataURL()));await page.waitForTimeout(120)}
  if(captures.size<2)throw Error('active square did not blink');
  if((await state()).revision!==revision || await page.evaluate(()=>counter)!==counterBefore)throw Error('blink generated input');
  await page.mouse.click(380+route.dx*32,390+route.dy*16);await idle();
  if((await state()).status!=='moved')throw Error('mouse terrain click did not move warrior');
  await key('Control+s');await save('movementafter');
  const expected=fs.readFileSync(path.join(movement,'after.cth'));
  if(!fs.readFileSync(path.join(saves,'movementafter.cth')).equals(expected))throw Error('mouse movement checkpoint differs');
  // Physical keypad code must work even when the browser key label says Home,
  // PageUp, ArrowRight, etc. (Num Lock off).
  const directions={'-1,-1':'7','0,-2':'8','1,-1':'9','-2,0':'4','2,0':'6','-1,1':'1','0,2':'2','1,1':'3'};
  const digit=directions[route.dx+','+route.dy];
  for(const mode of ['on','off','arrows']){
   await load('movement');await actor();
   if(has(await state(),'Viewing [V]'))await key('v');
   if(mode==='on')await key('Numpad'+digit);
   if(mode==='arrows')await key({'4':'ArrowLeft','6':'ArrowRight','8':'ArrowUp','2':'ArrowDown'}[digit]);
   // The off route below uses a real CDP key event with the physical keypad code.
   if(mode==='off'){
    await load('movement');await actor();if(has(await state(),'Viewing [V]'))await key('v');
    const cdp=await page.context().newCDPSession(page);
    const labels={'1':'End','2':'ArrowDown','3':'PageDown','4':'ArrowLeft','6':'ArrowRight','7':'Home','8':'ArrowUp','9':'PageUp'};
    await cdp.send('Input.dispatchKeyEvent',{type:'keyDown',key:labels[digit],code:'Numpad'+digit,location:3,isKeypad:true});await idle();
    await cdp.send('Input.dispatchKeyEvent',{type:'keyUp',key:labels[digit],code:'Numpad'+digit,location:3,isKeypad:true});await cdp.detach();
   }
   await key('Control+s');await save('movementkeypad'+mode);
   if(!fs.readFileSync(path.join(saves,'movementkeypad'+mode+'.cth')).equals(expected))throw Error('keypad movement differs '+mode);
  }
  await page.screenshot({path:out+'/movement.png'});
 }
 const fixtures=process.env.TOTENGINE_ENCOUNTER_FIXTURES;
 if(fixtures){
  const path=require('path');const saves=process.env.TOTENGINE_CLIENT_SAVES;if(!saves)throw Error('set TOTENGINE_CLIENT_SAVES');
  for(const [name,actor] of [['battle',1],['capture',7]]){
   fs.copyFileSync(path.join(fixtures,'before-'+name+'.cth'),path.join(saves,name+'.cth'));
   await load(name);
   let found=false;for(let i=0;i<80;i++){if((await state()).draws.some(d=>d.text?.endsWith(' #'+actor))){found=true;break}await key('w')}if(!found)throw Error('actor absent');
   if(has(await state(),'Viewing [V]'))await key('v');
   await key('8');await key('Escape');await key('8');await key('Enter');
   await key('Control+s');await save(name+'after');
   if(!fs.readFileSync(path.join(saves,name+'after.cth')).equals(fs.readFileSync(path.join(fixtures,'after-'+name+'.cth'))))throw Error(name+' checkpoint differs');
  }
 }
 if(process.env.TOTENGINE_GOVERNMENT_FIXTURES)await require('./check_government_route.cjs').run({page,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_GOVERNMENT_FIXTURES,saves:process.env.TOTENGINE_CLIENT_SAVES,out});
 if(process.env.TOTENGINE_REPORTS_FIXTURES)await require('./check_government_route.cjs').run({page,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_REPORTS_FIXTURES,saves:process.env.TOTENGINE_CLIENT_SAVES,out,start:'repstart',shot:'reports-route-final.png'});
 if(process.env.TOTENGINE_PEDIA_FIXTURES){
  const compact=process.env.TOTENGINE_PEDIA_COMPACT==='1';
  if(compact)await resizeViewport(960,720);
  await require('./check_government_route.cjs').run({page,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_PEDIA_FIXTURES,saves:process.env.TOTENGINE_CLIENT_SAVES,out,start:'pedstart',startTitle:'Choose research',shot:'pedia-route-final.png'});
  if(compact)await resizeViewport(1024,768);
 }
 if(process.env.TOTENGINE_PANELS_FIXTURES)await require('./check_city_panels.cjs').run({page,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_PANELS_FIXTURES,saves:process.env.TOTENGINE_CLIENT_SAVES,out});
 if(process.env.TOTENGINE_CITY_OPEN_FIXTURE)await require('./check_city_open.cjs').run({page,resizeViewport,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_CITY_OPEN_FIXTURE,saves:process.env.TOTENGINE_CLIENT_SAVES,out});
 if(process.env.TOTENGINE_CITY_OPEN_FIXTURE)await require('./check_city_gesture_races.cjs').run({page,state,key,click,save,load,idle,fixture:process.env.TOTENGINE_CITY_OPEN_FIXTURE,saves:process.env.TOTENGINE_CLIENT_SAVES,out});
 // Human-phase reconnect preserves gameplay. The gesture-race suite above
 // separately checks a second tab continuing an authorized opponent round.
 const beforeReconnect=await (await page.request.get(origin+'/state')).json();
 const tab=await browser.newPage({viewport:{width:1024,height:768}});await tab.goto(origin);await tab.waitForFunction(()=>typeof frame!=='undefined'&&frame);
 const afterReconnect=await tab.evaluate(()=>frame);
 if(beforeReconnect.phase==='Human'&&(afterReconnect.phase!=='Human'||JSON.stringify(afterReconnect.draws)!==JSON.stringify(beforeReconnect.draws)))throw Error('human-phase reconnect changed the pending view');
 await tab.close();
 await browser.close();
})().catch(e=>{console.error(e);process.exit(1)});
