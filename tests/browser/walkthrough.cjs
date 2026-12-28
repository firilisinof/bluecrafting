// one player session on the private ZIP, then a return with neither original file
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve,origin,ready,game}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {dragToLayer}=require('./harbor.cjs')
const {min,max,index,key}=require('./academy.cjs')
const {section}=require('./sections.cjs')
const {frames,store}=require('./saves.cjs')
const {preview,rerun,ready3d,decisions}=require('./terrain.cjs')
const {change,menu,view,title}=require('./manage.cjs')
const {count}=require('./brush.cjs')
const {check,apply}=require('./wand.cjs')
const {box}=require('./box.cjs')
const {edit}=require('./restore.cjs')
const {pictures,card}=require('./library.cjs')
const {tab}=require('./raw.cjs')
const {report,raw}=require('./resources.cjs')
const {totals}=require('./counts.cjs')

const name='Raya Lucaria',renamed='Academy and garden'
const layer=69,stair=[690,138,1207]

async function importZip(page){
    const open=button(page,'Open a world')
    let resume,readyToCancel
    const held=new Promise(r=>resume=r),pending=new Promise(r=>readyToCancel=r)
    await page.route(/\/api\/worlds\/[a-f0-9]+$/,async route=>{
        const response=await route.fetch()
        readyToCancel(route.request().url())
        await held
        await route.fulfill({response})
    },{times:1})
    await open.click()
    const old=await Promise.race([pending,page.waitForTimeout(10000).then(()=>null)])
    assert.ok(old)
    const deleted=page.waitForResponse(r=>r.url()===old&&r.request().method()==='DELETE')
    await button(page,'Cancel').click()
    await open.waitFor()
    resume()
    assert.equal((await deleted).status(),204)
    assert.equal((await page.request.get(old)).status(),404)
    await open.click()
    await ready(page)
    await outline(page,[685,91,1186],[723,240,1227])
    await button(page,'Continue').click()
    await game(page)
    await ready3d(page)
    assert.equal(await page.locator('.crop-size').innerText(),'39 × 42 × 150')
    await button(page,'← Back').click()
    await ready(page)
    assert.equal(await page.locator('.crop-summary').innerText(),'X 685 to 723 · Z 1186 to 1227 · 39 × 42 × 150')
    await outline(page,min,max,{detect:true})
    const data=page.waitForResponse(r=>r.url().endsWith('/data'))
    await button(page,'Continue').click()
    await ready3d(page)
    assert.equal(await page.locator('.crop-size').innerText(),'185 × 206 × 250')
    const response=await data
    const volume=await response.body()
    const at=index(volume,true)
    for(const z of [1207,1209,1211]){
        assert.deepEqual(at(690,138,z),{Name:'minecraft:cobblestone_stairs',Properties:{
            half:'top',facing:'east',shape:'straight',waterlogged:'false',
        }})
    }
    console.log('Canceled, retried ZIP, revised both footprints and heights. Top east stairs at Y 138 verified.')
    return {path:response.url().replace(/\/data$/,''),volume}
}

async function drag(page,x,y,dx,dy,button='left'){
    await page.mouse.move(x,y)
    await page.mouse.down({button})
    await page.mouse.move(x+dx,y+dy,{steps:6})
    await page.mouse.up({button})
    await frames(page)
}

// align to a known block with the same Fit, orbit, pan and wheel gestures as a player
async function focus(page,point,top=false){
    const options=button(page,'View options')
    if(!await button(page,'Fit').isVisible())await options.click()
    await button(page,'Fit').click()
    if(await options.getAttribute('aria-expanded')==='true')await options.click()
    await frames(page)
    const b=await page.locator('canvas').boundingBox()
    const cx=b.x+b.width/2,cy=b.y+b.height/2
    const width=391*Math.SQRT1_2
    const scale=Math.min((b.width-100)/width,(b.height-164)/(250*Math.cos(.54)+width*Math.sin(.54)))
    await drag(page,cx,cy,87,top?125:-60)
    const yaw=Math.PI/4-87*.009,pitch=top?1.568:0
    const project=(x,y,z)=>{
        const a=x-669,h=y-194.5,c=z-1196.5
        return [scale*(a*Math.cos(yaw)-c*Math.sin(yaw)),
            scale*((a*Math.sin(yaw)+c*Math.cos(yaw))*Math.sin(pitch)-h*Math.cos(pitch))]
    }
    const [dx,dy]=project(...point).map(n=>-Math.round(n))
    await page.keyboard.down('Shift')
    await drag(page,cx,cy,dx,dy)
    await page.keyboard.up('Shift')
    await page.mouse.move(cx,cy)
    for(let i=0;i<3;i++){
        await page.mouse.wheel(0,-360)
        await frames(page)
    }
    return (x,y,z)=>{
        const [u,v]=project(x,y,z)
        return [cx+(dx+u)*Math.exp(2.7),cy+(dy+v)*Math.exp(2.7)]
    }
}

