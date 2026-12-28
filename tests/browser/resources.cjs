// read the two academy crops and replay the server's shopping lists with a separate inventory
const assert=require('node:assert/strict')
const {spawnSync}=require('node:child_process')
const {join}=require('node:path')
const {test,serve,button}=require('./runtime.cjs')
const {totals,post}=require('./counts.cjs')
const {store,frames}=require('./saves.cjs')
const {tab}=require('./raw.cjs')
const {ready3d,enter,rerun}=require('./terrain.cjs')
const {edit}=require('./restore.cjs')
const {min,max}=require('./academy.cjs')

const raw=report=>Object.fromEntries(report.resources.map(r=>[r.id,r.total]))
async function report(page,path,layer=null){
    const res=await post(page,path+'/materials',layer)
    assert.ok(res.ok(),await res.text())
    return res.json()
}

function combine(scopes,field){
    const result={}
    for(const scope of scopes){
        for(const row of scope[field]){
            assert.ok(Number.isSafeInteger(row.total)&&row.total>0,'unresolved '+row.id)
            result[row.id]=(result[row.id]||0)+row.total
        }
    }
    return result
}
function replay(plans){
    const command=process.env.CHECK_PLAN||'target/debug/examples/check_plan'
    const result=spawnSync(command,[process.env.BLUECRAFTING_JAR,'--stdin'],{input:JSON.stringify(plans),encoding:'utf8'})
    if(result.error)throw result.error
    assert.equal(result.status,0,result.stderr)
    console.log(result.stdout.trim())
}
async function compare(page,path,label){
    const all=await report(page,path)
    const layers=[]
    for(let i=0;i<max[1]-min[1]+1;i++)layers.push(await report(page,path,i))
    assert.deepEqual(combine(layers,'items'),totals(all))
    const whole=combine([all],'resources'),trips=combine(layers,'resources')
    assert.deepEqual(Object.keys(whole).sort(),Object.keys(trips).sort())
    const savings={}
    for(const id in whole){
        assert.ok(whole[id]<=trips[id],id+' exceeded separate plans')
        if(whole[id]<trips[id])savings[id]=trips[id]-whole[id]
    }
    assert.ok(savings.coal>0 && savings.cobblestone>0)
    const sample=Object.fromEntries(['cobblestone','andesite','coal','cobbled_deepslate','clay_ball','sand','oak_log']
        .map(id=>[id,[whole[id],trips[id]]]))
    console.log(label,all.items.length,'items',all.resources.length,'resources, whole / separate',sample,
        Object.keys(savings).length,'smaller totals, savings',savings)
    replay([all,...layers])
    return all
}

module.exports={raw,report,replay}

if(require.main===module)test(async({dir,pageFor})=>{
    const db=join(dir,'db')
    let saved,before
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const tower=await pageFor()
        const crop=await enter(tower,[685,91,1186],[723,240,1227],false)
        await ready3d(tower)
        const sample=await report(tower,crop,168-91)
        assert.deepEqual(totals(sample),{deepslate_bricks:8,polished_deepslate_wall:4,andesite_wall:4,stone:3})
        assert.deepEqual(raw(sample),{cobbled_deepslate:16,andesite:6,cobblestone:3,coal:1})
        console.log('Layer 78, all 19 hand-counted tower positions',raw(sample))
        await tower.close()
        const page=await pageFor()
        const path=await enter(page,min,max,false)
        await ready3d(page)
        const full=await compare(page,path,'Full rectangle')
        await Promise.all([page.waitForResponse('**/terrain/1/result'),rerun(page)])
        await ready3d(page)
        saved=await store(page)
        before=await report(page,path)
        assert.ok(raw(before).cobblestone<raw(full).cobblestone)
        // separate calculation for the default footprint and suggestions
        assert.equal(before.resources.length,93)
        const amounts=raw(before)
        for(const [id,n] of Object.entries({cobblestone:170800,andesite:26171,coal:22873,
            cobbled_deepslate:15164,clay_ball:13355,sand:5223,oak_log:2451})){
            assert.equal(amounts[id],n,id)
        }
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'missing'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const path=await edit(page,saved.name)
        const reopened=await compare(page,path,'Offline saved selection')
        assert.deepEqual(reopened,before)
        await button(page,'Preview').click()
        await button(page,'Materials').click()
        await tab(page).click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===93&&images.every(img=>img.naturalWidth===64)
        })
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        const panel=page.getByRole('tabpanel',{name:'Raw resources'})
        assert.ok(await panel.evaluate(el=>el.clientWidth===el.scrollWidth&&el.scrollHeight>el.clientHeight))
        const shown=await panel.locator('.item-rows li').evaluateAll(rows=>rows.map(r=>[r.children[1].innerText,r.children[2].innerText]))
        assert.deepEqual(shown,before.resources.map(r=>[r.name,r.total.toLocaleString('en-US')]))
        assert.deepEqual(shown.slice(0,3),[['Cobblestone','170,800'],['Andesite','26,171'],['Coal','22,873']])
        console.log('First three rows in the saved guide',shown.slice(0,3))
        console.log('Offline guide showed all',shown.length,'names, icons and grouped totals at 820 px')
        console.log('Identical resources, items and notices on restart with both inputs disconnected')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
