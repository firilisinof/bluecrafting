const assert=require('node:assert/strict')
const {join}=require('node:path')
const {renameSync,statSync}=require('node:fs')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {save,outline,byte}=require('./fixture.cjs')
const {post,totals}=require('./counts.cjs')

const min=[-3,-1,-1],max=[3,1,2]
const retained={oak_planks:1,stone_brick_stairs:1,item_frame:1,diamond:1}
function sampleBuild(folder){
    const map=new Map([
        ['-3,-1,0','stone'],
        ['-2,0,-1','stone_brick_stairs[facing=west,half=top,shape=straight,waterlogged=false]'],
        ['2,0,1','oak_planks'],
        ['3,0,1','gold_block'],
    ])
    save(folder,{min,max,name:'North Dock',block:(x,y,z)=>map.get([x,y,z].join()),
        entities:[{id:'minecraft:item_frame',Pos:[.5,1.5,.03125],Facing:byte(3),Item:{id:'minecraft:diamond',count:1}}]})
}
async function enterBuild(page){
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,min,max)
    const [data]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/data')),
        (async()=>{
            await button(page,'Continue').click()
            await game(page)
            await page.locator('canvas[data-ready=true]').waitFor()
        })(),
    ])
    return data
}
const shot=async(page,name)=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,name+'.png')})}
const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
async function front(page){
    const {mouse}=page
    await mouse.move(525,445)
    const button=await page.locator('canvas.editing').count()?'right':'left'
    await mouse.down({button})
    await mouse.move(612,385,{steps:5})
    await mouse.up({button})
    await frames(page)
    const b=await page.locator('canvas').boundingBox()
    const scale=Math.min(112,(b.height-164)/(3*Math.cos(.54)+11*Math.SQRT1_2*Math.sin(.54)))
    return async (x,y=0)=>{
        await mouse.click(b.x+b.width/2+x*scale,b.y+b.height/2-y*scale)
        await page.locator('canvas[data-working=false]').waitFor()
        await frames(page)
    }
}
async function store(page){
    const [receipt]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/save')),
        button(page,'Save').click(),
    ])
    assert.ok(receipt.ok(),await receipt.text())
    await button(page,'Library').waitFor()
    return receipt.json()
}
module.exports={sampleBuild,enterBuild,store,front,frames,shot,retained}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    sampleBuild(folder)
    const env={BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db}
    const headers={Origin:origin}
    let saved,raw,decisions
    await serve(env,async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        const data=await enterBuild(page)
        raw=await data.body()
        const crop=data.url().replace(/\/data$/,'')
        const guarded=()=>page.evaluate(()=>!window.dispatchEvent(new Event('beforeunload',{cancelable:true})))
        assert.equal(await guarded(),false)
        const click=await front(page)
        const toolbar=page.getByRole('toolbar',{name:'Edit selection'})
        await toolbar.waitFor()
        await shot(page,'edit')
        await button(page,'Remove').click()
        await click(-3,-1)
        await click(3)
        await button(page,'Terrain').click()
        await shot(page,'terrain')
        assert.equal(await guarded(),true)
        let prompt
        page.once('dialog',async dialog=>{prompt=dialog.type();await dialog.dismiss()})
        await page.reload({timeout:3000}).catch(()=>{})
        assert.equal(prompt,'beforeunload')
        assert.ok(await button(page,'Undo').isEnabled())
        await click(-2,.25)
        await click(2)
        await click(0,1)
        await page.locator('.nothing').waitFor({timeout:3000})
        await shot(page,'no-selection')
        assert.ok(await button(page,'Save').isDisabled())
        assert.ok(await button(page,'Preview').isDisabled())
        await button(page,'Add').click()
        await click(0,1)
        assert.ok(await button(page,'Save').isEnabled())
        await button(page,'Undo').click()
        assert.ok(await button(page,'Save').isDisabled())
        await button(page,'Redo').click()
        await click(-2,.25)
        await click(2)
        await button(page,'Terrain').click()
        await shot(page,'restored')
        await button(page,'Preview').click()
        await button(page,'Materials').click()
        await page.locator('.item-rows li').first().waitFor()
        const report=await (await post(page,crop+'/materials',null)).json()
        assert.deepEqual(totals(report),retained)
        decisions=await (await page.request.get(crop+'/selection')).body()
        assert.equal(decisions.length,85)
        assert.equal(decisions[84],16)
        assert.equal(decisions.filter(n=>n===8).length,2)
        const invalid=Buffer.from(decisions)
        invalid[0]=16
        const update=(seq,data)=>page.request.post(crop+'/selection/'+seq,{headers,data})
        assert.equal((await update(1,decisions)).status(),409)
        assert.equal((await update(2,invalid)).status(),422)
        await button(page,'← Back').click()
        await button(page,'← Back').click()
        await shot(page,'discard')
        await button(page,'Cancel').click()
        await page.route('**/save',r=>r.fulfill({status:507,body:'Could not save this build. Check disk space and permissions, then try again.'}),{times:1})
        await button(page,'Save').click()
        await page.locator('.edit-error').waitFor()
        await shot(page,'save-error')
        await button(page,'Dismiss').click()
        saved=await store(page)
        assert.deepEqual(saved.size,[5,2,3])
        assert.equal(saved.name,'North Dock')
        await shot(page,'saved-viewer')
        assert.equal(await guarded(),false)
        await button(page,'Materials').click()
        await page.locator('.item-rows li').first().waitFor()
        assert.equal(await page.locator('.item-rows li').count(),4)
        await button(page,'Library').click()
        await button(page,'Open a world').waitFor()
        await page.close()
    })
    renameSync(folder,folder+'-away')
    await serve({...env,BLUECRAFTING_JAR:join(dir,'missing')},async()=>{
        const page=await pageFor()
        const response=await page.request.post(origin+'/api/builds/'+saved.id+'/open',{headers})
        assert.ok(response.ok(),await response.text())
        const opened=await response.json()
        assert.deepEqual(opened.saved,saved)
        const path=origin+'/api/worlds/'+opened.job+'/crops/1'
        assert.deepEqual(await (await page.request.get(path+'/data')).body(),raw)
        assert.deepEqual(await (await page.request.get(path+'/selection')).body(),decisions)
        assert.deepEqual(totals(await (await post(page,path+'/materials',null)).json()),retained)
        console.log('Offline restart matched',raw.length,'volume bytes,',decisions.length,'decisions, dimensions and materials. File size',statSync(join(db,'blueprints',saved.token+'.mcbp')).size)
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
