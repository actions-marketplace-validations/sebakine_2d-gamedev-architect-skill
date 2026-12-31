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
 assert.equal(await page.locator('section a').count(),29);
 await page.click('.gallery a:nth-child(2)');
 await page.waitForFunction(()=>document.querySelector('#scene').naturalWidth===1280 && document.querySelector('#scene').complete);
 assert.match(await page.locator('#full').getAttribute('href'),/entrance.png$/);
 assert.equal(await page.locator('.gallery [aria-current]').count(),1);
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{value:{writeText:async value=>{window.lastCopy=value}}}));
 await page.locator('#copy-install').click();
 assert.match(await page.evaluate(()=>window.lastCopy), /npx skills add sebakine\/2d-gamedev-architect-skill/);
 await page.locator('.snippet button').first().click();
 assert.match(await page.evaluate(()=>window.lastCopy), /Use GDA \/debug/);
 await page.click('#lang');
 await page.waitForURL('**/es.html');
 await page.fill('input','nivel');
 assert.equal(await page.locator('section a:visible').count(),1);
 await page.fill('input','diagnostico');
 assert.equal(await page.locator('section a:visible').count(),1);
 await page.fill('input','absent-route');
 assert.ok(await page.locator('#empty').isVisible());
 await page.fill('input','');
 assert.equal(await page.locator('section a:visible').count(),29);
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{value:undefined}));
 await page.locator('.snippet button').first().click();
 assert.match(await page.evaluate(()=>window.getSelection().toString()),/Usa GDA/);
 await page.waitForFunction(()=>document.querySelector('.snippet button').textContent==='Copiado' || document.querySelector('.snippet button').textContent==='Copia manual');
 assert.equal(await page.locator('a[href*="examples/"]').count(),0);
 // scrollbar-gutter: stable can reserve space even when clientWidth includes it.
 for(const width of [320,375,768,850,1280,375]){
   await page.setViewportSize({width,height:740});
   const [viewport,available,content]=await page.evaluate(()=>
     [window.innerWidth,document.documentElement.offsetWidth,document.documentElement.scrollWidth]);
   assert.equal(viewport,width);
   assert.equal(content,available,`Horizontal overflow at ${width}px`);
 }
 assert.equal(await page.locator('img').evaluateAll(images=>images.every(img=>img.naturalWidth>0)),true);
 const plain=await browser.newPage({javaScriptEnabled:false});
 for(const [path,lang] of [['','en'],['es.html','es']]){
   await plain.goto(base+path);
   assert.equal(await plain.locator('html').getAttribute('lang'),lang);
   assert.equal(await plain.locator('#cards a:visible').count(),29);
   assert.equal(await plain.locator('#search').isVisible(),false);
   assert.equal(await plain.locator('.gallery a').count(),3);
   const meta=JSON.parse(await plain.locator('script[type="application/ld+json"]').textContent());
   assert.equal(meta.inLanguage,lang);
   assert.equal(meta.url,await plain.locator('link[rel="canonical"]').getAttribute('href'));
   assert.equal(meta.image,await plain.locator('meta[property="og:image"]').getAttribute('content'));
   assert.equal(meta.downloadUrl,await plain.locator('.primary').getAttribute('href'));
   assert.equal(await plain.locator('link[hreflang]').count(),3);
   const paths=await plain.locator('#guides .guide-link, #guides .studies a').evaluateAll(links=>links.map(a=>a.href));
   assert.equal(paths.length,15);
   for(const url of paths){
     const response=await plain.goto(url);
     assert.equal(response.status(),200);
     assert.equal(await plain.locator('html').getAttribute('lang'),lang);
     assert.equal(await plain.locator('article ol li').count(),3);
     assert.ok(await plain.locator('blockquote').isVisible());
     assert.equal(await plain.locator('button#copy').isVisible(),false);
     assert.equal(await plain.locator('#lang').getAttribute('hreflang'),lang==='es'?'en':'es');
     await plain.setViewportSize({width:320,height:740});
     assert.equal(await plain.evaluate(()=>document.documentElement.scrollWidth),await plain.evaluate(()=>document.documentElement.offsetWidth),url);
   }
 }
 await page.goto(base+'gemini-cli/');
 await page.click('#lang');
 await page.waitForURL('**/es/gemini-cli/');
 await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>{window.promptCopy=text}}}));
 await page.click('#copy');
 assert.match(await page.evaluate(()=>window.promptCopy),/Usa GDA \/pitch/);
 await page.click('.guide-next');
 await page.waitForURL('**/es/godot/');
 assert.deepEqual(errors,[]);
 }finally{if(browser)await browser.close();server.kill()}
})().catch(err=>{console.error(err);process.exitCode=1});
