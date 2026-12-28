const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,serve,game,contrast}=require('./runtime.cjs')
const {harbor,min,max}=require('./harbor.cjs')
const {outline}=require('./fixture.cjs')
const {shot,frames}=require('./saves.cjs')

const focused=async control=>assert.ok(await control.evaluate(el=>el.matches(':focus-visible')),String(control))
async function press(page,key,n=1){
    for(let i=0;i<n;i++)await page.keyboard.press(key)
}
async function tab(page,control,back=false){
    await press(page,back?'Shift+Tab':'Tab')
    await focused(control)
}

async function map(page,width){
    const btn=name=>button(page,name)
    const canvas=page.locator('canvas')
    const summary=page.locator('.crop-summary')
    const jump=page.getByLabel('X, Z')
    const keys=(...args)=>press(page,...args)
    const valid=()=>page.locator('.crop-tools button[type=submit]:enabled').waitFor({timeout:4000})
    await btn('Open a world').waitFor()
    await tab(page,btn('Open a world'))
    await keys('Enter')
    await ready(page)
    await tab(page,btn('Library'))
    await tab(page,jump)
    await page.keyboard.type('0, 0')
    await keys('Enter')
    await tab(page,btn('Polygon'))
    contrast(...await btn('Polygon').evaluate(el=>[getComputedStyle(el).outlineColor,getComputedStyle(el).boxShadow]))
    await keys('Enter')
    await tab(page,canvas)
    await page.locator('.crosshair').waitFor()
    await keys('=',8)
    await keys('-')
    await shot(page,'map-keyboard-'+width)
    await keys('Enter')
    await keys('Shift+ArrowRight')
    assert.match(await page.locator('.map-status').innerText(),/X 10 Z 0/)
    await keys('ArrowLeft',4)
    await keys('Space')
    await keys('ArrowDown',5)
    await keys('Enter')
    await keys('ArrowLeft',6)
    await keys('Enter')
    await valid()
    assert.match(await summary.innerText(),/^4 corners X 0 to 6 Z 0 to 5/)
    contrast(...await page.locator('.polygon').evaluate(el=>['.edge','.edge-back'].map(s=>getComputedStyle(el.querySelector(s)).stroke)))
    contrast(...await page.locator('.vertices').evaluate(el=>[getComputedStyle(el).fill,getComputedStyle(el).stroke]))
    await keys('Backspace')
    assert.match(await summary.innerText(),/^3 corners /)
    await keys('Enter')
    await valid()
    await shot(page,'polygon-keyboard-'+width)
    await tab(page,btn('Polygon'),true)
    await keys('Enter')
    assert.ok(await page.locator('.polygon').isHidden())
    await tab(page,canvas)
    await keys('Enter')
    await keys('ArrowUp',5)
    await keys('ArrowRight',6)
    assert.match(await summary.innerText(),/^X 0 to 6 Z 0 to 5 Enter to finish$/)
    await shot(page,'rectangle-keyboard-'+width)
    await keys('Enter')
    await valid()
    const before=await summary.innerText()
    assert.equal(before,'X 0 to 6 Z 0 to 5 7 × 6 × 6')
    await keys('Enter')
    await keys('Shift+ArrowLeft')
    assert.match(await summary.innerText(),/X -4 to 6/)
    await keys('Escape')
    await valid()
    assert.equal(await summary.innerText(),before)
    await tab(page,page.getByLabel('Bottom',{exact:true}))
    await tab(page,page.getByLabel('Top',{exact:true}))
    await tab(page,page.getByRole('checkbox',{name:'Detect terrain'}))
    await keys('Space')
    await tab(page,btn('Continue'))
    await keys('Enter')
    const choose=btn('Choose its file')
    await choose.or(page.locator('canvas[aria-label="3D preview"]')).first().waitFor({state:'attached'})
    if(await choose.isVisible()){
        await focused(choose)
        await tab(page,btn('← Back'),true)
        await tab(page,choose)
        await keys('Enter')
    }
    await page.locator('canvas[data-ready=true]').waitFor()
    await frames(page)
    assert.equal(await page.locator('.crop-size').innerText(),'7 × 6 × 6')
}

