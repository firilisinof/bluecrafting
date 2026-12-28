const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {shot,frames,front}=require('./saves.cjs')
const {enter,preview,ready3d}=require('./terrain.cjs')
const {section}=require('./sections.cjs')

const min=[-3,-1,-1],max=[3,1,2]
const stairs=facing=>'stone_brick_stairs[half=bottom,facing='+facing+',shape=straight,waterlogged=false]'
function promenade(folder){
    const row=[stairs('east'),stairs('east'),stairs('west'),'stone_bricks',
        'stone_brick_slab[type=bottom,waterlogged=false]','stone_brick_wall[up=true,north=none,east=low,south=none,west=low,waterlogged=false]','glass']
    save(folder,{min,max,name:'Promenade',block:(x,y,z)=>{
        if(x< -3 || x>3)return
        if(y===0&&z===2)return row[x+3]
        if(x===-1&&y===0&&z===1)return stairs('west')
        if(x===3&&z===1&&y===0)return 'water[level=0]'
        if(x===3&&z===0&&y===0)return 'glass'
        if(x===0&&y===-1&&z===2)return 'short_grass'
    }})
}

const apply=page=>button(page,'Apply').click()
const cancel=page=>button(page,'Cancel').click()
const wand=page=>button(page,'Wand options').click()
const filter=(page,id)=>page.getByLabel('Material filter').selectOption(id?'minecraft:'+id:'')
async function check(page,n,truncated=false){
    await button(page,'Apply').waitFor({timeout:4000})
    const bar=page.locator('.target-panel:visible')
    assert.match(await bar.locator('span').innerText(),new RegExp(' '+n.toLocaleString('en-US')+' blocks?$'))
    assert.equal(await bar.locator('.limit').isVisible(),truncated)
    assert.ok(await button(page,'Preview').isDisabled())
    assert.ok(await button(page,'Save').isDisabled())
    await frames(page)
}
module.exports={min,max,apply,cancel,check,filter,promenade}

