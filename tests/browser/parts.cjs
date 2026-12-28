// replay small roof and wall picks and the five M10 academy clicks with untouched wand settings
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {frames,store}=require('./saves.cjs')
const {min,max,index,key,focus}=require('./academy.cjs')
const {enter,preview,ready3d}=require('./terrain.cjs')
const {count}=require('./brush.cjs')
const {check,apply}=require('./wand.cjs')
const {edit}=require('./restore.cjs')
const {automatic}=require('./buildings.cjs')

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

// one course of the exposed roof including unlit campfires used between the slabs
function slope(side){
    return (at,x,y,z)=>{
        const d=side*(z-850)
        return x>=640&&x<=655&&d>=1&&d<=5&&y===106-Math.floor(d/2)
            &&['campfire','spruce_slab','spruce_stairs'].includes(at(x,y,z))
    }
}
const panel=(_,x,y,z)=>x>=653&&x<=654&&y>=97&&y<=103&&z===854
// read across each row from the base to the peak, leaving the shutters and openings out
const east=['#..######','##.######','#########','#########','##.####.#','##.####..','########.','..#####..','....#....']
const gable=(_,x,y,z)=>x===654&&east[y-97]?.[z-846]==='#'
// inclusive runs across the eastern landing and the narrow stairwell inside the tower
const run=(x,[lo,hi]=[])=>x>=lo&&x<=hi
const landingRows=[[598,598],[597,599],[597,601],[596,601],[596,601],[597,599],[598,598]]
const stairCourses=[[593,595],[593,594],[593,593],[593,594],[594,594]]
const landing=(_,x,y,z)=>y===97&&run(x,landingRows[z-889])
const stairs=(_,x,y,z)=>z===891&&run(x,stairCourses[y-98])
function dome(at,x,y,z){
    if(!at(x,y,z).includes('deepslate'))return false
    for(let i=y+1;i<=109;i++)if(at(x,i,z).includes('deepslate'))return false
    return true
}

async function small(page,min,max,clicks){
    const {crop,bytes}=await automatic(page,min,max)
    const at=index(bytes,false,{min,max})
    const base=await count(page)
    const initial=await preview(page,crop)
    for(const [x,y,size,inside] of clicks){
        const expected=Buffer.from(initial.bytes)
        let k=0,labels=0
        for(let h=min[1];h<=max[1];h++)for(let z=min[2];z<=max[2];z++)for(let i=min[0];i<=max[0];i++){
            if(inside(at,i,h,z)){
                assert.ok(expected[k]===1||expected[k]===3)
                expected[k]|=8
                labels++
            }
            k++
        }
        assert.equal(labels,size)
        await button(page,'Wand').click()
        await frames(page)
        await page.mouse.click(x,y)
        await check(page,size)
        await apply(page)
        await ready3d(page)
        assert.equal(await count(page),base-size)
        assert.ok((await preview(page,crop)).bytes.equals(expected),'unexpected pick at '+[x,y])
        await button(page,'Undo').click()
        await page.keyboard.press('Escape')
        assert.deepEqual(await preview(page,crop),initial)
        console.log('Initial view click',x,y,'matched all',size,'blocks and Undo restored all totals')
    }
    await page.close()
}

test(async({dir,pageFor})=>{
    const db=join(dir,'db')
    let saved,last
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const desktop=()=>pageFor(null,1,{width:1440,height:900})
        await small(await desktop(),[634,95,836],[662,107,864],[
            [720,430,77,slope(1)],[770,470,77,slope(1)],[700,400,77,slope(1)],[820,400,80,slope(-1)],
            [735,530,14,panel],[828,503,60,gable],
        ])
        await small(await desktop(),[582,94,879],[608,109,905],[
            [700,360,92,dome],[745,398,92,dome],[655,397,92,dome],
            [780,560,25,landing],[735,530,9,stairs],
        ])
        const page=await desktop()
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
