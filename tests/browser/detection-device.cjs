const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {shot,frames}=require('./saves.cjs')
const {basement,enter,preview,ready3d,min,max}=require('./terrain.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    basement(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        for(const detect of ['default',false]){
            const page=await pageFor(p=>p.addInitScript(()=>{
                const request=GPUAdapter.prototype.requestDevice
                let n=0
                GPUAdapter.prototype.requestDevice=async function(...args){
                    if(++n===2)throw Error('preview unavailable')
                    const device=await request.apply(this,args)
                    window.dropDevice=()=>device.destroy()
                    return device
                }
            }))
            const passes=[]
            page.on('request',r=>{
                if(r.method()==='POST'&&r.url().includes('/terrain/'))passes.push(r.url().split('/').pop())
            })
            const crop=await enter(page,min,max,detect)
            const retry=button(page,'Retry preview')
            await retry.waitFor()
            assert.deepEqual(passes,[])
            if(detect){
                let release
                const hold=new Promise(resolve=>{release=resolve})
                await page.route('**/terrain/1/result',async r=>{
                    const response=await r.fetch()
                    await hold
                    await r.fulfill({response})
                },{times:1})
                await Promise.all([page.waitForRequest('**/terrain/1/result',{timeout:4000}),retry.click()])
                await frames(page)
                await shot(page,'detection-after-retry')
                await page.evaluate(()=>window.dropDevice())
                await retry.waitFor()
                await Promise.all([page.waitForResponse('**/terrain/1/result'),release()])
                await shot(page,'lost-during-detection')
            }
            await retry.click()
            await ready3d(page)
            assert.deepEqual(passes,detect?['1','2']:[])
            const first=await preview(page,crop)
            assert.equal(first.totals.stone,detect?127:1884)
            assert.equal(first.bytes.filter(v=>v===3).length,detect?127:0)
            if(detect){
                await button(page,'Terrain options').click()
                await button(page,'Clear suggestions').click()
            }
            await page.evaluate(()=>window.dropDevice())
            await retry.click()
            await ready3d(page)
            assert.deepEqual(passes,detect?['1','2']:[])
            const plain=await preview(page,crop)
            assert.equal(plain.totals.stone,1884)
            assert.ok(plain.bytes.every(v=>v===0))
            await page.close()
        }
        console.log('Initial GPU rejection and loss mid-pass both restored the requested detection. Manual start and cleared suggestions stayed manual')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
