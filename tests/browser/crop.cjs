const assert = require('node:assert/strict')
const {join}=require('node:path')
const {test, game, button, ready, serve,origin}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')

test(async ({dir,pageFor})=>{
    const folder=join(dir,'input')
    save(folder,{block:(x,y,z)=>x||y||z?'stone':'gold_block'})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        const submit=button(page,'Continue')
        await outline(page,[-2,-1,-2],[16,1,2])
        await submit.click()
        await page.getByText(/Chunk 1, -1 .* is ungenerated/).waitFor()
        await button(page,'Adjust').click()
        await outline(page,[-2,-1,-2],[2,1,2])
        let release,arrived
        const held=new Promise(resolve=>{release=resolve})
        const seen=new Promise(resolve=>{arrived=resolve})
        await page.route(/\/crops\/2\/data$/,async route=>{
            const response=await route.fetch()
            arrived([response,route.request().url()])
            await held
            await route.fulfill({response})
        })
        await submit.click()
        const [response,path]=await seen
        const data=await response.body()
        const len=data.readUInt32LE(0)
        const header=JSON.parse(data.subarray(4,4+len))
        assert.deepEqual(header.bounds,{min:[-2,-1,-2],max:[2,1,2]})
        assert.ok(header.palette.some(s=>s.Name==='minecraft:gold_block'))
        const [deleted]=await Promise.all([
            page.waitForResponse(r=>r.url()===path.slice(0,-5)&&r.request().method()==='DELETE'),
            button(page,'Cancel').click(),
        ])
        assert.equal(deleted.status(),204)
        assert.equal((await page.request.get(path)).status(),409)
        release()
        await ready(page)
        const bad=await page.request.post(path.replace('2/data','3'),{
            headers:{Origin:origin},data:[0,{min:[-9999,-64,-9999],max:[9999,319,9999]}],
        })
        assert.equal(bad.status(),422)
        assert.match(await bad.text(),/64 million/)
        const stale=await page.request.post(path.replace('2/data','1'),{
            headers:{Origin:origin},data:[0,header.bounds],
        })
        assert.equal(stale.status(),409)
        await submit.click()
        await game(page)
        await page.locator('canvas[aria-label="3D preview"][data-ready=true]').waitFor()
        console.log('Crop refused gaps and excessive bounds, preserved the interior, rejected late requests and recovered from Cancel')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
