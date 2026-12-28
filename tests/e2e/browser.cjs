const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const base='http://127.0.0.1:18322/';
(async()=>{
 const server=spawn('python',['-m','http.server','18322','--bind','127.0.0.1','--directory','dist/site']);
 let browser;
 try{
 browser=await chromium.launch({channel:'chrome'});
 const page=await browser.newPage({viewport:{width:960,height:720}});
 const errors=[];
 page.on('pageerror',err=>errors.push(err.message));
 page.on('requestfailed',req=>errors.push(req.url()));
 await page.goto(base);
 await page.waitForSelector('section a');
 assert.equal(await page.locator('section a').count(),23);
 await page.click('button');
 await page.fill('input','nivel');
 assert.equal(await page.locator('section a').count(),1);
 await page.fill('input','');
 if(process.env.CAPTURE)await page.screenshot({path:'assets/overview.png'});
 for(const name of ['phaser-arcade','kaplay-mobile']){
 await page.goto(base+'examples/'+name+'/');
 await page.waitForTimeout(1900);
 const canvas=page.locator('canvas');
 const box=await canvas.boundingBox();
 assert.ok(box && box.height>=390,name);
 await canvas.click({position:{x:150,y:215}});
 await page.keyboard.press('ArrowLeft');
 const frame=await canvas.screenshot();
 assert.ok(frame.length>1200);
 console.log(name,frame.length,errors);
 if(process.env.CAPTURE)require('fs').writeFileSync('assets/'+name+'.png',frame);
 }
 assert.deepEqual(errors,[]);
 }finally{if(browser)await browser.close();server.kill()}
})().catch(err=>{console.error(err);process.exitCode=1});
