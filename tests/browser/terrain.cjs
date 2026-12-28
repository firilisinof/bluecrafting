const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')
const {post,totals}=require('./counts.cjs')
const {shot,frames}=require('./saves.cjs')
const {layer}=require('./harbor.cjs')

const min=[-8,-3,-8],max=[7,12,7]
const key=(x,y,z)=>x+8+16*(z+8+16*(y+3))
function basement(folder){
    // original M00 labels, moved across X, Z and Y section boundaries
    save(folder,{min,max,name:'Cliff house',block:(x,y,z)=>{
        if(x< -8||z< -8||x>7||z>7||y< -3||y>12)return
        if(x>=-4&&x<=1&&z>=-4&&z<=1){
            const edge=x===-4||x===1||z===-4||z===1
            if(y===-1||y===3||y===4)return 'stone'
            if(y>=0&&y<=2)return edge?'stone_bricks':'air'
            if(y>=5&&y<=7&&edge)return 'stone_bricks'
            if(y===8&&z===-4)return 'stone_brick_stairs[half=top,facing=north,shape=straight,waterlogged=false]'
        }
        if(y<=(x< -4?8:2))return 'stone'
    }})
}

const ready3d=page=>page.locator('canvas[data-ready=true]').waitFor()
const decisions=async (page,path)=>(await page.request.get(path+'/selection')).body()
const reports=async (page,path)=>totals(await (await post(page,path+'/materials',null)).json())
async function enter(page,lo=min,hi=max,detect='default',capture=false){
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,lo,hi,{detect})
    await frames(page)
    if(capture)await shot(page,detect?'terrain-map':'terrain-manual')
    const [data]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/data')),
        button(page,'Continue').click().then(()=>game(page)),
    ])
    return data.url().replace(/\/data$/,'')
}
async function preview(page,path){
    await ready3d(page)
    await button(page,'Preview').click()
    await button(page,'Complete model').waitFor()
    const result={bytes:await decisions(page,path),totals:await reports(page,path)}
    await button(page,'← Back').click()
    return result
}
async function rerun(page){
    await button(page,'Terrain options').click()
    await button(page,'Detect terrain').click()
}

module.exports={basement,min,max,key,enter,preview,decisions,reports,rerun,ready3d}

