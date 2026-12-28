const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test, game, button, ready, serve}=require('./runtime.cjs')
const {outline,save}=require('./fixture.cjs')

test(async ({dir,pageFor})=>{
    const folder=join(dir,'input')
    save(folder,{block:(x,y,z)=>x===1&&y===2&&z===1?'copper_block':'stone'})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const submit=button(page,'Continue')
        await button(page,'Open a world').click()
        await ready(page)
        const id=await page.locator('main').getAttribute('data-world')
        const top=page.getByLabel('Top',{exact:true})
        const bottom=page.getByLabel('Bottom',{exact:true})
        const held=[]
        for(const rev of [1,2]){
            let resume,arrived
            const pause=new Promise(r=>{resume=r})
            const response=new Promise(r=>{arrived=r})
            const url='**/crops/'+rev+'/data'
            await page.route(url,async route=>{
                const result=await route.fetch()
                arrived()
                await pause
                await route.fulfill({response:result})
            })
            held.push({resume,response})
        }
        await outline(page,[-2,-1,-2],[2,1,2])
        await submit.click()
        await held[0].response
        const [canceled]=await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/crops/1')&&r.request().method()==='DELETE'),
            (async()=>{
                for(const v of ['','-1','1','320','2','3','2'])await top.fill(v)
                await bottom.fill('2')
            })(),
        ])
        assert.equal(canceled.status(),204)
        assert.equal(await page.getByRole('progressbar').isVisible(),false)
        await submit.click()
        await held[1].response
        const [canceled2]=await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/crops/2')&&r.request().method()==='DELETE'),
            outline(page,[1,2,1],[1,2,1]),
        ])
        assert.equal(canceled2.status(),204)
        await submit.click()
        await game(page)
        await page.locator('canvas[data-ready=true]').waitFor()
        for(const i of [1,0]){
            await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/crops/'+(i+1)+'/data')),
                Promise.resolve().then(()=>held[i].resume()),
            ])
            await page.waitForTimeout(70)
            assert.equal(await page.locator('.crop-size').innerText(),'1 × 1 × 1')
        }
        await page.mouse.click(640,444)
        await page.locator('.pick-label').waitFor()
        assert.match(await page.locator('.pick-label').innerText(),/copper block · X 1 · Y 2 · Z 1/i)
        await button(page,'← Back').click()
        await ready(page)
        assert.equal(await page.locator('main').getAttribute('data-world'),id)
        assert.equal(await page.locator('.crop-summary').innerText(),'X 1 to 1 · Z 1 to 1 · 1 × 1 × 1')
        await page.close()
        console.log('Late responses arrived in reverse order. Only revision 3 rendered and picked')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
