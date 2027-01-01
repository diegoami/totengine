// Plays The Fall of Rome beside the West Roman program in the browser client, as a person would: the plan of the day is
// dragged, made a strip, closed and brought back; the program plays one turn, then until it is stopped, and is stopped.
// Fails when the page reports an error, something does not come, or the program orders anything while the list is closed.
//
// The screenshots show the original's art: they go to OUT, which must lie outside the repository.
//
// CIVTOT_HOME=... node tools/check_let_it_play.cjs OUT [TOTPLAY] [TURN] [TITLE]    (TITLE: another scenario with a partner)
const {chromium}=require('playwright');
const {spawn}=require('child_process');
const fs=require('fs'),os=require('os'),path=require('path');
const [out,totplay='target/release/totplay',last='2',title='Fall of the Roman Empire']=process.argv.slice(2);
if(!out||!process.env.CIVTOT_HOME){console.error('usage: CIVTOT_HOME=... node tools/check_let_it_play.cjs OUT [TOTPLAY] [TURN]');process.exit(2)}
const repo=path.resolve(__dirname,'..');
if((path.resolve(out)+path.sep).startsWith(repo+path.sep)){console.error('OUT must lie outside the repository');process.exit(2)}
fs.mkdirSync(out,{recursive:true});
const home=fs.mkdtempSync(path.join(os.tmpdir(),'let-it-play-'));
const port=8790+process.pid%200,origin='http://127.0.0.1:'+port;
const server=spawn(path.resolve(totplay),['--no-open','--port='+port],{env:{...process.env,TOTENGINE_SAVES:path.join(home,'saves')},stdio:'ignore'});
const problems=[];
(async()=>{
 for(let n=0;n<60;n++){try{if((await fetch(origin+'/state')).ok)break}catch{}await new Promise(r=>setTimeout(r,250))}
 const browser=await chromium.launch({headless:true,args:['--no-sandbox']});
 const page=await browser.newPage({viewport:{width:1366,height:768}});
 page.on('pageerror',e=>problems.push('page: '+e.message));
 await page.goto(origin);
 const has=label=>page.evaluate(l=>frame.draws.some(d=>(d.text??(d.parts||[]).map(p=>p.text).join('')).includes(l)),label);
 const until=async(label,timeout=90000)=>{
  for(const end=Date.now()+timeout;Date.now()<end;){if(await has(label))return;await page.waitForTimeout(50)}
  throw Error('"'+label+'" never comes: '+await page.evaluate(()=>frame.status));
 };
 const at=async(x,y)=>{const r=await page.locator('#game').boundingBox(),w=await page.evaluate(()=>frame.width);return [r.x+x*r.width/w,r.y+y*r.height/768]};
 // The last one: a title above may have the same words as the card below.
 const click=async label=>{
  await until(label);
  // A question takes no click in its first third of a second.
  await page.waitForTimeout(450);
  const t=await page.evaluate(l=>frame.draws.findLast(d=>d.kind==='text'&&d.text.includes(l)),label);
  if(!t)throw Error('no key "'+label+'"');
  await page.mouse.click(...await at(t.x+5,t.y+6));await page.waitForTimeout(250);
 };
 // The keys drawn as shapes: by their place in the panel, from the frame's own sprites.
 const shape=async kind=>{
  const d=await page.evaluate(k=>frame.draws.find(d=>d.kind==='sprite'&&d.sprite.startsWith('overview-shape-'+k+'-')),kind);
  if(!d)throw Error('no '+kind);
  await page.mouse.click(...await at(d.x+d.w/2,d.y+d.h/2));await page.waitForTimeout(250);
 };
 const shot=name=>page.screenshot({path:path.join(out,name+'.png')});
 const edge=()=>page.evaluate(()=>frame.hand?.list_edge);
 const gold=()=>page.evaluate(()=>frame.draws.find(d=>d.kind==='text'&&/ gold · /.test(d.text))?.text);
 await page.bringToFront();
 // The page reports its width first, and the cards move with it.
 await page.waitForFunction(()=>typeof frame!=='undefined'&&frame&&frame.width===wantedWidth()&&!busy);await page.waitForTimeout(500);
 await click(title);await click('Play together');
 // What the game asks before the first day: no, and the word given back over the game's own box; then yes.
 for(const end=Date.now()+90000;!await has('Do what is ticked')&&!await has('Shall I?');await page.waitForTimeout(50))if(Date.now()>end)throw Error('neither list nor question');
 if(await has('Shall I?')){await click('No');await click('Let it propose');await until('Shall I?');await click('Yes')}
 await until('Do what is ticked');await page.waitForTimeout(500);
 const before=await gold(),e=await edge();
 const [x,y]=await at(e[0]+3,e[1]+200);
 await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x+50,y,{steps:5});await page.mouse.up();await page.waitForTimeout(600);
 const now=await edge();
 if(Math.abs(now[0]-e[0]-50)>2)throw Error('the edge went from '+e[0]+' to '+now[0]);
 if(!/"list":[1-9]/.test(fs.readFileSync(path.join(home,'enhancements.json'),'utf8')))throw Error('the width is not kept');
 await shot('1-list');
 await click('»');if(await edge())throw Error('no strip');await shot('2-strip');
 await click('«');await until('Do what is ticked');
 await click('×');await until('Show the plan');await page.waitForTimeout(1500);await shot('3-closed');
 if(await gold()!==before)throw Error('something was done while the list was closed');
 await click('Plan of the day');await until('Do what is ticked');
 await shape('gear');await shot('4-configure');await click('This turn');await click('Done [Esc]');
 await shape('off');await until('moves');await shot('5-plays');
 // Standing still, a step, and back.
 await shape('pause');await page.waitForTimeout(600);
 await shape('next');await page.waitForTimeout(600);await shape('back');await until('1 move back');await shot('6-back');
 // The slider's knob to the far end: at once.
 const knob=await page.evaluate(()=>frame.hand.slides[0].place);
 const [kx,ky]=await at(knob[0]+30,knob[1]+12),[tx]=await at(knob[0]+knob[2]-4,0);
 await page.mouse.move(kx,ky);await page.mouse.down();await page.mouse.move(tx,ky,{steps:5});await page.mouse.up();
 await until('At once');await shape('play');
 await until('All of this turn is done');await shot('7-turn-done');
 await shape('gear');await click('Until I stop it');await click('Done [Esc]');
 await shape('off');
 await page.waitForFunction(t=>frame.turn>=t,Number(last),{timeout:120000});
 await shape('on');
 await page.waitForFunction(()=>!frame.plays_on,null,{timeout:15000}).catch(()=>{throw Error('it goes on')});
 await shot('8-stopped');
 await browser.close();
})().catch(e=>problems.push(e.message)).finally(()=>{
 server.kill();fs.rmSync(home,{recursive:true,force:true});
 if(problems.length){console.error(problems.join('\n'));process.exit(1)}
 console.log('ok: the list is sized and closed, and the program plays and is stopped; pictures in '+out);
});
