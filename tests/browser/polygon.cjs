const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve,ready,game,origin}=require('./runtime.cjs')
const {save,byte}=require('./fixture.cjs')
const {preview,ready3d,decisions,rerun}=require('./terrain.cjs')
const {shot,store,frames,front}=require('./saves.cjs')
const {menu}=require('./manage.cjs')

const min=[-3,-1,-1],max=[3,1,2], name='Orchard'
const points=[[-3,-1],[3,-1],[3,0],[0,0],[0,2],[-3,2]]
const key=(x,y,z)=>x+3+7*(z+1+4*(y+1))
const headers={Origin:origin}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    save(folder,{min,max,name,block:(x,y,z)=>{
        if(x< -3||x>3||z< -1||z>2)return
        if(y===0)return 'oak_planks'
        if(x===3&&z===2&&y===1)return 'gold_block'
    },entities:[-1,1].map(x=>({id:'minecraft:item_frame',Pos:[x+.5,1.5,2.03125],Facing:byte(3),Item:{id:'minecraft:diamond',count:1}}))})
    let saved,final
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:820,height:610})
        await button(page,'Open a world').click()
        await ready(page)
        const polygon=button(page,'Polygon')
        await polygon.click()
        for(let i=0;i<10;i++)await button(page,'Zoom in').click()
        await ready(page)
        const b=await page.locator('canvas').boundingBox()
        const point=([x,z])=>page.mouse.click(b.x+b.width/2+x*48,b.y+b.height/2+z*48)
        const next=button(page,'Continue')
        const clear=button(page,'Clear footprint')
        await shot(page,'polygon-start')
        const invalid=[[-3,-1],[3,2],[3,-1],[-3,2]]
        for(const p of invalid)await point(p)
        await page.getByText('The outline crosses itself.',{exact:false}).waitFor()
        assert.ok(await next.isDisabled())
        await shot(page,'polygon-crossing')
        await button(page,'Undo point').click()
        await page.locator('.crop-tools button[type=submit]:enabled').waitFor({timeout:3000})
        assert.ok(await next.isEnabled())
        assert.equal(await page.getByLabel('Bottom',{exact:true}).inputValue(),'0')
        assert.equal(await page.getByLabel('Top',{exact:true}).inputValue(),'1')
        await clear.click()
        for(const [i,p] of points.entries()){
            await point(p)
            if(i<2)assert.ok(await next.isDisabled())
            if(i===1)await shot(page,'polygon-drawing')
        }
        await page.getByLabel('Bottom',{exact:true}).fill('-1')
        await page.getByLabel('Top',{exact:true}).fill('1')
        assert.equal(await page.locator('.crop-summary').innerText(),'6 corners X -3 to 3 Z -1 to 2 7 × 4 × 3')
        const path=page.locator('.polygon .edge')
        const edge=await path.getAttribute('d')
        assert.equal((edge.match(/L/g)||[]).length,5)
        await polygon.click()
        assert.ok(!await next.isVisible())
        assert.ok(await path.isHidden())
        await polygon.click()
        await frames(page)
        assert.ok(await path.isVisible())
        await shot(page,'polygon-small')
        await page.mouse.move(568,410)
        await page.mouse.down({button:'right'})
        await page.mouse.move(599,392,{steps:4})
        await page.mouse.up({button:'right'})
        assert.notEqual(await path.getAttribute('d'),edge)
        await page.setViewportSize({width:1440,height:900})
        await frames(page)
        await shot(page,'polygon-wide')
        const pan=await path.getAttribute('d')
        async function open(){
            const [req]=await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/data')),
                next.click().then(()=>game(page)),
            ])
            await ready3d(page)
            return req.url().replace(/\/data$/,'')
        }
        const first=await open()
        const raw=await decisions(page,first)
        assert.equal(raw.length,86)
        for(let x=-3;x<=3;x++)for(let y=-1;y<=1;y++)for(let z=-1;z<=2;z++){
            assert.equal(raw[key(x,y,z)],x>0&&z>0?4:0)
        }
        assert.deepEqual([...raw.subarray(84)].sort(),[0,4])
        const detected=await preview(page,first)
        assert.deepEqual(detected.totals,{oak_planks:22,item_frame:1,diamond:1})
        assert.equal(detected.bytes[key(3,1,2)],4)
        await button(page,'← Back').click()
        await ready(page)
        await frames(page)
        assert.equal(await polygon.getAttribute('aria-pressed'),'true')
        assert.equal(await path.getAttribute('d'),pan)
        await page.getByLabel('Detect terrain').uncheck()
        const crop=await open()
        const initial=await preview(page,crop)
        assert.deepEqual(initial.bytes,raw)
        assert.deepEqual(initial.totals,detected.totals)
        const click=await front(page)
        await button(page,'Add').click()
        await shot(page,'polygon-reveal')
        await click(3,1)
        await page.locator('button:not(:disabled)').filter({hasText:'Undo'}).waitFor()
        await rerun(page)
        final=await preview(page,crop)
        assert.equal(final.bytes[key(3,1,2)],20)
        assert.deepEqual(final.totals,{...detected.totals,gold_block:1})
        const tampered=Buffer.from(final.bytes)
        tampered[key(3,1,2)]^=4
        const update=await page.request.post(crop+'/selection/100',{headers,data:tampered})
        assert.equal(update.status(),422)
        assert.match(await update.text(),/footprint/)
        const bad=await page.request.post(crop.replace(/\/\d+$/,'/200'),{headers,data:[0,{min,max},invalid]})
        assert.equal(bad.status(),422)
        assert.match(await bad.text(),/crosses/)
        saved=await store(page)
        await page.close()
    })
    await serve({BLUECRAFTING_WORLD:join(dir,'gone'),BLUECRAFTING_JAR:join(dir,'none'),BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        const [opening]=await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/'+saved.id+'/open')),
            menu(page,name,'Edit'),
        ])
        await ready3d(page)
        const path=origin+'/api/worlds/'+(await opening.json()).job+'/crops/1'
        assert.deepEqual(await preview(page,path),final)
        await page.close()
        console.log('Polygon preserved all 84 crop positions, 22 included planks, both frames, an explicit outside addition and the original mask offline')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