async function inspectStair(page){
    await section(page,'Z',stair[2])
    const target=await focus(page,stair)
    const label=page.locator('.pick-label')
    const pick=async (x,y,hit)=>{
        await page.keyboard.press('Escape')
        await label.waitFor({state:'hidden'})
        await page.mouse.click(...target(stair[0]+x,stair[1]+y,stair[2]))
        await frames(page)
        if(hit)await label.filter({hasText:/cobblestone stairs · X 690 · Y 138 · Z 1207/i}).waitFor({timeout:2000})
        else assert.ok(await label.isHidden())
    }
    await pick(.25,-.25,true)
    await pick(-.25,.25,true)
    await pick(.25,.25,true)
    await pick(-.25,-.25,false)
    console.log('Section side picks confirmed the upper slab, east foot and empty lower west quadrant')
}

async function correct(page,path){
    const baseline=await preview(page,path)
    const total=await count(page)
    assert.equal(total,282360)
    assert.equal(baseline.bytes.length,9527516)
    await inspectStair(page)
    await section(page,'Z',1199)
    const target=await focus(page,[695,133,1199])
    const footing=target(690,134,1199)
    const cliff=target(695,133,1199)
    const label=page.locator('.pick-label')
    for(const dx of [60,-60]){
        await button(page,'Brush').click()
        await drag(page,...footing,dx,0,'right')
        await page.keyboard.press('Escape')
        await page.mouse.click(...footing)
        await label.filter({hasText:/andesite · X 690 · Y 134 · Z 1199 · Uncertain/i}).waitFor({timeout:2000})
        assert.ok(await button(page,'Undo').isDisabled())
    }
    // only one of these six grass blocks still needs correction
    for(let x=692;x<=697;x++)assert.equal(baseline.bytes[key(x,133,1199)],x===696?3:2)
    await button(page,'Terrain').click()
    await frames(page)
    await page.mouse.click(...cliff)
    await label.filter({hasText:/grass block · X 695 · Y 133 · Z 1199 · Excluded/i}).waitFor({timeout:2000})

    await button(page,'Wand').click()
    await page.mouse.click(...cliff)
    await check(page,6)
    await apply(page)
    assert.equal(await count(page),total-1)
    await page.keyboard.press('Escape')
    await button(page,'Terrain').click()
    await frames(page)
    await button(page,'Remove').click()
    await page.mouse.click(...footing)
    await page.locator('.edit-tools[data-count="'+(total-2)+'"]').waitFor({timeout:2000})
    await button(page,'Add').click()
    await page.mouse.click(...footing)
    await page.locator('.edit-tools[data-count="'+(total-1)+'"]').waitFor({timeout:2000})
    await page.keyboard.press('Escape')
    for(const n of [2,1,0]){
        await button(page,'Undo').click()
        assert.equal(await count(page),total-n)
    }
    assert.ok((await preview(page,path)).bytes.equals(baseline.bytes),'three undos restore every suggestion')
    for(const n of [1,2,1]){
        await button(page,'Redo').click()
        assert.equal(await count(page),total-n)
    }
    await section(page,'')
    await button(page,'Box').click()
    await button(page,'Add').click()
    await box(page,[700,133,1199],[700,134,1199])
    await check(page,2)
    await apply(page)
    await box(page,[651,131,1250])
    await check(page,1)
    await apply(page)
    await page.keyboard.press('Escape')
    // the flower and its support were excluded, the step was already included
    assert.equal(baseline.bytes[key(651,131,1250)],3)
    assert.equal(await count(page),total+1)
    const expected=Buffer.from(baseline.bytes)
    for(let x=692;x<=697;x++)expected[key(x,133,1199)]|=8
    for(const p of [[690,134,1199],[700,133,1199],[700,134,1199],[651,131,1250]])expected[key(...p)]|=16
    for(const show of [true,false,true]){
        const toggle=button(page,'Terrain')
        if(await toggle.getAttribute('aria-pressed')!==String(show))await toggle.click()
        const result=await preview(page,path)
        assert.ok(result.bytes.equals(expected),'unexpected decisions with Terrain '+show)
        assert.equal(result.totals.grass_block,8086)
        assert.equal(result.totals.cornflower,133)
        assert.equal(result.totals.andesite,7702)
        assert.equal(result.totals.stone,112288)
    }
    await button(page,'Box').click()
    await button(page,'Remove').click()
    await box(page,min,max)
    await check(page,1711463)
    await apply(page)
    await page.locator('.nothing').waitFor()
    assert.ok(await button(page,'Save').isDisabled())
    assert.ok(await button(page,'Preview').isDisabled())
    await button(page,'Undo').click()
    await page.keyboard.press('Escape')
    await Promise.all([page.waitForResponse('**/terrain/2/result'),rerun(page)])
    await ready3d(page)
    assert.ok((await preview(page,path)).bytes.equals(expected),'empty selection, Undo and another detection kept the edits')
    console.log('Marked six cliff blocks, corrected footing, undid and redid three groups, restored garden and pinned step, disabled empty Save and redetected. Included',await count(page))
    await change(page,await page.locator('.topbar strong').innerText(),name)
    const saved=await store(page)
    assert.equal(saved.name,name)
    assert.deepEqual(saved.size,[185,249,206])
    await title(page,name)
    return {expected,saved}
}

