const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test, game, button, ready, serve}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')

const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
test(async ({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[-1,-1,-1],max=[16,16,16]
    const corners=['acacia_planks','bricks','copper_block','diamond_block','emerald_block','iron_block','oak_planks','quartz_block']
    const index=(x,y,z)=>(x===16?4:0)+(y===16?2:0)+(z===16?1:0)
    save(folder,{min,max,block:(x,y,z)=>{
        if([x,y,z].every(v=>v===-1||v===16))return corners[index(x,y,z)]
        return x||y||z?'stone':'gold_block'
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const mouse=page.mouse
        const enter=async()=>{
            await button(page,'Continue').click()
            await game(page)
            await page.locator('canvas[aria-label="3D preview"][data-ready=true]').waitFor()
            assert.equal(await page.locator('canvas').count(),1)
            await frames(page)
        }
        const back=async()=>{
            await button(page,'← Back').click()
            await ready(page)
        }
        const label=page.locator('.pick-label')
        const drag=async(dx,dy,button='left')=>{
            await mouse.move(530,375)
            await mouse.down({button})
            await mouse.move(530+dx,375+dy,{steps:5})
            await mouse.up({button})
            await frames(page)
        }
        await button(page,'Open a world').click()
        await ready(page)
        const id=await page.locator('main').getAttribute('data-world')
        await outline(page,min,max)
        await enter()
        assert.equal(await page.locator('.crop-size').innerText(),'18 × 18 × 18')
        const canvas=await page.locator('canvas').boundingBox()
        const cx=canvas.x+canvas.width/2,cy=canvas.y+canvas.height/2
        const scale=(canvas.height-164)/(18*(Math.cos(.54)+Math.SQRT2*Math.sin(.54)))
        let orbit=0,tilt=0
        for(const y of [16,-1]){
            for(const [x,z,dx] of [[16,16,0],[-1,16,175],[-1,-1,349],[16,-1,-175]]){
                const dy=y===16?0:-120
                await drag(dx-orbit,dy-tilt)
                orbit=dx
                tilt=dy
                const a=Math.PI/4-orbit*.009, p=.54+tilt*.009
                const u=(x-7.5)*Math.cos(a)-(z-7.5)*Math.sin(a)
                const v=(y-7.5)*Math.cos(p)-Math.sin(p)*((x-7.5)*Math.sin(a)+(z-7.5)*Math.cos(a))
                await mouse.click(Math.round(cx+scale*u),Math.round(cy-scale*v))
                await page.waitForFunction(([x,y,z])=>document.querySelector('.pick-label')?.innerText.includes('X '+x+' · Y '+y+' · Z '+z),[x,y,z],{timeout:2500})
                const actual=(await label.innerText()).split(' · ')[0].toLowerCase()
                assert.equal(actual,corners[index(x,y,z)].replaceAll('_',' '))
            }
        }
        console.log('Picked all eight signed corners after orbit')
        await button(page,'Fit').click()
        await mouse.click(45,180)
        await label.waitFor({state:'hidden'})
        await back()
        assert.equal(await page.locator('.crop-summary').innerText(),'X -1 to 16 · Z -1 to 16 · 18 × 18 × 18')
        assert.equal(await page.getByLabel('X, Z').inputValue(),'7, 7')
        await outline(page,[0,0,0],[0,0,0])
        await enter()
        assert.equal(await page.locator('.crop-size').innerText(),'1 × 1 × 1')
        assert.equal(await page.locator('canvas').getAttribute('data-faces'),'6')
        await drag(275,-122,'right')
        await mouse.click(cx,cy)
        await frames(page)
        assert.equal(await label.isVisible(),false)
        await mouse.move(cx+275,cy-122)
        await mouse.wheel(0,-300)
        await page.waitForTimeout(100)
        await mouse.click(cx+275,cy-122)
        await label.waitFor()
        assert.match(await label.innerText(),/gold block · X 0 · Y 0 · Z 0/i)
        await page.setViewportSize({width:980,height:700})
        await button(page,'Fit').click()
        await frames(page)
        await mouse.click(490,373)
        await label.waitFor()
        assert.match(await label.innerText(),/gold block/i)
        await back()
        assert.equal(await page.locator('main').getAttribute('data-world'),id)
        await page.close()
        console.log('Back kept bounds and world. Recrop revealed the enclosed gold block. Pan, zoom, fit and resize passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
