const assert=require('node:assert/strict')
const {join}=require('node:path')
const {rmSync}=require('node:fs')
const {test,button,serve,origin}=require('./runtime.cjs')
const {shot,store,frames}=require('./saves.cjs')
const {menu,view}=require('./manage.cjs')
const {section}=require('./sections.cjs')
const {basement,enter,preview,key,rerun,ready3d}=require('./terrain.cjs')
const {check,apply}=require('./wand.cjs')
const {box,options}=require('./box.cjs')

async function edit(page,name){
    const [opened]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/open')),
        menu(page,name,'Edit'),
    ])
    await view(page)
    return origin+'/api/worlds/'+(await opened.json()).job+'/crops/1'
}

module.exports={edit}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    basement(folder)
    const offline={BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_JAR:join(dir,'missing')}
    const floor=[-2,-1,-2],ground=[5,2,6]
    const cliff=[[-8,-3,-8],[-5,8,7]]
    const cells=p=>key(...p)
    let saved,raw,corrected,final
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        const crop=await enter(page)
        await ready3d(page)
        raw=await (await page.request.get(crop+'/data')).body()
        const proposal=await preview(page,crop)
        const bytes=Buffer.from(proposal.bytes)
        assert.equal(bytes[cells(floor)],3)
        assert.equal(bytes[cells(ground)],2)
        await button(page,'Box').click()
        await button(page,'Terrain').click()
        await box(page,...cliff)
        await check(page,768)
        await shot(page,'cliff-remove')
        await apply(page)
        let retained=0
        for(let x=-8;x<=-5;x++)for(let y=-3;y<=8;y++)for(let z=-8;z<=7;z++){
            const k=key(x,y,z)
            if(bytes[k]!==2)retained++
            bytes[k]|=8
        }
        assert.equal(retained,0)
        await box(page,floor)
        await apply(page)
        bytes[cells(floor)]|=8
        await button(page,'Add').click()
        await box(page,ground)
        await apply(page)
        bytes[cells(ground)]|=16
        corrected=await preview(page,crop)
        assert.deepEqual(corrected.bytes,bytes)
        assert.deepEqual(corrected.totals,{...proposal.totals,stone:108})
        for(let i=0;i<3;i++)await button(page,'Undo').click()
        assert.deepEqual(await preview(page,crop),proposal)
        for(let i=0;i<3;i++)await button(page,'Redo').click()
        assert.deepEqual(await preview(page,crop),corrected)
        await rerun(page)
        assert.deepEqual(await preview(page,crop),corrected)
        await section(page,'Y',-1)
        await shot(page,'basement-excluded')
        saved=await store(page)
        await page.close()
    })
    // the input is a generated test fixture inside the harness's temporary directory
    rmSync(folder,{recursive:true})
    await serve(offline,async()=>{
        const page=await pageFor()
        const crop=await edit(page,saved.name)
        assert.deepEqual(await (await page.request.get(crop+'/data')).body(),raw)
        assert.deepEqual(await preview(page,crop),corrected)
        assert.ok(await button(page,'Undo').isDisabled())
        await section(page,'Y',-1)
        await button(page,'Box').click()
        await button(page,'Add').click()
        await box(page,floor)
        await check(page,1)
        await shot(page,'basement-restore')
        await apply(page)
        await frames(page)
        await shot(page,'basement-restored')
        const restored=await preview(page,crop)
        const changed=Buffer.from(corrected.bytes)
        changed[cells(floor)]=3|16
        assert.deepEqual(restored.bytes,changed)
        assert.equal(restored.totals.stone,109)
        await button(page,'Undo').click()
        assert.deepEqual(await preview(page,crop),corrected)
        await button(page,'Redo').click()
        await options(page)
        await button(page,'Clear override').click()
        await box(page,floor)
        await apply(page)
        changed[cells(floor)]=3
        final=await preview(page,crop)
        assert.deepEqual(final.bytes,changed)
        assert.deepEqual(final.totals,restored.totals)
        await button(page,'Terrain options').click()
        await button(page,'Clear suggestions').click()
        const cleared=await preview(page,crop)
        assert.ok(cleared.bytes.every((v,i)=>v===(final.bytes[i]&24)))
        await button(page,'Undo').click()
        assert.equal((await preview(page,crop)).bytes[cells(floor)],16)
        await rerun(page)
        assert.deepEqual(await preview(page,crop),restored)
        await button(page,'Redo').click()
        assert.deepEqual(await preview(page,crop),final)
        await rerun(page)
        assert.deepEqual(await preview(page,crop),final)
        let release
        const held=new Promise(resolve=>{release=resolve})
        await page.route('**/terrain/3',async r=>{
            if(r.request().method()==='POST')await held
            await r.continue()
        })
        await Promise.all([page.waitForRequest(r=>r.url()===crop+'/terrain/3'),rerun(page)])
        await Promise.all([page.waitForResponse(r=>r.url()===crop+'/terrain/3'&&r.request().method()==='DELETE'),
            button(page,'Cancel').click()])
        const [late]=await Promise.all([page.waitForResponse(r=>r.url()===crop+'/terrain/3'&&r.request().method()==='POST'),release()])
        assert.equal(late.status(),409)
        assert.deepEqual(await preview(page,crop),final)
        const next=await store(page)
        assert.equal(next.id,saved.id)
        assert.notEqual(next.token,saved.token)
        await page.close()
    })
    await serve(offline,async()=>{
        const page=await pageFor()
        const crop=await edit(page,saved.name)
        assert.deepEqual(await preview(page,crop),final)
        assert.deepEqual(await (await page.request.get(crop+'/data')).body(),raw)
        console.log('Pinned exclusion of all 768 cliff blocks and one basement position. Deleted synthetic input, restored the floor offline and cleared its override. Rerun, cancel, grouped history and two restarts matched all 4096 decisions and totals')
    })
})
