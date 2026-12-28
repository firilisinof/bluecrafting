const assert=require('node:assert/strict')
const {join}=require('node:path')
const {renameSync,truncateSync,readFileSync,writeFileSync}=require('node:fs')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')
const {store,shot,frames}=require('./saves.cjs')
const harbor=require('./harbor.cjs')

const samples=[
    ['Old Mill',[5,5,5],()=> 'bricks'],
    ['Stone Bridge',[16,7,4],(x,y,z)=>{
        if(y===7)return (z===0||z===4)&&x%2===0?'stone_bricks':undefined
        if(y===6)return z===0||z===4?'stone_bricks':'oak_planks'
        if(Math.min(x,16-x,Math.abs(8-x))<=[1,1,1,1,2,4][y])return y===5?'smooth_stone':'stone_bricks'
    }],
    ['Lighthouse',[8,15,8],(x,y,z)=>{
        const a=Math.abs(x-4),b=Math.abs(z-4),r=Math.max(a,b)
        if(y<2||y===10)return a+b<=6?'stone_bricks':undefined
        if(y===11&&r===4&&a+b<=6)return 'smooth_stone_slab[type=bottom,waterlogged=false]'
        if(y===15)return r<=1?'dark_oak_planks':undefined
        if(y===14)return r<=3&&a+b<=5?'dark_oak_planks':undefined
        if(y>10)return r===2?(a===b?'dark_oak_log[axis=y]':'glass'):r===0?'glowstone':undefined
        if(r<=3&&a+b<=4)return [4,5,8,9].includes(y)?'red_concrete':'quartz_block'
    }],
    ['Harbor Gate',harbor.max,harbor.block],
]
async function create(page,folder,[name,max,block]){
    const min=[0,0,0]
    save(folder,{min,max,name,block})
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,min,max)
    await button(page,'Continue').click()
    await game(page)
    await page.locator('canvas[data-ready=true]').waitFor()
    const saved=await store(page)
    assert.equal(saved.name,name)
    assert.deepEqual(saved.size,max.map(n=>n+1))
    await button(page,'Library').click()
    await button(page,name).waitFor()
    return saved
}

async function pictures(page,n){
    await page.waitForFunction(count=>{
        const imgs=[...document.querySelectorAll('.thumbnail img')]
        return imgs.length===count&&imgs.every(img=>img.complete&&img.naturalWidth===512&&img.naturalHeight===320)
    },n,{timeout:5000})
    const amounts=await page.locator('.thumbnail img').evaluateAll(imgs=>imgs.map(img=>{
        const g=new OffscreenCanvas(512,320).getContext('2d')
        g.drawImage(img,0,0)
        const bytes=g.getImageData(0,0,512,320).data
        let min=512,max=0,top=320,bottom=0,pixels=0
        for(let i=0;i<bytes.length;i+=4)if(bytes[i+3]){
            const x=(i/4)%512,y=Math.floor(i/2048)
            min=Math.min(x,min);max=Math.max(x,max);top=Math.min(y,top);bottom=Math.max(y,bottom)
            pixels++
        }
        return [min,max,top,bottom,pixels]
    }))
    for(const [x,a,y,b,total] of amounts){
        assert.ok(x>14&&a<498&&y>14&&b<306&&total>2000,String([x,a,y,b,total]))
        assert.ok(a-x>380||b-y>238,'thumbnail fills its frame')
    }
    await frames(page)
    return amounts
}
const search=page=>page.getByRole('searchbox',{name:'Search builds'})
const card=(page,name)=>page.locator('.library li').filter({has:button(page,name)})
const active=locator=>locator.evaluate(el=>document.activeElement===el)

module.exports={samples,create,pictures,search,card}

