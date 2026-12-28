const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {harbor,preview,layer}=require('./harbor.cjs')

const expected=[
    {'Stone Bricks':92,Cobblestone:22,Glass:9,'Stone Brick Stairs':9,'Oak Planks':8,'Stone Brick Slab':8},
    {Cobblestone:22,'Oak Planks':8},
    {'Stone Bricks':22},{'Stone Bricks':13,Glass:9},{'Stone Bricks':13,'Stone Brick Stairs':9},
    {'Stone Bricks':22},{'Stone Bricks':22,'Stone Brick Slab':8},
]
async function list(page,items){
    const rows=page.locator('.item-rows li')
    try{
        await page.waitForFunction(want=>{
            const rows=Array.from(document.querySelectorAll('.item-rows li'))
            return rows.length===Object.keys(want).length&&rows.every(row=>{
                const [pic,name,total]=row.children
                return pic.naturalWidth===64&&name.innerText in want&&String(want[name.innerText])===total.innerText
            })
        },items,{timeout:4200})
    }catch{
        console.log('Expected',items,'got',await page.locator('#materials').innerText())
        throw Error('Wrong totals or missing images')
    }
    const names=await rows.evaluateAll(rr=>rr.map(row=>row.children[1].innerText))
    assert.deepEqual(names.toSorted(),Object.keys(items).toSorted())
}

module.exports={list,expected}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    harbor(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const read=items=>list(page,items)
        const shot=async n=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,n+'.png')})}
        const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
        const requests=[]
        page.on('request',req=>{if(req.url().endsWith('/materials'))requests.push(req.postDataJSON())})
        await page.setViewportSize({width:1440,height:900})
        await preview(page)
        const panel=page.getByRole('complementary',{name:'Materials'})
        const open=button(page,'Materials')
        const scope=button(page,'This layer')
        const whole=button(page,'Whole build')
        await button(page,'Layers').click()
        await layer(page,4)
        assert.ok(await panel.isHidden())
        assert.equal(requests.length,0)
        await page.route('**/materials',async route=>{
            await page.getByText('Counting…',{exact:true}).waitFor()
            await shot('blocks-counting')
            await route.continue()
        },{times:1})
        await page.route('**/game/icons',r=>r.fulfill({status:503,body:'The pictures could not be read.'}),{times:1})
        await open.click()
        await button(page,'Retry').waitFor()
        assert.equal(await page.locator('.item-rows li').count(),2)
        await shot('icons-retry')
        await button(page,'Retry').click()
        await read(expected[4])
        await shot('blocks-layer')
        assert.equal(await scope.getAttribute('aria-pressed'),'true')
        for(const n of [1,2,3,4,5,6]){
            await layer(page,n)
            await read(expected[n])
        }
        await whole.click()
        await read(expected[0])
        const icons=await page.locator('.item-rows img').evaluateAll(async pics=>{
            const g=new OffscreenCanvas(64,64).getContext('2d')
            return pics.map(pic=>{
                g.clearRect(0,0,64,64)
                g.drawImage(pic,0,0)
                const raw=new Uint32Array(g.getImageData(0,0,64,64).data.buffer)
                return {colors:new Set(raw).size,pixels:raw.filter(n=>n).length}
            })
        })
        console.log('Harbor Gate inventory icons',icons)
        assert.ok(icons.every(icon=>icon.colors>=3&&icon.pixels>100&&icon.pixels<3900))
        const before=requests.length
        await layer(page,2)
        await button(page,'View options').click()
        await page.getByLabel('Lower layers',{exact:true}).selectOption('hidden')
        await button(page,'View options').click()
        await page.mouse.move(640,475)
        await page.mouse.down()
        await page.mouse.move(832,530,{steps:10})
        await page.mouse.up()
        await button(page,'Complete model').click()
        await frames()
        await read(expected[0])
        assert.equal(requests.length,before)
        await shot('blocks-whole')
        await button(page,'Layers').click()
        await frames()
        await scope.click()
        await read(expected[2])

        // return an old request after the final scope is already on screen
        let release,paused
        const resumed=new Promise(r=>release=r)
        const waiting=new Promise(r=>paused=r)
        await page.route('**/materials',async route=>{
            const reply=await route.fetch()
            paused()
            await resumed
            await route.fulfill({response:reply})
        },{times:1})
        await layer(page,3)
        await waiting
        await page.getByText('Updating…',{exact:true}).waitFor()
        await read(expected[2])
        assert.equal(await page.locator('.materials-list').getAttribute('aria-busy'),'true')
        await shot('blocks-updating')
        await layer(page,4)
        await read(expected[4])
        await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/materials')),
            Promise.resolve().then(()=>release()),
        ])
        await frames()
        await read(expected[4])
        await open.click()
        await panel.waitFor({state:'hidden'})
        const closed=requests.length
        await layer(page,1)
        await frames()
        assert.equal(requests.length,closed)
        await page.setViewportSize({width:820,height:610})
        await page.route('**/materials',r=>r.fulfill({status:503,body:'The selection changed. Reopen Materials.'}),{times:1})
        await open.click()
        await button(page,'Retry').waitFor({timeout:2000})
        assert.equal(await page.locator('.item-rows li').count(),0)
        await shot('blocks-retry')
        await button(page,'Retry').click()
        await read(expected[1])
        await whole.click()
        await read(expected[0])
        await shot('blocks-small')
        assert.ok(await panel.evaluate(el=>el.scrollWidth===el.clientWidth))
        await page.keyboard.press('Escape')
        await panel.waitFor({state:'hidden'})
        assert.equal(await page.locator('canvas').count(),1)
        await page.close()
        console.log('Closed by default, both scopes, all six layers, clipped view, orbit, late response, retry and small desktop passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
