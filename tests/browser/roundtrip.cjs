// private academy ZIP, separate temporary server and no network outside loopback
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {statSync}=require('node:fs')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {post}=require('./counts.cjs')
const {store,frames}=require('./saves.cjs')
const {pictures}=require('./library.cjs')

test(async({dir,pageFor})=>{
    const db=join(dir,'library')
    let saved,raw,all,layer,selection
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,[577,70,1094],[761,319,1299])
        const [data]=await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/data')),
            button(page,'Continue').click().then(()=>game(page)),
        ])
        await page.locator('canvas[data-ready=true]').waitFor()
        const crop=data.url().replace(/\/data$/,'')
        raw=await data.body()
        all=await (await post(page,crop+'/materials',null)).json()
        layer=await (await post(page,crop+'/materials',80)).json()
        selection=await (await page.request.get(crop+'/selection')).body()
        const start=performance.now()
        saved=await store(page)
        console.log('Academy save to viewer ms',Math.round(performance.now()-start),
            'volume bytes',raw.length,'selection bytes',selection.length,'file bytes',statSync(join(db,'blueprints',saved.token+'.mcbp')).size)
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'missing'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        await pictures(page,1)
        const restored=page.waitForResponse(r=>r.url()===origin+'/api/builds/'+saved.id+'/open')
        const start=performance.now()
        const [res]=await Promise.all([restored,page.locator('.thumbnail').click()])
        assert.ok(res.ok(),await res.text())
        const opened=await res.json()
        const elapsed=Math.round(performance.now()-start)
        assert.deepEqual(opened.saved,saved)
        await page.locator('canvas[data-ready=true]').waitFor()
        await frames(page)
        console.log('Offline thumbnail click to visible viewer ms',Math.round(performance.now()-start))
        assert.ok((await page.locator('.topbar').innerText()).includes(saved.name))
        const crop=origin+'/api/worlds/'+opened.job+'/crops/1'
        assert.ok((await (await page.request.get(crop+'/data')).body()).equals(raw))
        assert.ok((await (await page.request.get(crop+'/selection')).body()).equals(selection))
        assert.deepEqual(await (await post(page,crop+'/materials',null)).json(),all)
        assert.deepEqual(await (await post(page,crop+'/materials',80)).json(),layer)
        console.log('Offline click through local decode ms',elapsed,'equal volume, selection, layer 81 and',all.items.length,'totals with',all.notices.length,'notices')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
