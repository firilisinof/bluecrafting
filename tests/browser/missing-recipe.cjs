const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {preview,block,min,max,layer}=require('./harbor.cjs')
const {list,expected}=require('./materials.cjs')
const {plans,tab,verify}=require('./raw.cjs')
const {shot,frames}=require('./saves.cjs')

// remove the model and all table and cutter routes for the same block in a temporary data copy
function incomplete(jar){
    execFileSync('python3',['-c',`import sys,zipfile,json
with zipfile.ZipFile(sys.argv[1]) as a, zipfile.ZipFile(sys.argv[2],"w") as b:
 for name in a.namelist():
  if not name.endswith(('.json','.png')):continue
  if '/models/' in name and name.endswith('/chiseled_stone_bricks.json'):continue
  if '/recipe/' in name and json.loads(a.read(name)).get('result',{}).get('id')=='minecraft:chiseled_stone_bricks':continue
  b.writestr(name,a.read(name))`,process.env.BLUECRAFTING_JAR,jar])
}

function extra(folder){
    save(folder,{min,max,name:'Harbor Gate',block:(x,y,z)=>x===3&&z===5&&y===5?'chiseled_stone_bricks':block(x,y,z)})
}
module.exports={incomplete,extra}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),jar=join(dir,'partial.jar')
    incomplete(jar)
    extra(folder)
    const unknown={'Chiseled Stone Bricks':'?'}
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_JAR:jar,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const blocks=tab(page,'Blocks'),raw=tab(page)
        await page.setViewportSize({width:1440,height:900})
        await preview(page)
        await button(page,'Materials').click()
        await list(page,{...expected[0],'Chiseled Stone Bricks':1})
        let signal,resume
        const held=new Promise(r=>signal=r),released=new Promise(r=>resume=r)
        await page.route('**/game/icons',async route=>{
            signal()
            await released
            await route.fulfill({status:503,body:'The pictures could not be read.'})
        },{times:1})
        await raw.click()
        await held
        await blocks.click()
        await list(page,{...expected[0],'Chiseled Stone Bricks':1})
        await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/game/icons')),
            Promise.resolve().then(resume),
        ])
        await frames(page)
        assert.ok(await button(page,'Retry').isHidden())
        await page.route('**/game/icons',r=>r.fulfill({status:503,body:'The pictures could not be read.'}),{times:1})
        await raw.click()
        await button(page,'Retry').waitFor()
        const mark=page.getByRole('img',{name:'No known recipe'})
        assert.equal(await mark.innerText(),'?')
        assert.equal(await page.locator('.item-rows li').count(),5)
        const row=await page.locator('.item-rows li').first().boundingBox()
        const retry=await button(page,'Retry').boundingBox()
        assert.ok(row.y-retry.y-retry.height>=8)
        await shot(page,'raw-icon-failure')
        await button(page,'Retry').click()
        await verify(page,{...plans[0],...unknown})
        assert.equal(await mark.count(),1)
        await frames(page)
        await shot(page,'unknown-whole')
        await button(page,'Layers').click()
        await layer(page,6)
        await button(page,'This layer').click()
        await verify(page,{...plans[6],...unknown})
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await shot(page,'unknown-small')
        await layer(page,5)
        await verify(page,plans[5])
        assert.equal(await mark.count(),0)
        await layer(page,6)
        await blocks.click()
        await list(page,{...expected[6],'Chiseled Stone Bricks':1})
        await raw.click()
        await verify(page,{...plans[6],...unknown})
        assert.equal(await mark.count(),1)
        await page.close()
        console.log('Missing recipe and model gave one ? at both scopes, known totals intact. Switched away from a delayed icon failure and retried a current failure')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
