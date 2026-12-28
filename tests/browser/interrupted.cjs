const assert=require('node:assert/strict')
const {spawn}=require('node:child_process')
const {once}=require('node:events')
const {join}=require('node:path')
const {readdirSync,readFileSync,renameSync}=require('node:fs')
const {setTimeout:wait}=require('node:timers/promises')
const {test,button,serve,origin}=require('./runtime.cjs')
const {sampleBuild,enterBuild,store,front,shot,frames}=require('./saves.cjs')

const {menu,view,input,pencil,title}=require('./manage.cjs')
const {card}=require('./library.cjs')

async function withLock(db,run){
    const lock=spawn('python3',['-u','-c',[
        'import sqlite3,sys',
        'c=sqlite3.connect(sys.argv[1])',
        'c.execute("BEGIN IMMEDIATE")',
        'print("locked")',
        'input()',
    ].join('\n'),join(db,'library.sqlite')],{stdio:['pipe','pipe','inherit']})
    try {
        const status=await Promise.race([once(lock.stdout,'data'),once(lock,'exit')])
        assert.equal(String(status[0]).trim(),'locked')
        await run()
    } finally {
        if(lock.exitCode===null && lock.signalCode===null){
            const release=once(lock,'exit')
            lock.stdin.end('\n')
            await release
        }
    }
}

// hold the SQLite write lock so we can stop this disposable server between publication steps
test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db'),files=join(db,'blueprints')
    sampleBuild(folder)
    const env={BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db}
    const headers={Origin:origin}
    let saved,raw,first
    await serve(env,async server=>{
        const page=await pageFor()
        const data=await enterBuild(page)
        raw=await data.body()
        const crop=data.url().replace(/\/data$/,'')
        saved=await store(page)
        first=readFileSync(join(files,saved.token+'.mcbp'))
        await withLock(db,async()=>{
            const pending=page.request.post(crop+'/save',{headers,
                data:{name:'Interrupted',token:saved.token,selection:0}}).catch(()=>null)
            const revisions=()=>readdirSync(files).filter(f=>f.endsWith('.mcbp')).length
            for(let i=0;i<200 && revisions()<2;i++) await wait(10)
            assert.equal(revisions(),2,'second immutable revision ready for SQLite')
            const stopped=once(server,'exit')
            server.kill('SIGKILL')
            assert.equal((await stopped)[1],'SIGKILL')
            assert.equal(await pending,null)
        })
        await page.close()
    })
    renameSync(folder,folder+'-away')
    await serve({...env,BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const result=await page.request.post(origin+'/api/builds/'+saved.id+'/open',{headers})
        assert.ok(result.ok(),await result.text())
        const opened=await result.json()
        assert.deepEqual(opened.saved,saved)
        assert.deepEqual(readFileSync(join(files,saved.token+'.mcbp')),first)
        const crop=origin+'/api/worlds/'+opened.job+'/crops/1'
        assert.deepEqual(await (await page.request.get(crop+'/data')).body(),raw)
        console.log('Server interrupted after file sync before SQLite commit. Restart recovered the original name, revision, file and crop.')
        await page.request.delete(origin+'/api/worlds/'+opened.job,{headers})
        await page.setViewportSize({width:820,height:610})
        await menu(page,saved.name,'Edit')
        await view(page)
        const click=await front(page)
        await button(page,'Remove').click()
        await click(3)
        await withLock(db,async()=>{
            const [blocked]=await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/save')),
                button(page,'Save').click(),
            ])
            assert.equal(blocked.status(),503)
            const reason=page.locator('.edit-error')
            await reason.waitFor()
            assert.equal(await reason.locator('span').innerText(),'The library is busy. Keep this page open and try saving again.')
            assert.ok(await button(page,'Undo').isEnabled())
            assert.deepEqual(readFileSync(join(files,saved.token+'.mcbp')),first)
            await shot(page,'sql-save')
        })
        await button(page,'Undo').click()
        await button(page,'Redo').click()
        const updated=await store(page)
        assert.equal(updated.id,saved.id)
        assert.deepEqual(updated.size,[6,3,3])
        await pencil(page,saved.name).click()
        await input(page).fill('After lock')
        await withLock(db,async()=>{
            await input(page).press('Enter')
            await page.getByText('Could not rename this build. Try again.').waitFor()
            assert.equal(await input(page).inputValue(),'After lock')
            await frames(page)
            assert.ok(await input(page).evaluate(el=>document.activeElement===el))
            await shot(page,'sql-rename')
        })
        await page.keyboard.press('Enter')
        await title(page,'After lock')
        await button(page,'Library').click()
        await menu(page,'After lock','Delete')
        await withLock(db,async()=>{
            await button(page,'Delete').click()
            await page.getByText('Could not delete this build. Try again.').waitFor()
            await frames(page)
            assert.ok(await button(page,'Cancel').evaluate(el=>document.activeElement===el))
            await shot(page,'sql-delete')
        })
        await page.keyboard.press('Escape')
        await page.getByRole('dialog').waitFor({state:'hidden'})
        assert.equal(await card(page,'After lock').locator('small').innerText(),'6 × 3 × 3')
        await button(page,'After lock').click()
        await view(page)
        await title(page,'After lock')
        await page.close()
        console.log('Real SQLite write timeouts preserved the draft, history, typed rename and last save. Retry kept the ID and edits.')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