async function overBridge(page){
    await press(page,'Home')
    await press(page,'a',3)
    await press(page,'w',4)
    await press(page,'ArrowUp',2)
    await press(page,'Shift+ArrowUp')
    await frames(page)
}

async function preview(page,width){
    const btn=name=>button(page,name)
    const keys=(...args)=>press(page,...args)
    const canvas=page.locator('canvas')
    const count=async()=>Number(await page.getByRole('toolbar').getAttribute('data-count'))
    const origin=await count()
    const seek=async(control,back=false)=>{
        for(let i=0;i<20;i++){
            if(await control.evaluate(el=>document.activeElement===el))return
            await keys(back?'Shift+Tab':'Tab')
        }
        assert.fail('Tab did not reach '+control)
    }
    const pick=async()=>{
        await focused(canvas)
        await keys('Enter')
        await page.locator('canvas[data-working=false]').waitFor()
        await frames(page)
    }
    const height=(await canvas.boundingBox()).height
    const scale=(height-164)/(Math.cos(.54)*6+Math.sin(.54)*13*Math.SQRT1_2)
    const tool=async name=>{
        await seek(btn(name),true)
        await keys('Enter')
        await seek(canvas)
    }
    await focused(btn('← Back'))
    await seek(canvas)
    await overBridge(page)
    await pick()
    const label=page.locator('.pick-label')
    await label.filter({hasText:/stone bricks X 3 Y 5 Z 2/i}).waitFor({timeout:2000})
    await keys('=')
    await keys('d')
    await frames(page)
    await keys('a')
    await frames(page)
    await keys('-')
    await pick()
    assert.match(await label.innerText(),/X 3 Y 5 Z 2/)
    await shot(page,'aim-editor-'+width)

    await tool('Wand')
    await pick()
    await btn('Apply').waitFor({timeout:2500})
    assert.equal(await count(),origin)
    await shot(page,'aim-wand-'+width)
    await keys('Escape')
    assert.ok(await btn('Apply').isHidden())
    await tool('Brush')
    await pick()
    assert.equal(await count(),origin-1)
    await keys('Control+z')
    await frames(page)
    assert.equal(await count(),origin)
    await tool('Box')
    await pick()
    await keys('ArrowLeft',Math.round(scale/12))
    await pick()
    await page.getByText('Remove 2 blocks',{exact:true}).waitFor({timeout:2500})
    await shot(page,'aim-box-'+width)
    await keys('Escape',2)
    await seek(btn('Preview'),true)
    await keys('Enter')
    await btn('Layers').waitFor()
    await frames(page)
    await focused(canvas)
    await overBridge(page)
    await pick()
    await label.filter({hasText:/stone bricks/i}).waitFor({timeout:2000})
    await shot(page,'aim-inspect-'+width)
    await tab(page,btn('Materials'))
    await tab(page,btn('Fit'))
    await tab(page,btn('View options'))
    await tool('Measure')
    await pick()
    await keys('ArrowRight',Math.round(2*scale/12))
    await pick()
    assert.equal(await page.locator('.measurement').innerText(),'3 blocks with 1 between')
    await shot(page,'aim-measure-'+width)
    await keys('Escape')
    await tool('Layers')
    await tab(page,btn('Materials'))
    await tab(page,btn('Fit'))
    await tab(page,btn('View options'))
    const layer=page.getByRole('slider',{name:'Layer'})
    await tab(page,layer)
    await keys('ArrowRight')
    assert.equal(await layer.inputValue(),'2')
}

