const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {harbor,min,max}=require('./harbor.cjs')
const {outline}=require('./fixture.cjs')
const {frames,store}=require('./saves.cjs')

async function focused(page,control){
    await frames(page)
    assert.ok(await control.evaluate(e=>document.activeElement===e),String(control))
}

async function cancelRead(page,open,pattern,returnTo){
    let release
    const pause=new Promise(done=>{release=done})
    const job=/\/api\/worlds\/[^/]+$/
    const stale=[]
    const response=r=>{if(r.status()===404)stale.push(r.request().method())}
    page.on('response',response)
    const delay=async route=>{
        if(route.request().method()==='GET')await pause
        await route.continue()
    }
    await page.route(pattern,delay)
    try{
        const [read]=await Promise.all([
            page.waitForRequest(r=>r.method()==='GET'&&pattern.test(r.url())),
            open.press('Enter'),
        ])
        await focused(page,button(page,'Cancel'))
        await page.keyboard.press('Tab')
        await focused(page,button(page,'Cancel'))
        const [deleted]=await Promise.all([
            page.waitForResponse(r=>r.request().method()==='DELETE'&&job.test(r.url())).then(r=>{release();return r}),
            page.waitForEvent('requestfailed',r=>r===read),
            page.keyboard.press('Escape'),
        ])
        assert.equal(deleted.status(),204)
        assert.ok(read.url().startsWith(deleted.url()))
        await focused(page,returnTo)
        assert.deepEqual(stale,[])
    }finally{
        release()
        await page.unroute(pattern,delay)
        page.off('response',response)
    }
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    harbor(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'data')},async()=>{
        const page=await pageFor()
        const btn=name=>button(page,name)
        const key=key=>page.keyboard.press(key)
        const enter=async()=>{
            await outline(page,min,max)
            await btn('Continue').press('Enter')
            await game(page)
            await page.locator('canvas[data-ready=true]').waitFor()
        }
        const loop=async(first,last)=>{
            await focused(page,first)
            await key('Shift+Tab')
            await focused(page,last)
            await key('Tab')
            await focused(page,first)
        }
        const open=btn('Open a world')
        await cancelRead(page,open,/\/api\/worlds\/[^/]+$/,open)
        await open.press('Enter')
        await ready(page)
        await enter()
        const pencil=page.locator('.build-name')
        const input=page.getByLabel('Build name',{exact:true})
        await pencil.press('Enter')
        // leave within the same frame as the focus change, before the next paint
        await input.evaluate(async el=>{
            await new Promise(requestAnimationFrame)
            el.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}))
            for(let i=0;i<8;i++)await Promise.resolve()
            document.querySelector('.topbar button').click()
        })
        await ready(page)
        await enter()
        await pencil.press('Enter')
        await input.fill('West gate')
        await input.press('Enter')
        await focused(page,pencil)
        await btn('Wand').press('Enter')
        for(const name of ['Wand options','Terrain options','View options']){
            await btn(name).press('Enter')
            await key('Tab')
            await key('Escape')
            await focused(page,btn(name))
            assert.equal(await btn(name).getAttribute('aria-expanded'),'false')
        }
        await btn('Terrain options').press('Enter')
        await btn('← Back').press('Enter')
        await loop(btn('Cancel'),btn('Discard'))
        await key('Escape')
        await focused(page,btn('← Back'))
        assert.equal(await btn('Terrain options').getAttribute('aria-expanded'),'true')
        await key('Escape')
        await store(page)
        await btn('Library').press('Enter')
        const more=btn('West gate options')
        await more.press('Enter')
        await cancelRead(page,btn('Edit'),/\/crops\/1\/data$/,more)
        await cancelRead(page,btn('Open West gate'),/\/crops\/1\/data$/,btn('Open West gate'))
        const search=page.getByRole('searchbox',{name:'Search builds'})
        await search.fill('West')
        for(const dismiss of ['Escape','Enter']){
            await page.route('**/api/builds/*/open',route=>route.fulfill({status:422,body:'Read failed'}),{times:1})
            if(dismiss==='Escape'){
                await more.press('Enter')
                await btn('Edit').press('Enter')
            }else{
                await btn('Open West gate').press('Enter')
            }
            await btn('Back to library').waitFor()
            await focused(page,btn('Back to library'))
            await key(dismiss)
            await btn('Back to library').waitFor({state:'detached'})
            await focused(page,more)
            assert.equal(await search.inputValue(),'West')
        }
        for(const name of ['Rename','Delete']){
            await more.press('Enter')
            await btn(name).press('Enter')
            if(name==='Rename'){
                await input.fill('')
                await loop(input,btn('Cancel'))
            }else{
                await loop(btn('Cancel'),btn('Delete'))
            }
            await key('Escape')
            await focused(page,more)
        }
        console.log('Canceled and failed reads, same-frame exit, menus and modal focus in both directions passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
