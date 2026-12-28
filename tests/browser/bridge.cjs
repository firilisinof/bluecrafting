// replay the frozen detector's hardest case, then restore both stone piers
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {enter,preview,rerun,ready3d}=require('./terrain.cjs')
const {check,apply}=require('./wand.cjs')
const {box}=require('./box.cjs')
const {edit}=require('./restore.cjs')
const {frames,shot,store}=require('./saves.cjs')

const min=[-12,-6,-10],max=[12,10,10]
function bridge(x,y,z){
    if(Math.abs(x)>8||Math.abs(z)>2)return
    if(y===4&&Math.abs(z)===2)return 'cobblestone_wall[up=true,north=none,east=low,south=none,west=low,waterlogged=false]'
    if(y===3)return 'stone'
    if(Math.abs(x)>=3&&Math.abs(x)<=6&&(y===2||Math.abs(x)>=5&&y>=-4&&y<=1))return 'stone'
}

function ravine(folder){
    save(folder,{min,max,name:'Ravine bridge',block:(x,y,z)=>{
        const id=bridge(x,y,z)
        if(id)return id
        const grade=Math.abs(x)>=7?2:-5
        if(grade===-5&&y===-4)return 'water[level=0]'
        if(y===grade)return 'grass_block'
        if(y<grade)return y>=grade-2?'dirt':'stone'
    }})
}

function compare(bytes){
    let missed=0,extra=0,inside=0
    for(let k=0;k<25*17*21;k++){
        if(!bytes[k])continue
        const wanted=bridge(k%25-12,Math.floor(k/525)-6,Math.floor(k/25)%21-10)
        const kept=bytes[k]&16||(!(bytes[k]&8)&&(bytes[k]&3)!==2)
        if(wanted)inside++
        if(wanted&&!kept)missed++
        if(!wanted&&kept)extra++
    }
    assert.equal(inside,279)
    return {missed,extra}
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    ravine(folder)
    let saved,corrected
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:folder},async()=>{
        const page=await pageFor()
        const crop=await enter(page,min,max)
        await ready3d(page)
        const original=await preview(page,crop)
        assert.deepEqual(compare(original.bytes),{missed:76,extra:0})
        await frames(page)
        await shot(page,'bridge-detected')
        await button(page,'Box').click()
        await button(page,'Add').click()
        for(const [a,b,n] of [[[-6,-4,-2],[-5,1,2],60],[[5,-4,-2],[6,1,2],60],[[-6,2,-2],[6,2,2],40]]){
            await box(page,a,b)
            await check(page,n)
            await apply(page)
        }
        await page.keyboard.press('Escape')
        await button(page,'Terrain').click()
        corrected=await preview(page,crop)
        assert.deepEqual(compare(corrected.bytes),{missed:0,extra:0})
        assert.deepEqual(corrected.totals,{stone:245,cobblestone_wall:34})
        for(let i=0;i<3;i++)await button(page,'Undo').click()
        assert.deepEqual(await preview(page,crop),original)
        for(let i=0;i<3;i++)await button(page,'Redo').click()
        await Promise.all([page.waitForResponse(crop+'/terrain/2/result'),rerun(page)])
        assert.deepEqual(await preview(page,crop),corrected)
        await frames(page)
        await shot(page,'bridge-restored')
        saved=await store(page)
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'none'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const crop=await edit(page,saved.name)
        assert.deepEqual(await preview(page,crop),corrected)
        await page.close()
    })
    console.log('Restored all 76 missed bridge positions in three boxes, no extras, Undo, Redo, detection and offline reopen match')
}).catch(error=>{console.error(error);process.exitCode=1})
