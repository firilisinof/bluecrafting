// replay the five M10 clicks against the private academy with untouched wand settings
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {frames,store}=require('./saves.cjs')
const {min,max,index,key,focus}=require('./academy.cjs')
const {enter,preview,ready3d}=require('./terrain.cjs')
const {count}=require('./brush.cjs')
const {check,apply}=require('./wand.cjs')
const {edit}=require('./restore.cjs')

const parts=[
    {seed:[650,212,1260],rx:-48,ry:-31,zoom:2,lo:[650,211,1252],hi:[650,213,1268],
        materials:{cobblestone_slab:14,cobblestone_stairs:6,stone:4,andesite_wall:8}},
    {seed:[643,246,1237],rx:-107,ry:-21,zoom:2,lo:[643,230,1237],hi:[643,247,1237],
        materials:{stone:18}},
    {seed:[678,217,1204],rx:19,ry:-21,zoom:3,lo:[676,212,1201],hi:[680,223,1205],
        materials:{deepslate_bricks:42,polished_deepslate_wall:1,dark_oak_fence:1,iron_bars:1}},
    {seed:[712,181,1153],rx:87,ry:-31,zoom:2,lo:[701,161,1153],hi:[715,184,1153],
        materials:{light_gray_concrete:13,andesite_wall:24,stone:34,stone_bricks:31,polished_andesite:5,
            andesite_stairs:4,andesite:8,stone_stairs:4,light_gray_concrete_powder:20,light_gray_wool:19,
            cobblestone_slab:3,cobblestone_stairs:2,andesite_slab:1}},
    {seed:[656,133,1264],rx:-78,ry:-50,zoom:3,lo:[655,123,1262],hi:[657,155,1274],
        materials:{stone:19,smooth_basalt:115,tuff:16}},
]

function verify(at,original,after,{seed,lo,hi,materials}){
    assert.equal(after[key(...seed)],original[key(...seed)]|8)
    const changes={},lower=[...max],upper=[...min]
    for(let i=0;i<original.length;i++){
        if(original[i]===after[i])continue
        assert.equal(after[i],original[i]|8)
        const p=[min[0]+i%185,min[1]+Math.floor(i/(185*206)),min[2]+Math.floor(i/185)%206]
        for(let a=0;a<3;a++){
            lower[a]=Math.min(lower[a],p[a])
            upper[a]=Math.max(upper[a],p[a])
        }
        const id=at(...p)
        changes[id]=(changes[id]||0)+1
    }
    assert.deepEqual(lower,lo)
    assert.deepEqual(upper,hi)
    assert.deepEqual(changes,materials)
}

test(async({dir,pageFor})=>{
    const db=join(dir,'db')
    let saved,last
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor(null,1,{width:1440,height:900})
        const [path,data]=await Promise.all([enter(page,min,max),page.waitForResponse(r=>r.url().endsWith('/data'))])
        await ready3d(page)
        const at=index(await data.body())
        const base=await count(page)
        const initial=await preview(page,path)
        for(const part of parts){
            const project=await focus(page,part.seed,part)
            const pos=project(...part.seed)
            await page.mouse.click(...pos)
            const [x,y,z]=part.seed
            await page.locator('.pick-label:visible').filter({hasText:new RegExp('X '+x+'.*Y '+y+'.*Z '+z)}).waitFor({timeout:3000})
            await button(page,'Wand').click()
            await frames(page)
            const size=Object.values(part.materials).reduce((a,b)=>a+b,0)
            await page.mouse.click(...pos)
            await check(page,size)
            await apply(page)
            await ready3d(page)
            assert.equal(await count(page),base-size)
            last=await preview(page,path)
            verify(at,initial.bytes,last.bytes,part)
            console.log(part.seed.join(','),size,'blocks within',part.lo.join(','),'to',part.hi.join(','))
            if(part!==parts.at(-1)){
                await button(page,'Undo').click()
                assert.equal(await count(page),base)
                await page.keyboard.press('Escape')
            }
        }
        saved=await store(page)
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'gone'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const path=await edit(page,saved.name)
        assert.deepEqual(await preview(page,path),last)
        await page.close()
        console.log('The saved cliff edit and materials matched after reopening offline')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
