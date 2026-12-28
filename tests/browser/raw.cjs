const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {harbor,preview,layer}=require('./harbor.cjs')
const {expected,list}=require('./materials.cjs')
const {shot,frames}=require('./saves.cjs')
const {box}=require('./box.cjs')
const {check,apply}=require('./wand.cjs')

const plans=[
    {Cobblestone:138,Coal:16,Sand:9,'Oak Log':2},
    {Cobblestone:22,'Oak Log':2},
    {Cobblestone:24,Coal:3},
    {Cobblestone:16,Sand:9,Coal:4},
    {Cobblestone:32,Coal:4},
    {Cobblestone:24,Coal:3},
    {Cobblestone:28,Coal:4},
]
const tab=(page,name='Raw resources')=>page.getByRole('tab',{name,exact:true})
async function verify(page,want){
    await list(page,want)
    const panel=page.getByRole('tabpanel',{name:'Raw resources'})
    assert.ok(await panel.isVisible())
    const labels=await panel.locator('.item-rows li').evaluateAll(rows=>rows.map(r=>{
        if(r.children.length!==3||!r.children[0].matches('img[alt=""]'))throw Error('Unexpected item row')
        return r.children[1].innerText
    }))
    assert.deepEqual(labels,Object.keys(want))
    assert.doesNotMatch(await panel.innerText(),/recipe|stack|fuel|leftover|craft|batch/i)
    assert.ok(await panel.evaluate(el=>el.scrollWidth===el.clientWidth))
}
module.exports={tab,plans,verify}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    harbor(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const blocks=tab(page,'Blocks'),raw=tab(page)
        const launch=button(page,'Materials')
        const scope=button(page,'This layer'),whole=button(page,'Whole build')
        const requests=[]
        page.on('request',r=>{if(r.url().endsWith('/materials'))requests.push(r.postDataJSON())})
        await page.setViewportSize({width:1440,height:900})
        await preview(page)
        await button(page,'Layers').click()
        await layer(page,1)
        await launch.click()
        await list(page,expected[1])
        let coal=0,stone=0
        for(let n=1;n<=6;n++){
            await layer(page,n)
            await list(page,expected[n])
            const before=requests.length
            await raw.click()
            await verify(page,plans[n])
            assert.equal(await scope.getAttribute('aria-pressed'),'true')
            assert.equal(before,requests.length)
            const read=name=>page.locator('.item-rows li').filter({hasText:name}).locator('span').last().innerText()
            if(n>1)coal+=Number(await read('Coal'))
            stone+=Number(await read('Cobblestone'))
            await frames(page)
            await shot(page,'raw-layer-'+n)
            await whole.click()
            await verify(page,plans[0])
            assert.equal(await whole.getAttribute('aria-pressed'),'true')
            if(n===4)await shot(page,'raw-whole')
            await blocks.click()
            await list(page,expected[0])
            assert.equal(await whole.getAttribute('aria-pressed'),'true')
            await scope.click()
            await list(page,expected[n])
        }
        assert.deepEqual([coal,stone],[18,146])
        await blocks.press('ArrowRight')
        await verify(page,plans[6])
        assert.ok(await raw.evaluate(el=>el===document.activeElement))
        await shot(page,'raw-focus')
        await raw.press('Home')
        await list(page,expected[6])
        await blocks.press('End')
        await verify(page,plans[6])
        await raw.press('Tab')
        assert.ok(await page.getByRole('tabpanel').evaluate(el=>el===document.activeElement))
        await page.keyboard.press('Escape')
        await raw.waitFor({state:'hidden'})
        assert.ok(await launch.evaluate(el=>el===document.activeElement))
        await launch.click()
        await verify(page,plans[6])

        // stall one scope change, then change tab and layer before its reply
        let resume,signal
        const paused=new Promise(r=>signal=r),hold=new Promise(r=>resume=r)
        await page.route('**/materials',async route=>{
            const response=await route.fetch()
            signal()
            await hold
            await route.fulfill({response})
        },{times:1})
        await layer(page,3)
        await paused
        await page.getByText('Updating…',{exact:true}).waitFor()
        await shot(page,'raw-updating')
        await blocks.click()
        await page.getByText('Counting…',{exact:true}).waitFor()
        assert.equal(await page.locator('.item-rows li').count(),0)
        await raw.click()
        assert.ok(await page.getByText('Updating…',{exact:true}).isHidden())
        await shot(page,'raw-counting')
        await layer(page,4)
        await verify(page,plans[4])
        await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/materials')),
            Promise.resolve().then(resume),
        ])
        await frames(page)
        await verify(page,plans[4])
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await shot(page,'raw-small')
        await whole.click()
        await verify(page,plans[0])
        const before=requests.length
        await layer(page,1)
        await button(page,'View options').click()
        await page.getByLabel('Lower layers',{exact:true}).selectOption('hidden')
        await button(page,'View options').click()
        await page.mouse.move(493,380)
        await page.mouse.down()
        await page.mouse.move(598,306,{steps:10})
        await page.mouse.up()
        await button(page,'Complete model').click()
        await frames(page)
        await verify(page,plans[0])
        assert.equal(before,requests.length)
        await shot(page,'raw-model')
        await page.route('**/materials',r=>r.fulfill({status:503,body:'The selection changed. Reopen Materials.'}),{times:1})
        await scope.click()
        await button(page,'Retry').waitFor()
        await shot(page,'raw-retry')
        await button(page,'Retry').click()
        await verify(page,plans[1])
        await button(page,'Layers').click()
        await layer(page,4)
        await verify(page,plans[4])
        await button(page,'← Back').click()
        await button(page,'Box').click()
        await box(page,[0,3,0],[6,3,5])
        await check(page,22)
        await apply(page)
        await button(page,'Preview').click()
        await launch.click()
        await page.getByText('No items in this scope.',{exact:true}).waitFor()
        assert.equal(await raw.getAttribute('aria-selected'),'true')
        await shot(page,'raw-empty')
        await whole.click()
        await verify(page,{Cobblestone:110,Coal:13,Sand:9,'Oak Log':2})
        await shot(page,'raw-edited')
        await button(page,'← Back').click()
        await button(page,'Undo').click()
        await button(page,'Preview').click()
        await launch.click()
        await verify(page,plans[0])
        assert.equal(await page.locator('canvas').count(),1)
        await page.close()
        console.log('Both tabs at each scope and layer, 138 vs 146 cobblestone, 16 vs 18 coal, keyboard, stale reply, retry, edit and undo passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
