// use the private academy save and accept both suggested heights without editing a field
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {ready3d,preview,rerun,enter}=require('./terrain.cjs')
const {index}=require('./academy.cjs')
const {count}=require('./brush.cjs')

const cases=[
    // name, corners including suggested Y, included positions, uncertain, occupied layers
    ['Lodge',[634,95,836],[662,107,864],885,85,12],
    ['Round tower',[582,94,879],[608,109,905],690,241,16],
    ['Academy',[577,62,1094],[761,318,1299],302045,63835,257],
]

// label individual water, wood and masonry cells independently of the material list
async function swamp(page,min,max,expected){
    const [path,data]=await Promise.all([enter(page,min,max),page.waitForResponse(r=>r.url().endsWith('/data'))])
    await ready3d(page)
    const at=index(await data.body(),false,{min,max})
    const {bytes}=await preview(page,path)
    const wood=new Set(['spruce_fence','spruce_fence_gate','spruce_stairs','spruce_slab'])
    const stone=new Set(['stone_bricks','stone_slab','light_gray_concrete','mossy_cobblestone','andesite','cobblestone','stone_stairs'])
    let k=0,water=0,kept=0,timber=0,masonry=0
    for(let y=min[1];y<=max[1];y++)for(let z=min[2];z<=max[2];z++)for(let x=min[0];x<=max[0];x++){
        const id=at(x,y,z),included=bytes[k++]!==2
        if(id==='water'){
            water++
            kept+=Number(included)
        }else if(wood.has(id)||stone.has(id)){
            assert.ok(included,id+' lost at '+[x,y,z])
            if(wood.has(id))timber++
            else masonry++
        }
    }
    assert.deepEqual({water,kept,timber,masonry},expected)
    console.log('Swamp',min.join(','),{water,kept,timber,masonry})
    await page.close()
}

test(async({dir,pageFor})=>{
    await serve({BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        for(const [name,min,max,included,uncertain,layers] of cases){
            const page=await pageFor()
            await button(page,'Open a world').click()
            await ready(page)
            await outline(page,min,max,{heights:'auto',detect:'default'})
            await page.locator('button[type=submit].primary:not(:disabled)').waitFor()
            assert.equal(await page.getByLabel('Bottom',{exact:true}).inputValue(),String(min[1]))
            assert.equal(await page.getByLabel('Top',{exact:true}).inputValue(),String(max[1]))
            const [data]=await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/data')),
                page.waitForResponse(r=>r.url().endsWith('/terrain/1/result')),
                button(page,'Continue').click().then(()=>game(page)),
            ])
            const crop=data.url().replace(/\/data$/,'')
            const bytes=await data.body()
            assert.deepEqual(JSON.parse(bytes.subarray(4,4+bytes.readUInt32LE())).bounds,{min,max})
            await ready3d(page)
            assert.equal(await count(page),included)
            const initial=await preview(page,crop)
            assert.equal(initial.bytes.filter(n=>n===3).length,uncertain)
            assert.equal(initial.bytes.filter(n=>n===1||n===3).length,included)
            await Promise.all([page.waitForResponse(crop+'/terrain/2/result'),rerun(page)])
            await ready3d(page)
            assert.deepEqual(await preview(page,crop),initial)
            await button(page,'Preview').click()
            await button(page,'Layers').click()
            assert.equal(await page.getByRole('slider',{name:'Layer',exact:true}).getAttribute('max'),String(layers))
            console.log(name,'Y',min[1],'to',max[1],included,'included',uncertain,'uncertain',layers,'layers')
            await page.close()
        }
        await swamp(await pageFor(),[645,93,898],[675,102,932],{water:288,kept:1,timber:55,masonry:127})
        await swamp(await pageFor(),[575,91,915],[602,112,942],{water:488,kept:0,timber:45,masonry:0})
    })
}).catch(error=>{console.error(error);process.exitCode=1})