async function checkPlaneRelease(page){
    const allocations=()=>page.evaluate(()=>window.planeCount)
    await button(page,'Preview').click()
    await button(page,'Layers').click()
    await layer(page,3)
    const count=await allocations()
    assert.ok(count>0)
    await button(page,'← Back').click()
    await page.locator('canvas:not([data-layer])').waitFor()
    await button(page,'Preview').click()
    await page.locator('canvas[data-layer="3"]').waitFor()
    assert.equal(await allocations(),count+1,'returning to revealed terrain should release the active plane')
    await button(page,'Complete model').click()
    await page.locator('canvas:not([data-layer])').waitFor()
    await button(page,'← Back').click()
    console.log('Reopening layer 3 allocated a fresh plane after Back to the editor with Terrain shown')
}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    basement(folder)
    const all={stone:1884,stone_bricks:120,stone_brick_stairs:6}
    // three 6 by 6 stone planes, including the uncertain cellar floor
    const expected={...all,stone:108}
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor(p=>p.addInitScript(()=>{
            const create=GPUDevice.prototype.createBuffer
            window.planeCount=0
            GPUDevice.prototype.createBuffer=function(desc){
                if(desc.label==='active plane')window.planeCount++
                return create.call(this,desc)
            }
        }))
        const crop=await enter(page,min,max,'default',true)
        await ready3d(page)
        await frames(page)
        await shot(page,'detected')
        await button(page,'Terrain options').click()
        await shot(page,'terrain-options')
        await page.keyboard.press('Escape')
        const proposed=await preview(page,crop)
        assert.deepEqual(proposed.totals,expected)
        assert.equal(proposed.bytes[key(-2,-1,-2)],3,'buried floor is uncertain')
        assert.equal(proposed.bytes[key(-4,1,-1)],1)
        assert.equal(proposed.bytes[key(5,2,6)],2)
        assert.equal(proposed.bytes.filter(n=>n===2).length,1776)
        assert.equal(proposed.bytes.filter(n=>n===3).length,36)
        await button(page,'Terrain').click()
        await frames(page)
        await shot(page,'terrain-revealed')
        await checkPlaneRelease(page)
        assert.deepEqual(await preview(page,crop),proposed)
        await button(page,'Terrain').click()
        await button(page,'Terrain options').click()
        await button(page,'Clear suggestions').click()
        const manual=await preview(page,crop)
        assert.deepEqual(manual.totals,all)
        assert.ok(manual.bytes.every(n=>n===0))
        await rerun(page)
        assert.deepEqual(await preview(page,crop),proposed)
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await shot(page,'detected-small')

        let resume,arrived
        const held=new Promise(resolve=>{resume=resolve})
        const seen=new Promise(resolve=>{arrived=resolve})
        await page.route('**/terrain/3/result',async route=>{
            const response=await route.fetch()
            arrived()
            await held
            await route.fulfill({response})
        },{times:1})
        await rerun(page)
        await seen
        await page.getByRole('progressbar',{name:'Detecting terrain'}).waitFor()
        await shot(page,'detect-cancel')
        const [cancel]=await Promise.all([
            page.waitForResponse(r=>r.url()===crop+'/terrain/3'&&r.request().method()==='DELETE'),
            button(page,'Cancel').click(),
        ])
        assert.ok(cancel.ok())
        assert.deepEqual(await preview(page,crop),proposed)
        await button(page,'Terrain options').click()
        await button(page,'Clear suggestions').click()
        await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/terrain/3/result')),
            Promise.resolve().then(resume),
        ])
        await frames(page)
        assert.deepEqual(await preview(page,crop),manual)
        await page.route('**/terrain/4',async r=>r.request().method()==='POST'?r.fulfill({status:503,body:'Busy'}):r.continue(),{times:1})
        await rerun(page)
        await page.getByRole('alert').getByText(/Terrain detection failed/).waitFor()
        await shot(page,'detection-failed')
        await button(page,'Dismiss').click()
        await button(page,'Remove').click()
        await page.mouse.click(410,309)
        await frames(page)
        assert.ok(await button(page,'Undo').isEnabled())
        await button(page,'Undo').click()
        assert.deepEqual(await preview(page,crop),manual)
        await rerun(page)
        assert.deepEqual(await preview(page,crop),proposed)
        const headers={Origin:origin,'Content-Type':'application/json'}
        const cancelled=await page.request.delete(crop+'/terrain/30',{headers})
        assert.equal(cancelled.status(),204)
        assert.equal((await page.request.get(crop+'/terrain/30')).status(),200)
        assert.equal(await (await page.request.get(crop+'/terrain/30')).json(),'Cancelled')
        assert.equal((await page.request.post(crop+'/terrain/30',{data:'0',headers})).status(),409)
        assert.equal((await page.request.get(crop+'/terrain/30/result')).status(),409)
        assert.equal((await page.request.post(crop+'/terrain/31',{data:'0',headers})).status(),409)
        await button(page,'← Back').click()
        await button(page,'Discard').click()
        await button(page,'Library').click()
        console.log('Default proposal, floor across three seams, all 2010 cells, reveal, clear, cancel, late result, failure, manual correction and retry passed')
        let release,waiting
        const wait=new Promise(resolve=>{release=resolve})
        const sent=new Promise(resolve=>{waiting=resolve})
        await page.route('**/terrain/1',async route=>{
            if(route.request().method()!=='POST')return route.continue()
            waiting()
            await wait
            await route.continue()
        },{times:1})
        const second=await enter(page)
        await sent
        const skip=button(page,'Skip')
        await skip.waitFor()
        await shot(page,'detect-skip')
        const [cancelledEarly]=await Promise.all([
            page.waitForResponse(r=>r.url()===second+'/terrain/1'&&r.request().method()==='DELETE'),
            skip.click(),
        ])
        assert.ok(cancelledEarly.ok())
        const [obsolete]=await Promise.all([
            page.waitForResponse(r=>r.url()===second+'/terrain/1'&&r.request().method()==='POST'),
            Promise.resolve().then(release),
        ])
        assert.equal(obsolete.status(),409)
        assert.deepEqual(await preview(page,second),manual)
        await button(page,'← Back').click()
        await button(page,'Library').click()
        let calls=0
        page.on('request',req=>{if(req.url().includes('/terrain/'))calls++})
        const third=await enter(page,min,max,false,true)
        assert.deepEqual(await preview(page,third),manual)
        assert.equal(calls,0)
        await page.close()
        console.log('Skip before a delayed POST and explicit opt-out kept all blocks, with no request for manual selection')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
