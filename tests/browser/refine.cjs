const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {shot,frames,front}=require('./saves.cjs')
const {enter,preview,decisions,ready3d}=require('./terrain.cjs')
const {min,max,apply,cancel,check}=require('./wand.cjs')

function gateway(folder){
    save(folder,{min,max,name:'Garden gate',block:(x,y,z)=>{
        if(z!==2||Math.abs(y)>1)return
        if(x===2)return 'iron_block'
        if(x>=-3&&x<=0)return x===-1?'oak_planks':'stone_bricks'
    }})
}

async function clearControls(page){
    const hidden=await page.locator('.refining:visible button, .tool-choices .settings, .tool-error:visible button').evaluateAll(nodes=>nodes.filter(el=>{
        const {left,top,right,bottom}=el.getBoundingClientRect()
        return left<0||top<0||right>innerWidth||bottom>innerHeight||
            !el.contains(document.elementFromPoint((left+right)/2,(top+bottom)/2))
    }).map(el=>el.textContent))
    assert.deepEqual(hidden,[])
}

async function roof(dir,pageFor){
    const folder=join(dir,'roof')
    const min=[-7,-3,-7],max=[7,8,7]
    const course=z=>8-Math.ceil(Math.abs(z)/2)
    save(folder,{min,max,name:'Market hall',block:(x,y,z)=>{
        if(Math.abs(x)>6||Math.abs(z)>6)return
        if(y===course(z)){
            if(Math.abs(x)===6&&z%2){
                return 'spruce_stairs[facing='+(z>0?'north':'south')+',half=bottom,shape=straight,waterlogged=false]'
            }
            return 'spruce_slab[type='+(z%2?'top':'bottom')+',waterlogged=false]'
        }
        if(y===3&&z===5&&Math.abs(x)===4)return 'lantern[hanging=false,waterlogged=false]'
        if(Math.abs(x)>5||Math.abs(z)>4||y>=course(z))return
        if(y===-2)return 'stone_bricks'
        if(y< -1)return
        if(Math.abs(x)===5&&Math.abs(z)===4)return 'stripped_oak_log[axis=y]'
        if(Math.abs(x)===5){
            if(Math.abs(z)===2&&y>=1&&y<=2)return 'glass'
            return y===4?'oak_planks':'sandstone'
        }
        if(Math.abs(z)===4){
            if(Math.abs(x)<=1&&y<3)return
            if(Math.abs(x)===3&&y>=0&&y<3)return 'glass'
            return y===4?'oak_planks':'sandstone'
        }
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'hall')},async()=>{
        const page=await pageFor()
        const crop=await enter(page,min,max,false)
        const initial=await preview(page,crop)
        const expected=Buffer.from(initial.bytes)
        for(let z=0;z<=6;z++)for(let x=-6;x<=6;x++){
            expected[x+7+15*(z+7+15*(course(z)+3))]|=8
        }
        await button(page,'Wand').click()
        await frames(page)
        const b=await page.locator('canvas').boundingBox()
        const scale=(b.height-164)/(12*Math.cos(.54)+30*Math.SQRT1_2*Math.sin(.54))
        // center of the upper face at (0, 6, 3) in the initial camera
        await page.mouse.click(b.x+b.width/2-3*Math.SQRT1_2*scale,
            b.y+b.height/2+(3*Math.SQRT1_2*Math.sin(.54)-4*Math.cos(.54))*scale)
        await check(page,91)
        await page.mouse.move(0,0)
        await frames(page)
        await shot(page,'parts-roof')
        await apply(page)
        assert.ok((await preview(page,crop)).bytes.equals(expected))
        await frames(page)
        await shot(page,'parts-roof-removed')
        await button(page,'Undo').click()
        assert.deepEqual(await preview(page,crop),initial)
        await page.close()
        console.log('Mixed slab and stair roof selected 91 tiles from the eaves to the ridge')
    })
}

test(async({dir,pageFor})=>{
    await roof(dir,pageFor)
    const folder=join(dir,'gate')
    gateway(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor(null,1,{width:1280,height:840})
        const path=await enter(page,min,max,false)
        await ready3d(page)
        const original=await decisions(page,path)
        const pick=await front(page)
        const action=label=>button(page,label).click()
        const options=()=>action('Wand options')
        const match=mode=>page.getByLabel('Match',{exact:true}).selectOption(mode)
        const limit=n=>page.getByLabel('Block limit').fill(String(n))
        await action('Wand')
        await pick(-1)
        await check(page,12)
        await shot(page,'parts-mixed')
        await action('Shrink')
        await check(page,2)
        await button(page,'Grow').press('Enter')
        await check(page,8)
        await shot(page,'parts-grow')
        await button(page,'Add pick').press('Space')
        await pick(1)
        await page.getByText('Pick a visible block to adjust the preview.').waitFor()
        await check(page,8)
        await action('Dismiss')
        const b=await page.locator('canvas').boundingBox()
        await page.mouse.move(b.x+b.width/2+130,b.y+b.height/2)
        await page.mouse.down()
        await page.mouse.move(b.x+b.width/2+180,b.y+b.height/2,{steps:5})
        await page.mouse.up()
        await page.locator('canvas[data-working=false]').waitFor()
        await check(page,11)
        await action('Subtract pick')
        await options()
        await match('block')
        await pick(-1)
        await check(page,10)
        await shot(page,'parts-subtract')
        await clearControls(page)
        await pick(-1)
        await page.getByText('That pick misses the selection.').waitFor()
        await check(page,10)
        await clearControls(page)
        await action('Dismiss')
        assert.deepEqual(await decisions(page,path),original)
        await action('Subtract pick')
        assert.equal(await button(page,'Subtract pick').getAttribute('aria-pressed'),'false')
        await apply(page)
        const result=await preview(page,path)
        assert.deepEqual(result.totals,{stone_bricks:4,oak_planks:1})
        assert.equal(result.bytes.filter(n=>n&8).length,10)
        await action('Undo')
        assert.deepEqual((await preview(page,path)).bytes,original)
        await action('Redo')
        assert.deepEqual(await preview(page,path),result)
        await action('Undo')
        assert.equal(await button(page,'Wand').getAttribute('aria-pressed'),'true')
        await options()
        await match('part')
        await limit(12)
        await pick(-1)
        await check(page,12)
        await action('Add pick')
        await pick(2)
        await page.getByText(/would exceed the block limit/).waitFor()
        await check(page,12)
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await clearControls(page)
        await shot(page,'parts-small-warning')
        await action('Dismiss')
        await options()
        await limit(15)
        await page.keyboard.press('Escape')
        await check(page,12)
        await clearControls(page)
        await shot(page,'parts-small')
        await cancel(page)
        assert.deepEqual((await preview(page,path)).bytes,original)
        await page.close()
        console.log('Mixed wall 12, shrink 2, grow 8, add column 11, subtract block 10. Atomic Apply, Undo, Redo, overflow and Cancel passed')
    })
})
