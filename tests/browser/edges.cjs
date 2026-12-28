const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test, game, button, ready, serve}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')
test(async ({dir,pageFor})=>{
    const folder=join(dir,'input')
    save(folder,{min:[-1,-64,-1],max:[1,319,1],block:(x,y,z)=>y===-64?'bedrock':y===319?'oak_planks':'air'})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor(p=>p.addInitScript(()=>{
            const request=GPUAdapter.prototype.requestDevice
            let count=0
            GPUAdapter.prototype.requestDevice=async function(...args){
                count++
                if(count===2)throw Error('preview unavailable')
                const dev=await request.apply(this,args)
                if(count===4)setTimeout(()=>dev.destroy(),250)
                return dev
            }
        }))
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,[0,0,0],[0,0,0])
        for(let i=0;i<2;i++){
            await button(page,'Continue').click()
            await game(page)
            await button(page,'Adjust selection').waitFor()
            if(process.env.QA)await page.screenshot({path:join(process.env.QA,i?'cannot-draw.png':'cannot-start.png')})
            const reason=await page.locator('.building[role=alert] p:visible').innerText()
            assert.match(reason,i?/device was lost/:/device unavailable/)
            console.log('recovered',reason)
            await button(page,'Adjust selection').click()
            await ready(page)
        }
        for(const y of [0,-64,319]){
            await outline(page,[0,y,0],[0,y,0])
            await button(page,'Continue').click()
            await game(page)
            await page.locator('canvas[data-ready=true]').waitFor()
            if(!y)await page.locator('.empty-scene').waitFor()
            else{
                await page.mouse.click(640,444)
                await page.locator('.pick-label').waitFor()
                const label=await page.locator('.pick-label').innerText()
                assert.ok(label.includes('Y '+y))
                console.log(label)
            }
            await button(page,'← Back').click()
            await ready(page)
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
