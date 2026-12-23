// Browser half of tools/check_scenario_recovery.py (#371): real Chromium input
// against a running totplay. Usage: node ... ORIGIN save|load SLOT [NEXT]
const {chromium}=require('playwright');
(async()=>{
 const [origin,mode,slot,next]=process.argv.slice(2);
 const source='Original/Ph_Auto2.SAV';
 const browser=await chromium.launch({headless:true,args:['--no-sandbox'],executablePath:process.env.TOTENGINE_BROWSER_EXECUTABLE});
 const page=await browser.newPage({viewport:{width:1024,height:768}});
 await page.goto(origin);
 async function idle(){await page.waitForFunction(()=>typeof frame!=='undefined'&&frame&&!busy&&paintedRevision===frame.revision)}
 async function state(){await idle();return page.evaluate(()=>frame)}
 async function key(k){await idle();await page.keyboard.press(k);await idle()}
 async function fill(value){await idle();await page.locator('#entry').fill(value);await page.waitForFunction(v=>frame.entry?.value===v&&!busy,value);await idle()}
 const has=(f,t)=>f.draws.some(d=>d.kind==='text'&&d.text===t);
 async function click(label){
  const f=await state(),t=f.draws.find(d=>d.kind==='text'&&d.text===label);
  if(!t)throw Error('Missing '+label+' '+f.status);
  const rect=await page.locator('#game').boundingBox();
  await page.mouse.click(rect.x+(t.x+18)*rect.width/f.width,rect.y+(t.y+9)*rect.height/768);
  await idle();
 }
 async function save(name){await key('Control+s');await fill(name);await key('Enter')}
 // On the setup screen the focused directory field keeps Ctrl+L.
 async function load(name){await click('Load engine checkpoint');await fill(name);await key('Enter')}
 if(mode==='save'){
  await click('Open scenario (experimental)');
  for(let n=0;n<40&&!has(await state(),source);n++)await key('PageDown');
  await click(source);
  await key('Enter');
  await page.waitForFunction(()=>frame.phase==='Human');await idle();
  if(has(await state(),'Choose research')){await key('ArrowDown');await key('Enter');await page.waitForFunction(()=>frame.status==='research-set')}
  await save(slot);
 }else{
  await load(slot);
  await page.waitForFunction(()=>frame.phase==='Human',undefined,{timeout:10000}).catch(async()=>{const f=await state();throw Error('load failed: '+f.phase+' '+f.status)});await idle();
  await save(next);
 }
 console.log((await state()).status);
 await browser.close();
})().catch(e=>{console.error(e.message);process.exit(1)});
