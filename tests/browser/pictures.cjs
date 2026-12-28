// distinguish pictures reused across guides from replies belonging to a closed guide
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {frames}=require('./saves.cjs')
const {create,samples,card}=require('./library.cjs')
const {view}=require('./manage.cjs')
const {list,expected}=require('./materials.cjs')
const {tab,plans,verify}=require('./raw.cjs')

async function open(page){
    await card(page,'Harbor Gate').locator('.thumbnail').click()
    await view(page)
    await button(page,'Materials').click()
}

async function pictures(page){
    const read=()=>page.locator('.item-rows img').evaluateAll(imgs=>imgs.map(img=>img.src))
    await open(page)
    await list(page,expected[0])
    const blocks=await read()
    await tab(page).click()
    await verify(page,plans[0])
    const raw=await read()
    await button(page,'Library').click()
    await button(page,'Harbor Gate').waitFor()
    return [...blocks,...raw]
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    const requests=[]
    let page,initial
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db},async()=>{
        page=await pageFor()
        await create(page,folder,samples.find(([name])=>name==='Harbor Gate'))
        page.on('request',req=>{
            if(req.url().endsWith('/game/icons'))requests.push(...req.postDataJSON())
        })

        let reply,resume
        const seen=new Promise(r=>reply=r),held=new Promise(r=>resume=r)
        await page.route('**/game/icons',async route=>{
            const response=await route.fetch()
            reply()
            await held
            await route.fulfill({response})
        },{times:1})
        await open(page)
        await seen
        await button(page,'Library').click()
        await button(page,'Harbor Gate').waitFor()
        await Promise.all([
            page.waitForResponse('**/game/icons'),
            Promise.resolve().then(()=>resume()),
        ])
        await frames(page)
        const first=requests.splice(0)
        assert.equal(first.length,6)

        initial=await pictures(page)
        assert.deepEqual(requests.slice(0,6),first)
        assert.equal(new Set(requests).size,requests.length)
        assert.equal(requests.length,9)
        requests.length=0
        assert.ok(initial.every(url=>url.startsWith('data:image/png;base64,')))
        assert.ok(initial.every(url=>url.length>300))
        const again=await pictures(page)
        assert.ok(initial.every((url,i)=>url===again[i]))
        assert.equal(requests.length,0)
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'gone'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const reloaded=await pictures(page)
        assert.equal(requests.length,9)
        assert.ok(initial.every((url,i)=>url===reloaded[i]))
        await page.close()
        console.log('Closed guide ignored a late reply. Reused all nine unique pictures on reopen. Restart refreshed all nine.')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
