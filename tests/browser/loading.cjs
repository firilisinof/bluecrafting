// exercise the real mesh upload and keep an older detector reply in flight after cancellation
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {min,max}=require('./academy.cjs')
const {ready3d,preview,rerun}=require('./terrain.cjs')
const {frames}=require('./saves.cjs')

test(async({dir,pageFor})=>{
    await serve({BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor(p=>p.addInitScript(()=>{
            window.draws=0
            const submit=GPUQueue.prototype.submit
            GPUQueue.prototype.submit=function(...args){
                window.draws++
                return submit.apply(this,args)
            }
        }))
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        const summary=await page.locator('.crop-summary').innerText()
        const id=await page.locator('main').getAttribute('data-world')
        const path=origin+'/api/worlds/'+id+'/crops/'
        // click on the first partial upload. waiting for an external polling loop can miss it
        await page.evaluate(()=>{
            const observer=new MutationObserver(()=>{
                const p=document.querySelector('progress[aria-label="Preparing 3D preview"]')
                if(!p||p.value<=2||p.value>=100)return
                observer.disconnect()
                window.cancelledAt=p.value
                p.parentElement.querySelector('button').click()
            })
            observer.observe(document,{subtree:true,attributes:true,attributeFilter:['value']})
        })
        const [stopped]=await Promise.all([
            page.waitForResponse(r=>r.url()===path+'1'&&r.request().method()==='DELETE'),
            (async()=>{
                await button(page,'Continue').click()
                await game(page)
            })(),
        ])
        assert.equal(stopped.status(),204)
        await ready(page)
        const at=await page.evaluate(()=>window.cancelledAt)
        assert.ok(at>2&&at<100)
        assert.equal(await page.locator('.crop-summary').innerText(),summary)
        assert.equal((await page.request.get(path+'1/data')).status(),409)
        await button(page,'Continue').click()
        await ready3d(page)
        const before=await preview(page,path+'2')
        assert.equal(before.bytes.length,9527516)
        assert.ok(before.bytes.every(v=>v===0))
        console.log('Canceled academy upload at',at+'%, outline retained and new preview ready')
        let resume,signal
        const held=new Promise(resolve=>{resume=resolve})
        const seen=new Promise(resolve=>{signal=resolve})
        const result=path+'2/terrain/1/result'
        await page.route(result,async route=>{
            const response=await route.fetch()
            signal()
            await held
            await route.fulfill({response})
        },{times:1})
        await Promise.all([page.waitForRequest(result),rerun(page)])
        await seen
        await frames(page)
        await page.getByRole('progressbar',{name:'Detecting terrain'}).waitFor()
        const draws=()=>page.evaluate(()=>window.draws)
        const start=await draws()
        await page.mouse.move(540,370)
        await page.mouse.down()
        await page.mouse.move(649,415,{steps:5})
        await page.mouse.up()
        await frames(page)
        const orbit=await draws()
        assert.ok(orbit>start,'camera did not orbit during detection')
        await page.keyboard.down('Shift')
        await page.mouse.down()
        await page.mouse.move(699,420,{steps:4})
        await page.mouse.up()
        await page.keyboard.up('Shift')
        await frames(page)
        const pan=await draws()
        assert.ok(pan>orbit,'no pan')
        await page.mouse.wheel(0,-195)
        await page.waitForFunction(n=>window.draws>n,pan)
        assert.ok(await button(page,'Save').isDisabled())
        assert.ok(await button(page,'Undo').isDisabled())
        const [cancel]=await Promise.all([
            page.waitForResponse(r=>r.url()===path+'2/terrain/1'&&r.request().method()==='DELETE'),
            button(page,'Cancel').click(),
        ])
        assert.ok(cancel.ok())
        await Promise.all([
            page.waitForResponse(result),
            Promise.resolve().then(()=>resume()),
        ])
        await frames(page)
        const after=await preview(page,path+'2')
        assert.ok(after.bytes.equals(before.bytes))
        assert.deepEqual(after.totals,before.totals)
        assert.equal(Object.keys(after.totals).length,253)
        await button(page,'Fit').click()
        await frames(page)
        await page.mouse.click(640,446)
        await page.locator('.pick-label').filter({hasText:'X 677 · Y 201 · Z 1204'}).waitFor()
        console.log('Orbit, pan, zoom and Cancel during detection. Late result preserved every original decision, 253 item totals and pick after Fit')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
