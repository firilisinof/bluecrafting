// use the private academy save and accept both suggested heights without editing a field
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {outline}=require('./fixture.cjs')
const {ready3d,preview,rerun}=require('./terrain.cjs')
const {count}=require('./brush.cjs')

const cases=[
    // name, corners including suggested Y, included positions, uncertain, occupied layers
    ['Lodge',[634,95,836],[662,107,864],885,85,12],
    ['Round tower',[582,94,879],[608,109,905],690,241,16],
    ['Academy',[577,62,1094],[761,318,1299],302836,64626,257],
]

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
    })
}).catch(error=>{console.error(error);process.exitCode=1})
