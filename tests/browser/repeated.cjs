// stress the same tab, measuring only after a complete frame and a garbage collection
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,serve,game}=require('./runtime.cjs')
const {min,max}=require('./academy.cjs')
const {outline}=require('./fixture.cjs')
const {edit}=require('./restore.cjs')
const {store,frames}=require('./saves.cjs')
const {ready3d,enter,rerun}=require('./terrain.cjs')
const {count}=require('./brush.cjs')
const {box}=require('./box.cjs')
const {check,apply}=require('./wand.cjs')
const {tab}=require('./raw.cjs')
const {processMemory}=require('./memory.cjs')

const rounds=Number(process.env.ROUNDS||36)
const editing=process.env.EDIT==='1'
const tabs=process.env.TABS==='1'
assert.ok(!tabs||!editing,'Choose either TABS or EDIT')
assert.ok(Number.isInteger(rounds)&&rounds>0)

async function scrub(page){
    await button(page,'Layers').click()
    await page.getByRole('slider').evaluate(async slider=>{
        for(const layer of [45,112,12,95,167,230,8,90,25,80]){
            slider.value=String(layer)
            slider.dispatchEvent(new Event('input',{bubbles:true}))
            await new Promise(resolve=>requestAnimationFrame(resolve))
            if(Number(document.querySelector('canvas').dataset.layer)!==layer)throw Error('Stale cut '+layer)
        }
    })
    await frames(page)
}

async function icons(page,n){
    await page.waitForFunction(count=>{
        const imgs=Array.from(document.querySelectorAll('.item-rows img'))
        return imgs.length===count&&imgs.every(img=>img.naturalWidth===64)
    },n)
}

async function materials(page){
    await button(page,'Materials').click()
    if(await tab(page).getAttribute('aria-selected')==='true')await tab(page,'Blocks').click()
    await icons(page,251)
    await tab(page).click()
    await icons(page,93)
    assert.match(await page.getByRole('tabpanel').innerText(),/170,800/)
    await page.keyboard.press('Escape')
}

async function editingCycle(page,saved){
    await edit(page,saved.name)
    const before=await count(page)
    await Promise.all([page.waitForResponse('**/terrain/1/result'),rerun(page)])
    await ready3d(page)
    assert.equal(await count(page),before)
    await button(page,'Box').click()
    await box(page,[677,201,1204])
    await check(page,1)
    await apply(page)
    assert.equal(await count(page),before-1)
    await button(page,'Undo').click()
    assert.equal(await count(page),before)
    const revision=await store(page)
    assert.equal(revision.id,saved.id)
    assert.notEqual(revision.token,saved.token)
    await materials(page)
    await scrub(page)
    return revision
}

async function cropCycle(page){
    await button(page,'Continue').click()
    await game(page)
    await ready3d(page)
    await page.mouse.click(640,446)
    await page.locator('.pick-label').waitFor()
    assert.match(await page.locator('.pick-label').innerText(),/X 677 · Y 201 · Z 1204/)
    await button(page,'Preview').click()
    await scrub(page)
    await button(page,'← Back').click()
    await ready3d(page)
}

test(async({dir,pageFor})=>{
    if(!process.env.BLUECRAFTING_JAR||!process.env.BLUECRAFTING_WORLD)throw Error('Set BLUECRAFTING_WORLD and BLUECRAFTING_JAR')
    await serve({BLUECRAFTING_DATA_DIR:join(dir,'db')},async server=>{
        const page=await pageFor()
        const cdp=await page.context().browser().newBrowserCDPSession()
        const dev=await page.context().newCDPSession(page)
        let saved,world,requests=0,warm
        page.on('request',req=>{if(req.url().endsWith('/game/icons'))requests++})
        if(editing||tabs){
            await enter(page,min,max)
            await ready3d(page)
            saved=await store(page)
            if(editing)await button(page,'Library').click()
        }else{
            await button(page,'Open a world').click()
            await ready(page)
            await outline(page,min,max)
            world=await page.locator('main').getAttribute('data-world')
        }
        console.log(tabs?'Same guide, both tabs repeatedly':editing?'Library edit, detect, remove, undo, save, 251 items, 93 resources and 10 cuts':'Full crop from map, pick and 10 cuts')
        for(let i=1;i<=rounds;i++){
            const start=performance.now()
            if(tabs)await materials(page)
            else if(editing)saved=await editingCycle(page,saved)
            else await cropCycle(page)
            if(tabs||editing){
                if(i===1){
                    assert.ok(requests>0)
                    warm=requests
                }
                assert.equal(requests,warm,'already loaded pictures were requested again')
            }
            await frames(page)
            const elapsed=Math.round(performance.now()-start)
            await dev.send('HeapProfiler.collectGarbage')
            const {nodes,jsEventListeners}=await dev.send('Memory.getDOMCounters')
            const {usedSize,backingStorageSize}=await dev.send('Runtime.getHeapUsage')
            const wasm=await page.evaluate(async()=>{
                const client=await import('/pkg/bluecrafting_web.js')
                return (await client.default()).memory.buffer.byteLength
            })
            const rss=await processMemory(cdp,server)
            console.log(JSON.stringify({i,elapsed,nodes,jsEventListeners,usedSize,backingStorageSize,wasm,rss}))
            if(tabs)continue
            if(editing){
                await button(page,'Library').click()
                await button(page,saved.name).waitFor()
            }else{
                await button(page,'← Back').click()
                await ready(page)
                assert.equal(await page.locator('main').getAttribute('data-world'),world)
            }
        }
        await dev.detach()
        await cdp.detach()
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
