const assert=require('node:assert/strict')
const {copyFileSync,existsSync,rmSync,writeFileSync}=require('node:fs')
const {join}=require('node:path')
const {execFileSync}=require('node:child_process')
const {test,button,ready,serve}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')

test(async ({dir,pageFor})=>{
    if(!process.env.BLUEPRINTS_JAR)throw new Error('Set BLUEPRINTS_JAR to a local 1.21 client JAR')
    const folder=join(dir,'input'),db=join(dir,'db'),jar=join(dir,'client.jar')
    const cache=join(db,'cache','java-3953-v1.pack')
    const env={BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:db,BLUEPRINTS_JAR:jar}
    save(folder,{block:()=> 'stone'})
    const preview=async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,[-2,-1,-2],[2,1,2])
        await button(page,'Continue').click()
        return page
    }
    await serve(env,async()=>{
        const page=await preview()
        const choose=button(page,'Choose its file')
        await choose.waitFor()
        await choose.click()
        await page.getByText('Cannot open that file. Choose the Minecraft 1.21 client JAR again.').waitFor()
        assert.doesNotMatch(await page.locator('body').innerText(),/os error|client[.]jar/i)
        if(process.env.QA)await page.screenshot({path:join(process.env.QA,'moved-game.png')})
        await button(page,'← Back').click()
        await ready(page)
        assert.match(await page.locator('.crop-summary').innerText(),/5 × 5 × 3/)
        await button(page,'Continue').click()
        execFileSync('python3',['-c',`import zipfile,sys
with zipfile.ZipFile(sys.argv[1],'w') as f:f.writestr('version.json','{"id":"1.21.1","world_version":3955}')`,jar])
        await choose.click()
        await page.getByText(/This is Minecraft 1.21.1/).waitFor()
        if(process.env.QA)await page.screenshot({path:join(process.env.QA,'wrong-version.png')})
        assert.equal(existsSync(cache),false)
        copyFileSync(process.env.BLUEPRINTS_JAR,jar)
        const posted=page.waitForResponse(r=>r.url().endsWith('/api/game')&&r.request().method()==='POST')
        await choose.click()
        const path=await (await posted).text()
        const cancel=page.waitForResponse(r=>r.url().endsWith('/api/game/'+path)&&r.request().method()==='DELETE')
        await button(page,'Cancel').click()
        await cancel
        await choose.waitFor()
        assert.equal(existsSync(cache),false)
        if(process.env.QA){
            let resume
            const resumed=new Promise(r=>resume=r)
            await page.route('**/api/game',async r=>{await resumed;await r.continue()},{times:1})
            await choose.click()
            await page.getByText('Loading Minecraft 1.21').waitFor()
            await page.screenshot({path:join(process.env.QA,'loading-game.png')})
            resume()
        }else await choose.click()
        await page.locator('canvas[data-ready=true]').waitFor()
        assert.ok(existsSync(cache))
        execFileSync('python3',['-c',`import zipfile,sys
with zipfile.ZipFile(sys.argv[1]) as f:
 assert f.testzip() is None
 assert all(s.endswith(('.json','.png')) for s in f.namelist())
 assert 'assets/minecraft/blockstates/stone.json' in f.namelist()
 assert any(s.startswith('data/minecraft/recipe/') for s in f.namelist())`,cache])
        rmSync(jar)
        await page.close()
        console.log('Missing assets, Back, version mismatch, cancellation and data-only cache passed')
    })
    await serve(env,async()=>{
        const page=await preview()
        await page.locator('canvas[data-ready=true]').waitFor()
        await page.close()
        console.log('Restarted offline without the source JAR')
    })
    writeFileSync(cache,Buffer.from('truncated'))
    await serve(env,async()=>{
        const page=await preview()
        await page.getByText(/cached game files are unreadable/).waitFor()
        await button(page,'Choose its file').waitFor()
        await page.close()
        console.log('Damaged cache is recoverable')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