async function topPanel(page,[w,h,d],picks,includes){
    const crop=await enter(page,[0,0,0],[w-1,h-1,d-1],false)
    await ready3d(page)
    const original=await preview(page,crop)
    const expected=Buffer.from(original.bytes)
    let size=0
    for(let z=0;z<d;z++)for(let x=0;x<w;x++)if(includes(x,z)){
        expected[x+w*(z+d*(h-1))]|=8
        size++
    }

    // aim at the center of each top face in the fitted view
    const box=await page.locator('canvas').boundingBox()
    const a=Math.SQRT1_2,width=(w+d)*a
    const scale=Math.min(112,(box.width-100)/width,(box.height-164)/(h*Math.cos(.54)+width*Math.sin(.54)))
    for(const [x,z] of picks){
        const u=x+.5-w/2,v=z+.5-d/2
        await button(page,'Wand').click()
        await frames(page)
        await page.mouse.click(box.x+box.width/2+(u-v)*a*scale,
            box.y+box.height/2+((u+v)*a*Math.sin(.54)-h*.5*Math.cos(.54))*scale)
        await check(page,size)
        await apply(page)
        assert.deepEqual((await preview(page,crop)).bytes,expected)
        await button(page,'Undo').click()
        await page.keyboard.press('Escape')
        assert.deepEqual(await preview(page,crop),original)
    }
    console.log(picks.length,picks.length===1?'pick':'picks','selected exactly the',size,'top blocks. Undo restored the crop and materials')
    await page.close()
}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    promenade(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        const crop=await enter(page,min,max,false)
        await ready3d(page)
        const original=await preview(page,crop)
        const click=await front(page)
        const seed=()=>click(-3,-.25)
        const limit=n=>page.getByLabel('Block limit').fill(String(n))
        const mode=name=>page.getByLabel('Match',{exact:true}).selectOption(name)
        await button(page,'Wand').click()
        await frames(page)
        await shot(page,'wand')
        await wand(page)
        assert.equal(await page.getByLabel('Match',{exact:true}).inputValue(),'part')
        await mode('material')
        await seed()
        await check(page,4)
        await shot(page,'wand-material')
        await cancel(page)
        assert.deepEqual(await preview(page,crop),original)
        await wand(page)
        await mode('state')
        await shot(page,'wand-options')
        await seed()
        await check(page,2)
        await shot(page,'wand-state')
        await apply(page)
        const removed=await preview(page,crop)
        assert.equal(removed.totals.stone_brick_stairs,2)
        assert.equal(removed.bytes.filter(v=>(v&8)!==0).length,2)
        await page.keyboard.press('Control+z')
        assert.deepEqual(await preview(page,crop),original)
        await page.keyboard.press('Meta+Shift+z')
        assert.deepEqual(await preview(page,crop),removed)
        await button(page,'Undo').click()
        await wand(page)
        await mode('family')
        await seed()
        await check(page,7)
        await shot(page,'wand-family')
        await wand(page)
        await mode('solid')
        await limit(8)
        await seed()
        await check(page,8)
        await shot(page,'wand-solid')
        await wand(page)
        await limit(7)
        await seed()
        await check(page,7,true)
        await shot(page,'wand-truncated')
        await page.keyboard.press('Escape')
        assert.deepEqual(await preview(page,crop),original)
        await wand(page)
        await limit(0)
        await page.getByText('Use a block limit from 1 to 1,000,000.').first().waitFor()
        await shot(page,'wand-limit-invalid')
        await limit(1000001)
        await seed()
        await page.getByRole('alert').getByText(/Use a block limit/).waitFor()
        await button(page,'Dismiss').click()
        await wand(page)
        await limit(4096)
        await button(page,'+X').click()
        await seed()
        await check(page,1)
        await cancel(page)
        await wand(page)
        await button(page,'+X').click()
        await button(page,'−Z').click()
        await shot(page,'wand-direction')
        await seed()
        await check(page,7)
        await cancel(page)
        await wand(page)
        await button(page,'−Z').click()
        await filter(page,'stone_brick_stairs')
        await seed()
        await check(page,4)
        await shot(page,'wand-filter')
        await cancel(page)
        await click(0)
        await page.getByText('This block does not match the material filter.').waitFor()
        await shot(page,'wand-filter-mismatch')
        await button(page,'Dismiss').click()
        await wand(page)
        await filter(page,'')
        await page.keyboard.press('Escape')
        await section(page,'Z',2)
        await seed()
        await check(page,7)
        await section(page,'Z',1)
        assert.ok(!await button(page,'Apply').isVisible())
        await click(-1,-.25)
        await check(page,1)
        await cancel(page)
        await section(page,'')
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await wand(page)
        await shot(page,'wand-small')
        await limit(0)
        // the smallest desktop at 125% zoom must still fit a warning and all options
        await page.setViewportSize({width:656,height:488})
        await frames(page)
        const options=page.locator('#tool-options')
        await options.getByRole('alert').waitFor()
        assert.ok(await options.evaluate(n=>n.scrollHeight<=n.clientHeight))
        const toolbar=page.getByRole('toolbar',{name:'Edit selection'})
        const row=await toolbar.boundingBox()
        assert.ok(row.y+row.height<=(await options.boundingBox()).y)
        await button(page,'Clear override').click({trial:true})
        await limit(4096)
        await page.keyboard.press('Escape')
        // give the toolbar room for wider translated labels
        await page.setViewportSize({width:820,height:610})
        assert.ok(await toolbar.evaluate(n=>{
            const names=['Zauberstab','Pinsel','Quader','Hinzufügen','Entfernen','Rückgängig','Wiederholen']
            const buttons=[...n.querySelectorAll('button')]
            const labels=buttons.map(b=>[...b.childNodes].find(c=>c.nodeType===Node.TEXT_NODE&&c.data.trim()))
            const original=labels.map(t=>t.data)
            labels.forEach((t,i)=>t.data=names[i])
            const fits=buttons.every(b=>{
                const r=b.getBoundingClientRect()
                return r.left>=0&&r.right<=innerWidth&&b.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))
            })
            labels.forEach((t,i)=>t.data=original[i])
            return fits
        }))
        await button(page,'Wand').click()
        assert.deepEqual(await preview(page,crop),original)
        console.log('Same state 2, same material 4, family 7, solid 8. Exact and truncated limits, direction, filter, cuts, cancel, grouped history, zoom and wide labels passed')
        await page.close()
    })
    const terrace=join(dir,'terrace')
    save(terrace,{min:[0,0,0],max:[7,2,9],name:'Terrace',block:(x,y,z)=>{
        const drop=Math.max(0,2-x,x-5,2-z,z-7)
        if(y>=0&&y<=2&&(drop===0||y===2-drop))return 'oak_planks'
    }})
    await serve({BLUECRAFTING_WORLD:terrace,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        // the nearer slope and the top can both give a preview of 24 blocks
        await topPanel(await pageFor(),[8,3,10],[[5,7]],(x,z)=>x>=2&&x<=5&&z>=2&&z<=7)
    })
    const deck=join(dir,'deck')
    save(deck,{min:[0,0,0],max:[8,1,8],name:'Deck',block:(x,y,z)=>{
        if(y===0)return 'stone_bricks'
        if(y!==1)return
        if(x===0||x===4||x===8)return 'oak_log[axis=z]'
        if(z===0||z===8)return 'oak_log[axis=x]'
        return 'oak_planks'
    }})
    await serve({BLUECRAFTING_WORLD:deck,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        await topPanel(await pageFor(),[9,2,9],[[2,2],[4,4],[8,8]],()=>true)
    })
})
