const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {shot,frames}=require('./saves.cjs')
const {basement,enter,preview,key,rerun,ready3d}=require('./terrain.cjs')
const {apply}=require('./wand.cjs')
const {box}=require('./box.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    basement(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const crop=await enter(page)
        await ready3d(page)
        const first=await preview(page,crop)
        const bytes=Buffer.from(first.bytes)
        await button(page,'Box').click()
        const remove=async p=>{
            await box(page,p)
            await apply(page)
            bytes[key(...p)]|=8
        }
        const reason=page.locator('.edit-error')
        const failNext=async received=>{
            await page.route('**/selection/*',async r=>{
                if(received)assert.equal((await r.fetch()).status(),204)
                await r.fulfill({status:503,body:'Cannot update this selection. Try again.'})
            },{times:1})
            await button(page,'Preview').click()
            await reason.waitFor()
            assert.match(await reason.innerText(),/Cannot update this selection/)
        }
        for(const [x,received] of [[-2,false],[-1,true]]){
            await remove([x,-1,-2])
            await failNext(received)
            await shot(page,'selection-failed')
            await rerun(page)
            await ready3d(page)
            await frames(page)
            assert.ok(await reason.isHidden(),await reason.textContent())
            assert.deepEqual((await preview(page,crop)).bytes,bytes)
        }

        // cancel while the server is committing the retry, then edit again before its reply
        await remove([0,-1,-2])
        await failNext(false)
        let release
        const held=new Promise(resolve=>{release=resolve})
        await page.route('**/selection/*',async r=>{
            const response=await r.fetch()
            await held
            await r.fulfill({response})
        },{times:1})
        const [request]=await Promise.all([
            page.waitForRequest(r=>r.url().includes('/selection/'),{timeout:4000}),
            rerun(page),
        ])
        await button(page,'Cancel').click()
        await remove([0,-1,0])
        const [reply]=await Promise.all([page.waitForResponse(r=>r.url()===request.url()),release()])
        assert.equal(reply.status(),204)
        await frames(page)
        assert.deepEqual((await preview(page,crop)).bytes,bytes)
        await rerun(page)
        assert.deepEqual((await preview(page,crop)).bytes,bytes)
        console.log('Detection recovered after a failed upload or lost confirmation. Canceled late sync preserved all subsequent edits')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
