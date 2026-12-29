const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const base='http://127.0.0.1:18322/';
(async()=>{
 const server=spawn('python',['-m','http.server','18322','--bind','127.0.0.1','--directory','dist/public']);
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
 await page.click('#lang');
 await page.waitForURL('**/es.html');
 await page.fill('input','nivel');
 assert.equal(await page.locator('section a:visible').count(),1);
 await page.fill('input','');
 assert.equal(await page.locator('a[href*="examples/"]').count(),0);
 await page.setViewportSize({width:375,height:740});
 assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),375);
 assert.equal(await page.locator('img').evaluate(img=>img.naturalWidth>0),true);
 assert.deepEqual(errors,[]);
 }finally{if(browser)await browser.close();server.kill()}
})().catch(err=>{console.error(err);process.exitCode=1});
