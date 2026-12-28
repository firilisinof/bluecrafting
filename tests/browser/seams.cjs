const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[14,8,10]
    save(folder,{min,max,block:()=> 'stone_bricks'})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        await game(page)
        await page.locator('canvas[data-ready=true]').waitFor()
        await button(page,'Preview').click()
        for(const view of ['Complete model','Layers']){
            if(view==='Layers'){
                await button(page,'Layers').click()
                await page.getByRole('slider').press('End')
                await page.locator('canvas[data-layer="9"]').waitFor()
                await button(page,'View options').click()
                await page.getByLabel('Lower layers',{exact:true}).selectOption('visible')
                await button(page,'View options').click()
            }
            await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
            const rect={x:560,y:560,width:320,height:96}
            const image=await page.screenshot({clip:rect})
            const holes=await page.evaluate(async data=>{
                const bitmap=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
                const {width,height}=bitmap
                const c=new OffscreenCanvas(width,height).getContext('2d')
                c.drawImage(bitmap,0,0)
                const pixels=c.getImageData(0,0,width,height).data
                let holes=0
                for(let i=0;i<pixels.length;i+=4)if(pixels[i+2]>pixels[i]+24)holes++
                return holes
            },Array.from(image))
            console.log(view,holes,'blue paper pixels in the projected walls')
            for(const x of [635,804]){
                await page.mouse.click(x,620)
                await page.locator('.pick-label').waitFor({timeout:1500})
                assert.equal(await page.locator('.pick-label').innerText(),'Stone Bricks')
                await page.mouse.click(100,300)
                await page.locator('.pick-label').waitFor({state:'hidden',timeout:1500})
            }
            assert.equal(holes,0)
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