async function switchInput(page,screen){
    const canvas=page.locator('canvas')
    const {keyboard,mouse}=page
    const check=async (action,on)=>{
        const [frame,crosshair,hint]=await canvas.evaluate(c=>[
            getComputedStyle(c.parentElement,'::after').content!=='none',
            !!document.querySelector('.crosshair').offsetWidth,
            !!document.querySelector('.key-hint,.keyboard-help').offsetWidth,
        ])
        const help=screen!=='viewer'&&!(screen==='map'&&action==='arrow')
        assert.deepEqual([frame,crosshair,hint],[on,on,on&&help],screen+' '+action)
    }
    await mouse.click(630,370)
    await check('click',false)
    await keyboard.down('Shift')
    await check('Shift',false)
    await mouse.down()
    await mouse.move(668,380,{steps:4})
    await mouse.up()
    await keyboard.up('Shift')
    await check('pan',false)
    await press(page,'Escape')
    await check('Escape',false)
    await shot(page,screen+'-pointer')
    await press(page,'ArrowLeft')
    await check('arrow',true)
    if(screen==='map'){
        // the first corner replaces the hints with the crop summary
        await press(page,'Backspace')
        await check('remove corner',true)
    }
    await mouse.move(662,380)
    await check('move',false)
    await press(page,'Shift+Tab')
    await tab(page,canvas)
    await check('Tab',true)
    await mouse.wheel(0,-100)
    await frames(page)
    await check('wheel',false)
}

async function duringDetection(page){
    const canvas=page.locator('canvas')
    const count=()=>page.getByRole('toolbar').getAttribute('data-count')
    const before=await count()
    // compare a patch of the model away from the crosshair and the progress panel
    const image=async()=>{
        await frames(page)
        return page.screenshot({clip:{x:375,y:270,width:245,height:340}})
    }
    let release
    const paused=new Promise(done=>{release=done})
    const result='**/terrain/*/result'
    await page.route(result,async route=>{
        const response=await route.fetch()
        await paused
        await route.fulfill({response})
    },{times:1})
    try{
        await button(page,'Terrain options').press('Enter')
        await Promise.all([
            page.waitForRequest(result),
            button(page,'Detect terrain').press('Enter'),
        ])
        await page.getByRole('progressbar',{name:'Detecting terrain'}).waitFor()
        await canvas.focus()
        await focused(canvas)
        await press(page,'Home')
        const fit=await image()
        for(const key of ['=','ArrowRight','w','a']){
            await press(page,key)
            assert.ok(!(await image()).equals(fit),key+' moves the camera during detection')
            await press(page,'Home')
            assert.ok((await image()).equals(fit),'Home fits the model')
        }
        await overBridge(page)
        for(const key of ['Enter','Space']){
            await press(page,key)
            await frames(page)
            assert.equal(await count(),before)
            assert.ok(await page.locator('.pick-label').isHidden())
        }
    }finally{
        release()
    }
    await page.locator('canvas[data-ready=true]').waitFor()
    await press(page,'Enter')
    await page.locator('.pick-label').filter({hasText:/X 3 Y 5 Z 2/}).waitFor({timeout:3000})
    await press(page,'Escape')
    await press(page,'Home')
}

async function mixed(page){
    await button(page,'Open a world').click()
    await ready(page)
    await button(page,'Polygon').click()
    await switchInput(page,'map')
    // restore the scale used to place the two corners in outline()
    await page.mouse.wheel(0,100)
    await frames(page)
    await button(page,'Polygon').click()
    await outline(page,min,max)
    await button(page,'Continue').click()
    await game(page)
    await page.locator('canvas[data-ready=true]').waitFor()
    assert.equal(await page.locator('.crop-size').innerText(),'7 × 6 × 6')
    await switchInput(page,'editor')
    await duringDetection(page)
    await button(page,'Preview').click()
    await button(page,'Layers').waitFor()
    await switchInput(page,'viewer')
    await page.close()
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    harbor(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        for(const [width,height] of [[820,610],[1280,840],[1440,900],[1920,1080]]){
            const page=await pageFor(null,1,{width,height})
            await map(page,width)
            await preview(page,width)
            await page.close()
            console.log('Keyboard map, crop, camera, wand, brush, box, inspect, measure and layers passed',width,height)
        }
        await mixed(await pageFor())
        console.log('Mouse, pan, Escape, Tab, arrows and wheel switched cleanly on map, editor and viewer')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
