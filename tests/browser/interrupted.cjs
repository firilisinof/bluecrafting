const assert=require('node:assert/strict')
const {spawn}=require('node:child_process')
const {once}=require('node:events')
const {join}=require('node:path')
const {readdirSync,readFileSync,renameSync}=require('node:fs')
const {setTimeout:wait}=require('node:timers/promises')
const {test,serve,origin}=require('./runtime.cjs')
const {sampleBuild,enterBuild,store}=require('./saves.cjs')

// hold the SQLite write lock so we can stop this disposable server between publication steps
test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db'),files=join(db,'blueprints')
    sampleBuild(folder)
    const env={BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:db}
    const headers={Origin:origin}
    let saved,raw,first
    await serve(env,async server=>{
        const page=await pageFor()
        const data=await enterBuild(page)
        raw=await data.body()
        const crop=data.url().replace(/\/data$/,'')
        saved=await store(page)
        first=readFileSync(join(files,saved.token+'.mcbp'))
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
            const pending=page.request.post(crop+'/save',{headers,
                data:{name:'Interrupted',token:saved.token,selection:0}}).catch(()=>null)
            const revisions=()=>readdirSync(files).filter(f=>f.endsWith('.mcbp')).length
            for(let i=0;i<200 && revisions()<2;i++) await wait(10)
            assert.equal(revisions(),2,'second immutable revision ready for SQLite')
            const stopped=once(server,'exit')
            server.kill('SIGKILL')
            assert.equal((await stopped)[1],'SIGKILL')
            assert.equal(await pending,null)
        } finally {
            if(lock.exitCode===null && lock.signalCode===null){
                const release=once(lock,'exit')
                lock.stdin.end('\n')
                await release
            }
        }
        await page.close()
    })
    renameSync(folder,folder+'-away')
    await serve({...env,BLUEPRINTS_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const result=await page.request.post(origin+'/api/builds/'+saved.id+'/open',{headers})
        assert.ok(result.ok(),await result.text())
        const opened=await result.json()
        assert.deepEqual(opened.saved,saved)
        assert.deepEqual(readFileSync(join(files,saved.token+'.mcbp')),first)
        const crop=origin+'/api/worlds/'+opened.job+'/crops/1'
        assert.deepEqual(await (await page.request.get(crop+'/data')).body(),raw)
        console.log('Server interrupted after file sync before SQLite commit. Restart recovered the original name, revision, file and crop.')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
