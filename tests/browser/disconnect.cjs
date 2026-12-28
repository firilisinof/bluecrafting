const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {sampleBuild,enterBuild,store,front,shot,frames}=require('./saves.cjs')
const {menu,view}=require('./manage.cjs')
const {card}=require('./library.cjs')

async function fitWarning(page,name){
    for(const width of [761,849,820]){
        await page.setViewportSize({width,height:610})
        await frames(page)
        const panel=await page.locator('.edit-error').boundingBox()
        const tools=await button(page,'Brush options').boundingBox()
        const dismiss=button(page,'Dismiss')
        assert.ok(panel.x+panel.width+6<=tools.x || panel.y>=tools.y+tools.height+6,
            'Warning overlaps the tool options at '+width)
        assert.ok(await dismiss.evaluate(el=>{
            const r=el.getBoundingClientRect()
            return document.elementFromPoint(r.right-2,r.top+2)===el
        }))
        if(width!==849)await shot(page,name+(width===820?'':'-compact'))
    }
}
test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    sampleBuild(folder)
    const env={BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')}
    let page,saved
    await serve(env,async()=>{
        page=await pageFor()
        await enterBuild(page)
        saved=await store(page)
        await button(page,'Library').click()
        await menu(page,saved.name,'Edit')
        await page.setViewportSize({width:820,height:610})
        await view(page)
        const click=await front(page)
        await button(page,'Remove').click()
        await click(3)
        assert.ok(await button(page,'Undo').isEnabled())
    })
    await button(page,'Save').click()
    const warning=page.locator('.edit-error')
    await warning.waitFor()
    assert.match(await warning.innerText(),/Cannot reach the local server. Keep this page open and retry/)
    assert.ok(await button(page,'Undo').isEnabled())
    await fitWarning(page,'lost-server')
    await serve(env,async()=>{
        await Promise.all([
            page.waitForResponse(r=>r.url().includes('/selection/')&&r.status()===409),
            button(page,'Save').click(),
        ])
        await page.getByText(/This crop has closed/).filter({visible:true}).waitFor()
        await fitWarning(page,'closed-server')
        await button(page,'← Back').click()
        await button(page,'Discard').click()
        assert.equal(await card(page,saved.name).locator('small').innerText(),'7 × 3 × 3')
        await button(page,saved.name).click()
        await view(page)
        await button(page,'Materials').click()
        await page.locator('.item-rows li').first().waitFor()
        assert.equal(await page.locator('.item-rows li').count(),6)
        await page.close()
        console.log('Unreachable server kept the draft on screen. After restart the job expired, and the previous save and totals reopened.')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
