const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')
const {shot,frames}=require('./saves.cjs')
const {tab}=require('./raw.cjs')
const {layer}=require('./harbor.cjs')

// inspection aid for local reviews only, sorted left to right by English display name
async function contactSheet(page,dir,name='catalogue') {
    await page.setViewportSize({width:1280,height:1280})
    const names=await page.locator('.item-rows img').evaluateAll(async pics=>{
        const sheet=document.createElement('div')
        sheet.id='catalogue'
        sheet.className='item-rows'
        sheet.style.cssText='position:fixed;inset:0 auto auto 0;background:var(--paper-deep);padding:10px;gap:10px;grid-template-columns:repeat(30,30px);z-index:10'
        const name=pic=>pic.parentElement.children[1].innerText
        pics.sort((a,b)=>name(a).localeCompare(name(b),'en'))
        for(const pic of pics)sheet.appendChild(pic.cloneNode())
        document.body.appendChild(sheet)
        await Promise.all([...sheet.children].map(pic=>pic.decode()))
        return pics.map(name)
    })
    await page.locator('#catalogue').screenshot({path:join(dir,name+'.png')})
    const index=names.map((n,i)=>[Math.floor(i/30)+1,1+i%30,n].join(' ')).join('\n')
    require('node:fs').writeFileSync(join(dir,name+'-index.txt'),index+'\n')
    await page.locator('#catalogue').evaluate(el=>el.remove())
    await page.setViewportSize({width:1280,height:840})
}

async function pictures(page){
    const metrics=await page.locator('.item-rows img').evaluateAll(pics=>{
        function measure(pic,size) {
            const g=new OffscreenCanvas(size,size).getContext('2d',{willReadFrequently:true})
            g.imageSmoothingEnabled=false
            g.drawImage(pic,0,0,size,size)
            const raw=new Uint32Array(g.getImageData(0,0,size,size).data.buffer)
            let pixels=0,x0=size,y0=size,x1=-1,y1=-1
            raw.forEach((v,i)=>{
                if(v>>>24<=28)return
                const x=i%size,y=Math.floor(i/size)
                pixels++
                x0=Math.min(x,x0)
                x1=Math.max(x,x1)
                y0=Math.min(y,y0)
                y1=Math.max(y,y1)
            })
            return {pixels,width:x1-x0+1,height:y1-y0+1}
        }
        return pics.map(pic=>({
            name:pic.parentElement.children[1].innerText,
            full:measure(pic,64).pixels,
            ...measure(pic,pic.clientWidth),
        }))
    })
    metrics.sort((a,b)=>a.pixels-b.pixels)
    console.log('Smallest 1.21 icons, 64 px source and 30 px display',metrics.slice(0,8))
    assert.deepEqual(metrics.filter(m=>m.full<150||m.pixels<24||Math.max(m.width,m.height)<12),[])
    return metrics
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const blocks=JSON.parse(execFileSync('python3',['-c',`import json,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
 prefix="assets/minecraft/blockstates/"
 print(json.dumps(sorted(n[len(prefix):-5] for n in archive.namelist() if n.startswith(prefix) and n.endswith(".json"))))`,process.env.BLUECRAFTING_JAR]))
    assert.equal(blocks.length,1062)
    const min=[0,0,0],max=[35,1,29]
    const connected='[east=true,west=true,north=false,south=false,waterlogged=false]'
    const thin=['glass_pane'+connected,'orange_stained_glass_pane'+connected,'iron_bars'+connected,
        'kelp[age=1]','seagrass','torch','soul_torch','lever[face=floor,facing=north,powered=false]',
        'spore_blossom','black_banner[rotation=0]','end_rod[facing=up]','blue_bed[facing=east,part=foot,occupied=false]','blue_bed[facing=east,part=head,occupied=false]']
    const high=35+thin.length
    save(folder,{min,max:[high,1,29],spawn:[16,1,16],block:(x,y,z)=>{
        if(y>1||x<0)return
        if(x<36)return blocks[z*36+x]
        if(!y&&!z)return thin[x-36]
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        await game(page)
        await page.locator('canvas[data-ready=true]').waitFor()
        await button(page,'Preview').click()
        await button(page,'Materials').click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===899&&images.every(img=>img.naturalWidth===64)
        })
        const metrics=await pictures(page)
        for(const name of ['Glass Pane','Orange Stained Glass Pane','Iron Bars']){
            const m=metrics.find(m=>m.name===name)
            console.log(name,m)
            assert.ok(m.pixels>=60&&m.width>=12&&m.height>=16)
        }
        for(const name of ['Kelp','Seagrass']){
            const m=metrics.find(m=>m.name===name)
            assert.ok(m.pixels>100&&m.pixels<metrics.find(m=>m.name==='Water source').pixels*.8)
        }
        console.log('All 899 carried item icons passed area and extent checks')
        if(process.env.QA)await contactSheet(page,process.env.QA)
        await tab(page).click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows[aria-label="Raw resources"] img'))
            return images.length>100&&images.every(img=>img.naturalWidth===64)
        })
        const resources=await pictures(page)
        console.log('Verified icons for',resources.length,'distinct raw or unresolved items')
        assert.ok(resources.some(m=>m.name==='Wheat'))
        assert.ok(!resources.some(m=>m.name==='Wheat Crops'))
        assert.deepEqual(await page.locator('.item-rows li').filter({hasText:'?'}).locator('span:first-of-type').allInnerTexts(),
            ['Chipped Anvil','Damaged Anvil'])
        assert.equal(await page.locator('.materials .placement-notes').count(),1)
        if(process.env.QA)await contactSheet(page,process.env.QA,'raw-icons')
        const panel=page.getByRole('tabpanel')
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        assert.ok(await panel.evaluate(el=>el.clientWidth===el.scrollWidth&&el.scrollHeight>el.clientHeight))
        await shot(page,'raw-long')
        await panel.focus()
        await panel.evaluate(el=>el.scrollTop=el.scrollHeight)
        await frames(page)
        await shot(page,'raw-end')
        const top=()=>panel.evaluate(el=>el.scrollTop)
        const update=async action=>{
            const [response]=await Promise.all([page.waitForResponse('**/materials'),action()])
            assert.ok(response.ok())
            await panel.locator('.item-rows li').first().waitFor()
            await page.locator('#material-items[aria-busy=false]').waitFor()
            await frames(page)
        }
        await button(page,'Layers').click()
        await layer(page,1)
        assert.ok(await top()>200)
        await update(()=>button(page,'This layer').click())
        assert.equal(await top(),0,'scroll to the start of the new layer scope')
        await panel.evaluate(el=>el.scrollTop=200)
        await update(()=>layer(page,2))
        assert.equal(await top(),200,'stay at the same position while stepping through layers')
        await update(()=>button(page,'Whole build').click())
        assert.equal(await top(),0,'scroll to the start of the new whole-build scope')
        await panel.evaluate(el=>el.scrollTop=200)
        await tab(page,'Blocks').click()
        assert.equal(await panel.evaluate(el=>el.scrollTop),0)
        await button(page,'← Back').click()
        await button(page,'← Back').click()
        await ready(page)
        await outline(page,[36,0,0],[high,0,0])
        await button(page,'Continue').click()
        await button(page,'Preview').click()
        await button(page,'Materials').click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===13&&images.every(img=>img.naturalWidth===64)
        })
        assert.ok(await page.locator('.item-rows li').filter({hasText:'Black Banner'}).locator('img.dark').isVisible())
        if(process.env.QA)await page.screenshot({path:join(process.env.QA,'thin-icons.png')})
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