async function retryLibrary(pageFor,empty){
    const page=await pageFor(p=>p.route('**/api/builds',r=>r.fulfill({status:503,body:'Cannot open the library. Try again.'}),{times:1}))
    const retry=button(page,'Retry')
    await retry.waitFor()
    await frames(page)
    assert.ok(await active(retry))
    if(!empty)await shot(page,'library-error')
    await page.keyboard.press('Enter')
    const next=empty?button(page,'Open a world'):search(page)
    await next.waitFor()
    await frames(page)
    assert.ok(await active(next),'Focus after Retry should reach '+next)
    if(!empty)await pictures(page,3)
    await page.close()
}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    const env={BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db}
    const saved=[]
    await serve(env,async()=>{
        await retryLibrary(pageFor,true)
        const page=await pageFor()
        await button(page,'Open a world').waitFor()
        await shot(page,'first-launch')
        for(const sample of samples)saved.push(await create(page,folder,sample))
        console.log('Thumbnail bounds and nonempty pixels',await pictures(page,4))
        await page.close()
    })
    const file=i=>join(db,'blueprints',saved[i].token+'.mcbp')
    truncateSync(file(0),11)
    await serve(env,async()=>{
        // a reopened window waits for a confirmed copy without showing an empty library
        let finishCopy
        const copying=new Promise(resolve=>{finishCopy=resolve})
        let requests=0
        const page=await pageFor(p=>p.route('**/api/builds',async route=>{
            if(++requests<=2)return route.fulfill({status:202})
            await copying
            await route.continue()
        },{times:3}))
        await page.getByText('Still copying builds and game files…').waitFor()
        assert.ok(await button(page,'Open a world').isHidden())
        await shot(page,'library-recovering')
        finishCopy()
        await page.setViewportSize({width:1440,height:900})
        await pictures(page,3)
        assert.equal(requests,3)
        const visible=page.locator('.library li:visible')
        assert.equal(await visible.count(),4)
        const broken=card(page,'Old Mill')
        assert.match(await broken.innerText(),/file is damaged/)
        assert.ok(await broken.locator('small').isHidden())
        assert.equal(await card(page,'Lighthouse').locator('small').innerText(),'9 × 9 × 16')
        assert.equal(await card(page,'Stone Bridge').locator('small').innerText(),'17 × 5 × 8')
        assert.equal(await card(page,'Harbor Gate').locator('small').innerText(),'7 × 6 × 6')
        await shot(page,'library')
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        assert.equal(await page.locator('.topbar').count(),1)
        assert.deepEqual(await page.locator('.topbar').boundingBox(),{x:0,y:0,width:820,height:52})
        await shot(page,'library-compact')
        await search(page).fill('  LiGht ')
        assert.equal(await visible.count(),1)
        await shot(page,'search')
        let resume
        const held=new Promise(resolve=>{resume=resolve})
        await page.route(/\/api\/worlds\/[a-f0-9]+$/,async route=>{
            if(route.request().method()==='GET')await held
            await route.continue()
        })
        await button(page,'Open a world').click()
        await page.getByRole('progressbar').waitFor()
        await shot(page,'cancel-import')
        await button(page,'Cancel').click()
        resume()
        assert.equal(await search(page).inputValue(),'  LiGht ')
        assert.equal(await visible.count(),1)
        await search(page).fill('no match')
        await button(page,'Clear search').waitFor()
        await shot(page,'empty-search')
        await button(page,'Clear search').click()
        assert.equal(await visible.count(),4)
        await button(page,'Open a world').click()
        await ready(page)
        await shot(page,'library-map')
        await button(page,'Library').click()
        await pictures(page,3)
        const bytes=readFileSync(file(1))
        const newer=Buffer.from(bytes)
        newer[4]=2
        writeFileSync(file(1),newer)
        await button(page,'Stone Bridge').click()
        await page.getByText('Cannot open this build').waitFor()
        assert.match(await page.getByRole('alert').innerText(),/different blueprint version/)
        await shot(page,'version-error')
        await button(page,'Back to library').click()
        await page.getByText('Incompatible file version').waitFor()
        assert.ok(await card(page,'Stone Bridge').locator('small').isHidden())
        await frames(page)
        assert.ok(await button(page,'Stone Bridge options').evaluate(el=>el===document.activeElement))
        await shot(page,'version-card')
        writeFileSync(file(1),bytes)
        const reply=await page.request.post(origin+'/api/builds/'+saved[0].id+'/open',{headers:{Origin:origin}})
        assert.equal(reply.status(),422)
        await page.close()
    })
    renameSync(folder,folder+'-away')
    await serve({...env,BLUECRAFTING_JAR:join(dir,'missing')},async()=>{
        const page=await pageFor()
        await pictures(page,3)
        let resume,arrived
        const held=new Promise(resolve=>{resume=resolve})
        const seen=new Promise(resolve=>{arrived=resolve})
        await page.route('**/open',async route=>{
            const response=await route.fetch()
            arrived((await response.json()).job)
            await held
            await route.fulfill({response})
        },{times:1})
        await button(page,'Harbor Gate').click()
        const job=await seen
        await shot(page,'opening-build')
        await button(page,'Cancel').click()
        const [closed]=await Promise.all([
            page.waitForResponse(r=>r.request().method()==='DELETE'&&r.url().endsWith(job)),
            Promise.resolve().then(resume),
        ])
        assert.ok(closed.ok())
        await search(page).waitFor()
        for(const action of ['Open Harbor Gate','Harbor Gate']){
            await button(page,action).click()
            await page.locator('canvas[data-ready=true]').waitFor()
            assert.match(await page.locator('.topbar').innerText(),/Harbor Gate/)
            await button(page,'Complete model').waitFor()
            await shot(page,'reopened')
            await button(page,'Library').click()
            await pictures(page,3)
        }
        await page.close()
        const cpu=await pageFor(p=>p.addInitScript(()=>Object.defineProperty(navigator,'gpu',{value:undefined})))
        await pictures(cpu,3)
        await button(cpu,'Open Harbor Gate').click()
        await cpu.getByText('This browser cannot show 3D').waitFor()
        await shot(cpu,'library-gpu-error')
        await button(cpu,'Back to library').click()
        await pictures(cpu,3)
        await search(cpu).fill('Bridge')
        assert.equal(await cpu.locator('.library li:visible').count(),1)
        await cpu.close()
        await retryLibrary(pageFor,false)
        const incomplete=await pageFor(p=>p.route('**/thumbnail',r=>r.fulfill({status:404}),{times:1}))
        const fallback=incomplete.getByText('Preview unavailable').filter({visible:true})
        await fallback.waitFor()
        await frames(incomplete)
        await shot(incomplete,'preview-unavailable')
        await fallback.click()
        await button(incomplete,'Complete model').waitFor()
        await button(incomplete,'Library').click()
        await pictures(incomplete,3)
        const matches=incomplete.locator('.library li:visible')
        const query=search(incomplete)
        const rename=async(from,to)=>{
            await button(incomplete,from+' options').click()
            await button(incomplete,'Rename').click()
            const field=incomplete.getByRole('textbox',{name:'Build name'})
            await field.fill(to)
            await field.press('Enter')
            await incomplete.locator('.card-name[title="'+to+'"]').waitFor({state:'attached'})
            await frames(incomplete)
            assert.equal(await query.inputValue(),' i ')
        }
        await query.fill(' i ')
        assert.equal(await matches.count(),3)
        await rename('Lighthouse','Pier')
        assert.equal(await matches.count(),3)
        assert.ok(await active(button(incomplete,'Pier options')))
        await shot(incomplete,'filtered-rename')
        await rename('Pier','Dock')
        assert.equal(await matches.count(),2)
        assert.ok(await active(query))
        await button(incomplete,'Stone Bridge options').click()
        await button(incomplete,'Delete').click()
        await button(incomplete,'Delete').click()
        await incomplete.locator('.card-name[title="Stone Bridge"]').waitFor({state:'detached'})
        await query.waitFor()
        await frames(incomplete)
        assert.equal(await query.inputValue(),' i ')
        assert.equal(await matches.count(),1)
        assert.ok(await active(query))
        await shot(incomplete,'filtered-delete')
        await incomplete.close()
        console.log('Kept search and keyboard focus on matching rename, filtered-out rename and delete')
        console.log('Search, damage, version, cancel, thumbnail and name reopen, map, retry and no-GPU return passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
