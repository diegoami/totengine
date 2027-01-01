// Watches an installed scenario play itself in the browser client, as a person would: Open scenario,
// the file, "Watch", then pause, a step, the speeds, another side's map,
// and on to the turn asked for. Fails when the page reports an error or the game stands still.
//
// The screenshots show the original's art: they go to OUT, which must lie outside the repository.
//
// CIVTOT_HOME=... node tools/check_watch_browser.cjs OUT [TOTPLAY] [SCENARIO] [SEED] [TURN] [own|original]
const {chromium}=require('playwright');
const {spawn}=require('child_process');
const fs=require('fs'),os=require('os'),path=require('path');
const [out,totplay='target/release/totplay',scenario='FallRome/ROMFALL.scn',seed='7',last='3',bot='own']=process.argv.slice(2);
if(!out||!process.env.CIVTOT_HOME){console.error('usage: CIVTOT_HOME=... node tools/check_watch_browser.cjs OUT [TOTPLAY] [SCENARIO] [SEED] [TURN] [own|original]');process.exit(2)}
const repo=path.resolve(__dirname,'..');
if((path.resolve(out)+path.sep).startsWith(repo+path.sep)){console.error('OUT must lie outside the repository');process.exit(2)}
fs.mkdirSync(out,{recursive:true});
const saves=fs.mkdtempSync(path.join(os.tmpdir(),'watch-saves-'));
const port=8790+process.pid%200,origin='http://127.0.0.1:'+port;
const server=spawn(path.resolve(totplay),['--no-open','--port='+port],{env:{...process.env,TOTENGINE_SAVES:saves},stdio:'ignore'});
const problems=[];
(async()=>{
 for(let n=0;n<60;n++){try{if((await fetch(origin+'/state')).ok)break}catch{}await new Promise(r=>setTimeout(r,250))}
 const browser=await chromium.launch({headless:true,args:['--no-sandbox']});
 const page=await browser.newPage({viewport:{width:1366,height:768},deviceScaleFactor:Number(process.env.WATCH_SCALE||1)});
 page.on('pageerror',e=>problems.push('page: '+e.message));
 await page.goto(origin);
 const settled=()=>page.waitForFunction(()=>typeof frame!=='undefined'&&frame&&!busy&&paintedRevision===frame.revision,null,{timeout:60000});
 const state=()=>page.evaluate(()=>frame);
 const texts=async()=>(await state()).draws.filter(d=>d.kind==='text').map(d=>d.text);
 const click=async label=>{
  const f=await state(),t=f.draws.find(d=>d.kind==='text'&&d.text.includes(label));
  if(!t)throw Error('no "'+label+'": '+(await texts()).join(' | ').slice(0,1500));
  const r=await page.locator('#game').boundingBox();
  await page.mouse.click(r.x+(t.x+12)*r.width/f.width,r.y+(t.y+8)*r.height/768);
 };
 const until=(what,test,arg,timeout=60000)=>page.waitForFunction(test,arg,{timeout}).catch(async()=>{throw Error(what+': '+(await state()).status+' | '+await page.evaluate(()=>error.textContent))});
 const shot=name=>page.screenshot({path:path.join(out,name+'.png')});
 await page.bringToFront();await settled();
 // The page reports its width first, and the buttons move with it.
 await until('the width',()=>frame.width===wantedWidth()&&!busy);await settled();
 await click('Options');await settled();await click('Generated seed');await settled();await page.locator('#entry').fill(seed);
 await until('seed',s=>frame.entry?.value===s&&!busy,seed);
 await click('Open scenario');await settled();
 for(let n=0;n<40&&!(await texts()).includes(scenario);n++){await page.keyboard.press('PageDown');await settled()}
 await click(scenario);await settled();await shot('1-start-box');
 // Who plays has its place on the box's own page of options.
 if(bot==='own'){await click('More options');await settled();for(let n=0;n<2;n++){await click('Opponents: ');await settled()}await click('Done [Enter]');await settled()}
 // Beside a partner the third card shows that one alone, and a link has the computer play every side.
 if((await texts()).some(t=>t.endsWith(' play every side')))await click(' play every side');
 else await page.evaluate(()=>{const t=frame.draws.filter(d=>d.kind==='text'&&d.text==='Watch').pop();return [t.x,t.y,frame.width]}).then(async([x,y,w])=>{const r=await page.locator('#game').boundingBox();await page.mouse.click(r.x+(x+8)*r.width/w,r.y+(y+8)*r.height/768)});
 await until('the game begins',()=>frame.watching&&frame.turn!==null);
 await page.waitForTimeout(6000);await shot('2-normal');
 // Pause holds the picture, a step moves it.
 await page.keyboard.press(' ');await until('paused',()=>frame.status==='Paused.'&&!frame.advancing);
 const still=(await state()).revision;await page.waitForTimeout(600);
 if((await state()).revision!==still)problems.push('it moves while paused');
 await page.keyboard.press('s');await until('a step',r=>frame.revision>r&&frame.status.startsWith('One step'),still);await shot('3-step');
 await page.keyboard.press('v');await until('another side',()=>frame.status.startsWith('The map as'));await settled();await shot('4-one-side');
 for(let n=0;n<8&&(await state()).status!=='The whole map.';n++){const r=(await state()).revision;await page.keyboard.press('v');await until('the next side',x=>frame.revision>x,r)}
 // Only the map, for a film, at two sizes; and back.
 await page.keyboard.press('h');await until('the film picture',()=>frame.film&&frame.status.startsWith('Only the map'));await settled();await shot('4-film');
 await page.setViewportSize({width:1920,height:1080});await page.waitForTimeout(500);await settled();await shot('4-film-1080');
 await page.setViewportSize({width:1366,height:768});await page.waitForTimeout(500);await settled();
 await page.keyboard.press('h');await until('the controls',()=>!frame.film);await settled();
 // The strip's buttons work while the pictures change.
 await click('Fast [3]');await until('fast',()=>frame.status==='Speed: Fast.');
 await page.waitForTimeout(3000);await shot('5-fast');
 await page.keyboard.press('4');await until('fastest',()=>frame.status==='Speed: Fastest.');
 const begun=Date.now();
 await until('turn '+last,t=>frame.turn>=t,Number(last),600000);
 console.log('turn',(await state()).turn,'after',((Date.now()-begun)/1000).toFixed(1),'s at the fastest speed');
 if(Number(last)>=111){await shot('6-result');console.log((await texts()).filter(t=>/Objectives|Victory|Defeat|Stalemate|Score|Counted|major/.test(t)).join('\n'));
  // The result stays until it is answered.
  await page.waitForTimeout(3000);if((await state()).turn>111)problems.push('it plays on behind the result');
  await page.keyboard.press('Enter');
  await until('it plays on',()=>frame.turn>=113,null,120000);await shot('7-after')}
 const shown=await page.evaluate(()=>error.style.display==='block'?error.textContent:'');
 if(shown)problems.push('shown: '+shown);
 await browser.close();
})().catch(e=>problems.push(e.message)).finally(()=>{
 server.kill();fs.rmSync(saves,{recursive:true,force:true});
 if(problems.length){console.error(problems.join('\n'));process.exit(1)}
 console.log('watching works; screenshots in',out);
});