async function awkward(page){
    assert.equal(await page.locator('canvas').count(),1)
    await button(page,'Layers').click()
    // occupied layers span Y 70 through 318, the crop still retains Y 319
    await dragToLayer(page,layer,249)
    const target=await focus(page,stair,true)
    await page.mouse.click(...target(...stair))
    const label=page.locator('.pick-label')
    const visible=async()=>{
        await label.filter({hasText:'Cobblestone Stairs'}).waitFor({timeout:2000})
        assert.equal(await label.innerText(),'Cobblestone Stairs')
    }
    await visible()
    await button(page,'← Previous').click()
    await label.waitFor({state:'hidden'})
    await button(page,'Next →').click()
    await visible()
    await button(page,'Complete model').click()
    await visible()
    await button(page,'Layers').click()
    await visible()
    await button(page,'View options').click()
    const lower=page.getByLabel('Lower layers',{exact:true})
    assert.equal(await lower.inputValue(),'dimmed')
    await lower.selectOption('hidden')
    await button(page,'View options').click()
    await button(page,'Measure').click()
    await page.mouse.click(...target(...stair))
    await page.getByText('Pick the second block',{exact:true}).waitFor()
    await page.mouse.click(...target(690,138,1211))
    await page.getByText('5 blocks · 3 between',{exact:true}).waitFor({timeout:2000})
    await button(page,'Inspect').click()
    await visible()
    // look up at the underside from the west and pick the exposed half of the slab
    await drag(page,650,398,96,-264)
    await visible()
    await page.keyboard.press('Escape')
    await label.waitFor({state:'hidden'})
    const [x,y]=target(...stair)
    await page.mouse.click(x-4,y-4)
    await visible()
    await drag(page,650,398,-96,264)
    await visible()
    assert.doesNotMatch(await page.locator('body').innerText(),/X [0-9]|Y [0-9]|Z [0-9]|[0-9] ×/)
    console.log('Slider click and drag, stair on layer 69, cut and return, orbit, layer-only view and five-block span verified')
}

async function compareRows(page,rows){
    await page.waitForFunction(count=>{
        const imgs=[...document.querySelectorAll('.item-rows img')]
        return document.querySelector('#material-items')?.getAttribute('aria-busy')==='false'
            &&imgs.length===count&&imgs.every(img=>img.naturalWidth===64)
    },rows.length,{timeout:5000})
    const shown=await page.locator('.item-rows li').evaluateAll(rows=>rows.map(r=>[r.children[1].innerText,r.children[2].innerText]))
    assert.deepEqual(shown,rows.map(r=>[r.name,r.total===null?'?':r.total.toLocaleString('en-US')]))
}

