// one real Java release, in a disposable library. no world data or images leave the test
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {ready3d}=require('./terrain.cjs')
const {store}=require('./saves.cjs')
const {report}=require('./resources.cjs')

const [release,...args]=process.argv.slice(2)
const bounds=args.map(Number)
assert.ok(release && args.length===6 && bounds.every(Number.isSafeInteger),'Provide RELEASE X1 Y1 Z1 X2 Y2 Z2')
const min=bounds.slice(0,3),max=bounds.slice(3)
const {BLUECRAFTING_WORLD:zip,BLUECRAFTING_FOLDER:folder,BLUECRAFTING_JAR:jar}=process.env
assert.ok(zip,'Set BLUECRAFTING_WORLD to a local save')
const read=async(page,path)=>{
    const response=await page.request.get(path)
    assert.ok(response.ok(),response.statusText())
    return response.body()
}

test(async({dir,pageFor})=>{
    const db=join(dir,'library')
    let volume,selection,all,saved,dataVersion
    for(const world of [folder,zip].filter(Boolean)){
        await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:world},async()=>{
            const page=await pageFor()
            await button(page,'Open a world').click()
            await ready(page)
            const label=await page.locator('.world-name').getAttribute('title')
            const match=label.match(/\nJava ([\d.]+) \((\d+)\)/)
            assert.equal(match?.[1],release)
            dataVersion=Number(match[2])
            await outline(page,min,max)
            const [response]=await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/data')),
                page.getByText(release+'.jar',{exact:false}).first().waitFor(),
                button(page,'Continue').click(),
            ])
            const path=response.url().slice(0,-5), bytes=await response.body()
            assert.ok(response.ok()&&bytes.length>0)
            if(volume)assert.ok(bytes.equals(volume),'Folder and ZIP volumes differ')
            volume=bytes
            console.log(release,world===folder?'folder':'save',volume.length,'bytes, matching archive requested')
            if(world===zip && jar){
                const [models]=await Promise.all([
                    page.waitForResponse(r=>r.url()===path+'/models'),
                    ready3d(page),game(page),
                ])
                const packet=await models.body()
                const [states,extras]=JSON.parse(packet.subarray(4,4+packet.readUInt32LE(0)))
                const missing=states.filter(s=>s.missing).length+extras.filter(e=>e.shape.missing).length
                console.log(release,states.length,'states,',extras.length,'decorations,',missing,'missing')
                assert.equal(missing,0)
                all=await report(page,path)
                assert.ok(all.items.length)
                selection=await read(page,path+'/selection')
                saved=await store(page)
            }
            await page.close()
        })
    }
    if(!jar){
        console.log('Import only. Set BLUECRAFTING_JAR to check the preview and offline restart.')
        return
    }
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'absent'),BLUECRAFTING_JAR:join(dir,'absent')},async()=>{
        const page=await pageFor()
        const [opened]=await Promise.all([
            page.waitForResponse(r=>r.url()===origin+'/api/builds/'+saved.id+'/open'),
            page.locator('.thumbnail').click(),
        ])
        const build=await opened.json()
        assert.equal(build.version,dataVersion)
        await ready3d(page)
        const path=origin+'/api/worlds/'+build.job+'/crops/1'
        assert.ok((await read(page,path+'/data')).equals(volume))
        assert.ok((await read(page,path+'/selection')).equals(selection))
        assert.deepEqual(await report(page,path),all)
        console.log(release,'offline volume, selection,',all.items.length,'item rows,',all.resources.length,'raw rows and',all.notices.length,'notices matched')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
