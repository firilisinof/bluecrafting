const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve,origin}=require('./runtime.cjs')
const {sampleBuild,enterBuild,store}=require('./saves.cjs')

// make the five-minute keepalive controllable without delaying any other timeout
function checkTimer(){
    const timeout=window.setTimeout.bind(window)
    const beats=[]
    window.setTimeout=(run,delay,...args)=>{
        if(delay!==300000)return timeout(run,delay,...args)
        const id=timeout(run,delay,...args)
        beats.push(()=>{clearTimeout(id);run(...args)})
        return id
    }
    window.beats=()=>beats.length
    window.beat=()=>{
        if(beats.length!==1)throw Error('Pending keepalives: '+beats.length)
        beats.shift()()
    }
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    sampleBuild(folder)
    await serve({BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor(p=>p.addInitScript(checkTimer))
        await enterBuild(page)
        const saved=await store(page)
        const active=()=>page.locator('main').getAttribute('data-world')
        const status=async id=>(await page.request.get(origin+'/api/worlds/'+id)).status()
        let previous=await active()
        assert.equal(await status(previous),200)
        const pings=[]
        page.on('request',r=>{
            if(r.method()==='GET'&&/\/api\/worlds\/[a-f0-9]+$/.test(r.url()))pings.push(r.url().split('/').pop())
        })
        for(let i=0;i<6;i++){
            await button(page,'Library').click()
            await button(page,saved.name).waitFor()
            assert.equal(await status(previous),404)
            await button(page,saved.name).click()
            await page.locator('canvas[data-ready=true]').waitFor()
            previous=await active()
        }
        assert.equal(await page.evaluate(()=>window.beats()),1)
        const activePing=page.waitForResponse(origin+'/api/worlds/'+previous)
        await page.evaluate(()=>window.beat())
        assert.equal((await activePing).status(),200)
        assert.deepEqual(pings,[previous])
        await page.waitForFunction(()=>window.beats()===1)
        await button(page,'Library').click()
        await button(page,saved.name).waitFor()
        await page.evaluate(()=>window.beat())
        await button(page,saved.name).click()
        await page.locator('canvas[data-ready=true]').waitFor()
        previous=await active()
        assert.equal(pings.length,1)
        const ping=page.waitForResponse(origin+'/api/worlds/'+previous)
        await page.evaluate(()=>window.beat())
        assert.equal((await ping).status(),200)
        assert.deepEqual(pings.slice(-1),[previous])
        console.log('One keepalive after six guides, none in the library, then only the new guide')
        for(let i=0;i<6;i++){
            await page.reload()
            await button(page,saved.name).waitFor()
            assert.equal(await status(previous),404,'reload must release the previous viewer')
            await button(page,saved.name).click()
            await page.locator('canvas[data-ready=true]').waitFor()
            previous=await active()
            assert.equal(await status(previous),200)
        }
        await page.close()
        const fresh=await pageFor()
        await button(fresh,saved.name).waitFor()
        assert.equal((await fresh.request.get(origin+'/api/worlds/'+previous)).status(),404,'closing a viewer releases its slot')
        await fresh.close()
        console.log('Six consecutive reloads and closing a saved guide released the local crop each time')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
