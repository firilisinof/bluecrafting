const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test, button, ready, serve, sample}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {frames,shot}=require('./saves.cjs')

// level paving and grass have the same relief shading, so only the palette reveals the ruins
async function garden(dir,pageFor){
    const folder=join(dir,'garden')
    save(folder,{min:[-48,74,-32],max:[47,74,31],name:'Sunken garden',spawn:[0,75,0],block:(x,y,z)=>{
        if(y!==74)return
        const a=Math.abs(x),b=Math.abs(z)
        if(a===2&&b===2){
            if(x<0)return z<0?'gold_block':'gold_ore'
            return z<0?'lapis_block':'lapis_ore'
        }
        if(a<=2&&b<=2)return a===2||b===2?'stone_bricks':'water[level=0]'
        if(a<=14&&b<=9){
            if(a===14||b===9)return 'mossy_cobblestone'
            if(a<=1||b<=1)return 'mossy_stone_bricks'
            if((a===11&&b===5)||(a===6&&b===6))return 'moss_block'
        }
        return 'grass_block[snowy=false]'
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'garden-db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        for(let i=0;i<6;i++)await button(page,'Zoom in').click()
        await ready(page)
        await frames(page)
        const box=await page.locator('canvas[aria-label="World map"]').boundingBox()
        const scale=3*(4/3)**6
        const at=(x,z)=>sample(page,Math.round(box.x+box.width/2+x*scale),Math.round(box.y+box.height/2+z*scale))
        const grass=await at(7,4),path=await at(7,0),edge=await at(7,9)
        console.log('Garden grass, mossy stone bricks and mossy cobblestone',grass,path,edge)
        const gold=await at(-2,-2),goldOre=await at(-2,2),lapis=await at(2,-2),lapisOre=await at(2,2)
        console.log('Gold and lapis blocks above their ores',gold,lapis,goldOre,lapisOre)
        await shot(page,'garden-map')
        for(const stone of [path,edge])assert.ok(grass[1]-stone[1]>30)
        assert.ok(gold[0]-goldOre[0]>45&&goldOre[2]>gold[2])
        assert.ok(lapisOre[0]-lapis[0]>30&&lapis[2]-lapis[0]>lapisOre[2]-lapisOre[0]+40)
        await page.close()
    })
}

test(async ({dir,pageFor})=>{
    if(!process.env.BLUECRAFTING_WORLD)throw new Error('Set BLUECRAFTING_WORLD to the local Java 1.21 test world')
    await garden(dir,pageFor)
    await serve({BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        for(const issue of ['gpu','adapter','device','loss']){
            const page=await pageFor(p=>p.addInitScript(type=>{
                if(type==='gpu')Object.defineProperty(navigator,'gpu',{value:undefined})
                if(type==='adapter')Object.defineProperty(navigator.gpu,'requestAdapter',{value:async()=>null})
                if(type==='device')GPUAdapter.prototype.requestDevice=()=>Promise.reject(new Error('simulated unavailable GPU'))
                if(type==='loss'){
                    const request=GPUAdapter.prototype.requestDevice
                    GPUAdapter.prototype.requestDevice=async function(...args){
                        const device=await request.apply(this,args)
                        setTimeout(()=>device.destroy(),250)
                        return device
                    }
                }
            },issue))
            await button(page,'Open a world').click()
            await page.getByText('This browser cannot show 3D').waitFor()
            assert.doesNotMatch(await page.locator('body').innerText(),/wasm-function|__wbg_|<anonymous>|JsValue/)
            if(process.env.QA)await page.screenshot({path:join(process.env.QA,'map-'+issue+'.png')})
            await button(page,'Back to library').click()
            await button(page,'Open a world').waitFor()
            await page.close()
            console.log('Recovered from',issue)
        }
        const page=await pageFor()
        const open=button(page,'Open a world')
        await open.click()
        await ready(page)
        const position=page.locator('.map-status output')
        assert.deepEqual(await page.locator('.map-hint span').allInnerTexts(),
            ['Drag to select','Shift-drag to pan','Scroll to zoom'])
        const before=await position.innerText()
        const input=page.getByLabel('X, Z')
        await input.fill('7z')
        await input.press('Enter')
        await page.getByRole('alert').waitFor()
        await input.fill('-17, -65')
        await input.press('Enter')
        await page.getByText(/X -17 Z -65/).waitFor()
        await ready(page)
        assert.match(await position.innerText(),/^X -17 Z -65 (Y -?\d+|Ungenerated|Empty|Unreadable)$/)
        await page.mouse.move(640,446)
        await page.mouse.wheel(0,-150)
        await page.waitForTimeout(100)
        assert.match(await position.innerText(),/X -17 Z -65/)
        await page.mouse.down({button:'right'})
        await page.mouse.move(832,520,{steps:10})
        await page.mouse.up({button:'right'})
        await page.mouse.move(640,446)
        assert.doesNotMatch(await position.innerText(),/X -17 Z -65/)
        await button(page,'Spawn').click()
        await ready(page)
        assert.equal(await position.innerText(),before)
        await page.setViewportSize({width:980,height:700})
        await page.waitForTimeout(100)
        await ready(page)
        await button(page,'Library').click()
        await open.waitFor()
        await page.close()
        console.log('Signed coordinates, zoom, drag, spawn, resize, library passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