async function supplies(page,path){
    const all=await report(page,path),slice=await report(page,path,layer-1),below=await report(page,path,layer-2)
    assert.equal(totals(all).cobblestone_stairs,558)
    assert.equal(totals(slice).cobblestone_stairs,3)
    assert.equal(totals(slice).stone,948)
    assert.equal(raw(all).cobblestone,170807)
    assert.equal(raw(all).coal,22873)
    assert.equal(raw(slice).cobblestone,1179)
    assert.equal(raw(slice).coal,164)
    await button(page,'Materials').click()
    await compareRows(page,slice.items)
    await tab(page).click()
    await compareRows(page,slice.resources)
    await button(page,'Whole build').click()
    await compareRows(page,all.resources)
    await button(page,'← Previous').click()
    await page.locator('canvas[data-layer="68"]').waitFor()
    await button(page,'View options').click()
    await page.getByLabel('Lower layers',{exact:true}).selectOption('visible')
    await button(page,'View options').click()
    await drag(page,650,398,90,-90)
    await compareRows(page,all.resources)
    await tab(page,'Blocks').click()
    await compareRows(page,all.items)
    await button(page,'This layer').click()
    await compareRows(page,below.items)
    await button(page,'Next →').click()
    await compareRows(page,slice.items)
    await tab(page).click()
    await compareRows(page,slice.resources)
    await page.keyboard.press('Escape')
    console.log('Verified every quantity and picture in both tabs at both scopes. Items and resources',all.items.length,all.resources.length,
        'layer',slice.items.length,slice.resources.length,'whole and layer cobblestone',raw(all).cobblestone,raw(slice).cobblestone,'coal',raw(all).coal,raw(slice).coal)
    return {all,slice}
}

async function reopen(page,state){
    const sizes=await pictures(page,1)
    assert.equal(await card(page,name).locator('small').innerText(),'185 × 206 × 249')
    const [opened]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/open')),
        card(page,name).locator('.thumbnail').click(),
    ])
    await view(page)
    const path=origin+'/api/worlds/'+(await opened.json()).job+'/crops/1'
    assert.ok((await (await page.request.get(path+'/data')).body()).equals(state.volume))
    assert.ok((await decisions(page,path)).equals(state.expected))
    await title(page,name)
    await change(page,name,'Wrong guide','Cancel')
    await title(page,name)
    await change(page,name,renamed)
    await title(page,renamed)
    await awkward(page)
    assert.deepEqual(await supplies(page,path),state.plans)
    await button(page,'Library').click()
    await button(page,renamed).waitFor()
    assert.deepEqual(await pictures(page,1),sizes)
    assert.equal(await card(page,name).count(),0)
    const revision=await edit(page,renamed)
    await button(page,'Box').click()
    await button(page,'Add').click()
    await box(page,[695,133,1199])
    await check(page,1)
    await apply(page)
    const changed=Buffer.from(state.expected)
    changed[key(695,133,1199)]=2|16
    assert.ok((await preview(page,revision)).bytes.equals(changed))
    const saved=await store(page)
    assert.equal(saved.id,state.saved.id)
    assert.notEqual(saved.token,state.saved.token)
    await button(page,'Library').click()
    await menu(page,renamed,'Delete')
    await button(page,'Cancel').click()
    const [result]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/open')),
        button(page,renamed).click(),
    ])
    await view(page)
    const final=origin+'/api/worlds/'+(await result.json()).job+'/crops/1'
    assert.ok((await decisions(page,final)).equals(changed))
    assert.ok((await (await page.request.get(final+'/data')).body()).equals(state.volume))
    assert.equal(totals(await report(page,final)).grass_block,8087)
    await button(page,'Library').click()
    await menu(page,renamed,'Delete')
    const deletion=page.waitForResponse(r=>r.request().method()==='DELETE'&&r.url().includes('/api/builds/'))
    await button(page,'Delete').click()
    assert.equal((await deletion).status(),204)
    await page.locator('.library').waitFor({state:'detached'})
    await button(page,'Open a world').waitFor()
    assert.deepEqual(await (await page.request.get(origin+'/api/builds')).json(),[])
    console.log('Offline restart, size, thumbnail, rename, recovery of excluded grass, two intact volumes and both Delete choices passed')
}

test(async({dir,pageFor})=>{
    const db=join(dir,'db'),size={width:1440,height:900}
    let state
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor(null,1,size)
        const {volume,path}=await importZip(page)
        const {expected,saved}=await correct(page,path)
        await awkward(page)
        const plans=await supplies(page,path)
        assert.ok((await decisions(page,path)).equals(expected))
        state={expected,saved,volume,plans}
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'absent'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor(null,1,size)
        await reopen(page,state)
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
