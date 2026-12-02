const {chromium}=require('playwright-core');
const {pathToFileURL}=require('url');
const path=require('path');
(async()=>{
 const mobile=process.argv.includes('mobile');
 const b=await chromium.launch({executablePath:process.env.CHROME_BIN || '/usr/bin/google-chrome',headless:true,args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
 try {
 const ctx=await b.newContext({viewport:mobile?{width:915,height:412}:{width:1200,height:820},hasTouch:mobile,isMobile:mobile,deviceScaleFactor:1});
 const page=await ctx.newPage();const issues=[],errors=[],network=[];
 page.on('request',req=>{if(/^https?:/.test(req.url()))network.push(req.url());});page.on('pageerror',e=>errors.push(e.message));page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,260));else if(m.type()==='warning')issues.push(m.text().slice(0,260));});
 await ctx.setOffline(true);await page.goto(pathToFileURL(path.resolve('dist/GAME-HUB-Offline.html')).href);
 await page.locator('#start').click();try{await page.waitForFunction(()=>document.body.dataset.scene==='hub',{},{timeout:16000});}catch(e){throw Error('boot '+JSON.stringify(issues)+' status '+await page.locator('#status').textContent());}
 async function click(x,y){const r=await page.locator('#glcanvas').boundingBox();const s=Math.min(r.width/1120,r.height/720);const px=r.x+(r.width-1120*s)/2+x*s,py=r.y+(r.height-720*s)/2+y*s;
 if(mobile) {const cdp=await ctx.newCDPSession(page);await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:px,y:py}]});await page.waitForTimeout(85);await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await cdp.detach();}else await page.mouse.click(px,py,{delay:75});await page.waitForTimeout(150);}
 async function scene(s){await page.waitForFunction(v=>document.body.dataset.scene===v,s,{timeout:6000});}
 await page.waitForTimeout(220);
 await page.screenshot({path:'target/hub-'+(mobile?'mobile':'web')+'.png'});
 await click(140,196); // solo
 await click(200,355);await scene('tutorial');await click(153,621);await scene('playing'); // Ur
 if(mobile){await page.locator('.p0 button').filter({hasText:/^A$/}).tap();}else await page.keyboard.press('KeyF');
 await page.waitForTimeout(350);await page.screenshot({path:'target/ur-'+(mobile?'mobile':'web')+'.png'});
 await page.locator('#pause').click();await scene('paused');await click(498,495);await scene('hub');
 await click(274,196); // 3P
 await click(202,354);await scene('tutorial');await click(153,621);await scene('playing');
 if(mobile && await page.locator('#controls .pad').count()!==3) throw Error('3P touch pads missing');
 await page.screenshot({path:'target/stones-'+(mobile?'mobile':'web')+'.png'});
 if(mobile){await page.locator('.p0 button').filter({hasText:/^A$/}).tap();await page.locator('.p1 button').filter({hasText:/^A$/}).tap();}else{await page.keyboard.press('KeyF');await page.keyboard.press('Enter');}
 await page.locator('#privacy').click();await page.waitForFunction(()=>document.querySelector('#policy').open);await page.locator('#close-policy').click();
 await scene('paused');await click(498,495);await scene('hub');
 await click(72,196); // All -> page 4, second card: Air Hockey
 for(let i=0;i<3;i++)await click(987,640);
 await click(553,354);await scene('tutorial');await click(153,621);await scene('playing');
 if(mobile && await page.locator('#controls .pad').count()!==2)throw Error('2P hockey pads missing');
 if(mobile){await page.locator('.p0 button').filter({hasText:'→'}).tap();}
 else {await page.keyboard.down('KeyD');await page.waitForTimeout(350);await page.keyboard.up('KeyD');}
 await page.waitForTimeout(500);
 if(mobile){
   const layout=await page.evaluate(()=>{
     const canvas=document.querySelector('#glcanvas'),box=canvas.getBoundingClientRect(),controls=document.querySelector('#controls').getBoundingClientRect();
     return {top:box.top,bottom:box.bottom,padTop:controls.top,padBottom:controls.bottom,screen:innerHeight,scroll:scrollY,buffer:canvas.height,css:canvas.clientHeight};
   });
   if(Math.abs(layout.top)>1 || layout.scroll>1 || Math.abs(layout.bottom-layout.padTop)>2 || layout.padBottom>layout.screen+2 || Math.abs(layout.buffer-layout.css)>1)
     throw Error('Canvas or touch controls clipped: '+JSON.stringify(layout));
 }
 await page.screenshot({path:'target/hockey-'+(mobile?'mobile':'web')+'.png'});
 // Follow the actual catalog pages on both desktop and a touch viewport.
 async function backToCatalog(){
   await page.locator('#pause').click();await scene('paused');
   await click(498,495);await scene('hub');
 }
 async function openGame(id,card,nextPage=false,modeX=0){
   await backToCatalog();
   if(nextPage)await click(987,640);
   await click(card,354);await scene('tutorial');
   await page.waitForFunction(v=>document.querySelector('#glcanvas').dataset.game===v,id);
   if(modeX)await click(modeX,127);
   await click(153,621);await scene('playing');
 }
 async function snap(id){
   await page.waitForTimeout(190);
   await page.screenshot({path:'target/'+id+'-'+(mobile?'mobile':'web')+'.png'});
 }
 const field=(x,y)=>click(80+x,107+y);
 await openGame('tank',908);
 if(mobile)await page.locator('.p0 button').filter({hasText:/^A$/}).tap();
 else{await page.keyboard.down('KeyF');await page.waitForTimeout(490);await page.keyboard.up('KeyF');}
 await snap('tank');
 await openGame('chess',200,true);
 await field(488,414);await field(488,295); // e2-e4
 await page.waitForTimeout(650);await snap('chess');
 await openGame('xiangqi',553);
 await field(469,362);await field(469,314); // central soldier across one intersection
 await page.waitForTimeout(650);await snap('xiangqi');
 await openGame('horses',908,false,825); // 3P
 await field(770,385);await page.waitForTimeout(430);await snap('horses');
 await openGame('market',200,true,898); // 4P
 await field(735,411);await page.waitForTimeout(1000);await field(735,411);await snap('market');
 // Play each advertised seat count through the lobby. In 2P, steer P1 out and verify the saved score.
 for(const seats of [4,3,2]){
   await openGame('sumo',553,false,[0,0,754,828,901][seats]);
   if(await page.locator('body').getAttribute('data-players')!==String(seats))throw Error('Wrong sumo seat count');
   if(mobile && await page.locator('#controls .pad').count()!==seats)throw Error('Missing sumo touch pads');
   if(seats===4){await snap('sumo');}
 }
 if(mobile){
   const box=await page.getByRole('button',{name:'P1 ←',exact:true}).boundingBox();
   const cdp=await ctx.newCDPSession(page);
   try{
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:box.x+box.width/2,y:box.y+box.height/2}]});
     await scene('end');
   }finally{await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await cdp.detach();}
 }else{
   await page.keyboard.down('KeyA');
   try{await scene('end');}finally{await page.keyboard.up('KeyA');}
 }
 const best=await page.evaluate(()=>JSON.parse(localStorage.getItem('game-hub.save.v1')).highscores['sumo:2']);
 if(best!==1)throw Error('Wrong 2P sumo high score: '+best);
 await click(510,310);await scene('playing');
 await backToCatalog();
 await click(72,196);
 const cards=[200,553,908];
 for (const [pageIndex, ids] of [
   ['pong','snake','fuse-yard'], ['ur','caro','stones'],
   ['tiles','echo','beacon'], ['hill'],
 ].entries()) {
   if (pageIndex) await click(987,640);
   for (const [slot,id] of ids.entries()) {
     if (id==='ur' || id==='stones') continue;
     await click(cards[slot],354);await scene('tutorial');
     await page.waitForFunction(v=>document.querySelector('#glcanvas').dataset.game===v,id);
     await click(153,621);await scene('playing');
     await backToCatalog();
   }
 }
 if(network.length)throw Error('Unexpected HTTP requests in portable game: '+network.join(', '));
 if(errors.length)throw Error('Runtime errors during play: '+errors.join(', '));
 console.log('offline',mobile?'mobile':'desktop','17 games, sumo 2–4P, pause, privacy, no HTTP requests',issues);
 }finally{await b.close();}
})().catch(e=>{console.error(e.message);process.exitCode=1;});
