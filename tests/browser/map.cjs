const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test, button, ready, serve}=require('./runtime.cjs')

test(async ({dir,pageFor})=>{
    if(!process.env.BLUEPRINTS_WORLD)throw new Error('Set BLUEPRINTS_WORLD to the local Java 1.21 test world')
    await serve({BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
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
        const before=await position.innerText()
        const input=page.getByLabel('X, Z')
        await input.fill('7z')
        await input.press('Enter')
        await page.getByRole('alert').waitFor()
        await input.fill('-17, -65')
        await input.press('Enter')
        await page.getByText(/X -17 · Z -65/).waitFor()
        await ready(page)
        await page.mouse.move(640,446)
        await page.mouse.wheel(0,-150)
        await page.waitForTimeout(100)
        assert.match(await position.innerText(),/X -17 · Z -65/)
        await page.mouse.down({button:'right'})
        await page.mouse.move(832,520,{steps:10})
        await page.mouse.up({button:'right'})
        await page.mouse.move(640,446)
        assert.doesNotMatch(await position.innerText(),/X -17 · Z -65/)
        await button(page,'Spawn').click()
        await ready(page)
        assert.equal(await position.innerText(),before)
        await page.setViewportSize({width:980,height:700})
        await page.waitForTimeout(100)
        await ready(page)
        await button(page,'← Library').click()
        await open.waitFor()
        await page.close()
        console.log('Signed coordinates, zoom, drag, spawn, resize, library passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
