const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {save,outline,byte}=require('./fixture.cjs')
const {shot,store,frames}=require('./saves.cjs')
const {box}=require('./box.cjs')
const {layer}=require('./harbor.cjs')
const {totals}=require('./counts.cjs')
const {ready3d}=require('./terrain.cjs')

const west=[[-13,-7,-5],[-3,25,5]],east=[[3,-7,-5],[13,25,5]]
function village(folder){
    save(folder,{min:west[0],max:east[1],name:'Hill and hollow',block:(x,y,z)=>{
        if(Math.abs(x+8)<=1&&Math.abs(z)<=1){
            if(y===-3)return 'stone'
            if(y>=-2&&y<=7)return x===-8&&z===0?'air':'bricks'
            if(y===8)return 'oak_planks'
        }
        if(Math.abs(x-8)<=1&&Math.abs(z)<=1&&y>=10&&y<=20)return 'stone_bricks'
        if(y<=(x<0?2:9))return 'dirt'
    },entities:[{id:'minecraft:item_frame',Pos:[7.5,21.5,.03125],Facing:byte(3),Item:{id:'minecraft:diamond',count:1}}]})
}

const field=(p,name)=>p.getByLabel(name,{exact:true})
async function propose(page,corners,pair){
    await outline(page,...corners,{detect:'default',heights:'auto'})
    await page.locator('.crop-tools button[type=submit]:enabled').waitFor({timeout:4000})
    assert.deepEqual(await Promise.all(['Bottom','Top'].map(name=>field(page,name).inputValue())),pair.map(String))
}

async function delayed(page){
    let ready,release
    const seen=new Promise(r=>{ready=r})
    const pause=new Promise(r=>{release=r})
    await page.route('**/heights',async route=>{
        const reply=await route.fetch()
        assert.ok(reply.ok())
        ready()
        await pause
        await route.fulfill({response:reply})
    },{times:1})
    await outline(page,...west,{detect:'default',heights:'auto'})
    await seen
    assert.ok(await button(page,'Continue').isDisabled())
    return release
}

async function map(page){
    await page.setViewportSize({width:820,height:610})
    await button(page,'Open a world').click()
    await ready(page)
    const release=await delayed(page)
    await shot(page,'heights-pending')
    await propose(page,east,[9,21])
    release()
    await frames(page)
    assert.equal(await field(page,'Bottom').inputValue(),'9')
    await shot(page,'heights-tight')
    await propose(page,west,[-3,8])
    await field(page,'Bottom').fill('-6')
    await propose(page,east,[-6,21])
    await button(page,'Clear footprint').click()
    const focused=await delayed(page)
    await field(page,'Bottom').focus()
    focused()
    await page.waitForFunction(()=>document.querySelector('input[aria-label=Top]').value==='8')
    assert.equal(await field(page,'Bottom').inputValue(),'')
    assert.equal(await field(page,'Bottom').getAttribute('placeholder'),'-3')
    assert.ok(await button(page,'Continue').isEnabled())
    assert.match(await page.locator('.crop-summary').innerText(),/11 × 11 × 12$/)
    await shot(page,'heights-focused')
    await page.keyboard.type('-6')
    assert.equal(await field(page,'Bottom').inputValue(),'-6')
    await field(page,'Bottom').fill('')
    assert.ok(await button(page,'Continue').isEnabled())
    await page.keyboard.press('Tab')
    assert.equal(await field(page,'Bottom').inputValue(),'-3')
    await propose(page,east,[9,21])
    await button(page,'Clear footprint').click()
    const blur=await delayed(page)
    await field(page,'Top').focus()
    blur()
    await page.waitForFunction(()=>document.querySelector('input[aria-label=Bottom]').value==='-3')
    await field(page,'Top').blur()
    assert.equal(await field(page,'Top').inputValue(),'8')
    await button(page,'Clear footprint').click()
    const typed=await delayed(page)
    await field(page,'Top').fill('13')
    typed()
    await page.locator('.crop-tools button[type=submit]:enabled').waitFor()
    assert.equal(await field(page,'Bottom').inputValue(),'-3')
    assert.equal(await field(page,'Top').inputValue(),'13')
    await button(page,'Clear footprint').click()
    await page.setViewportSize({width:1280,height:840})
    await page.route('**/heights',r=>r.fulfill({status:422,body:'Could not read the ground here. Adjust the outline or enter heights.'}),{times:1})
    await outline(page,...west,{detect:'default',heights:'auto'})
    await page.getByText('Could not read the ground here.',{exact:false}).waitFor()
    await shot(page,'heights-recovery')
    await field(page,'Top').fill('8')
    await field(page,'Bottom').fill('-3')
    assert.ok(await button(page,'Continue').isEnabled())
    await button(page,'Clear footprint').click()
    await propose(page,west,[-3,8])
    await shot(page,'heights-suggested')
    await field(page,'Top').fill('11')
    const [reply]=await Promise.all([
        page.waitForResponse('**/data'),
        button(page,'Continue').click().then(()=>game(page)),
    ])
    const bytes=await reply.body()
    assert.deepEqual(JSON.parse(bytes.subarray(4,4+bytes.readUInt32LE(0))).bounds,{min:[-13,-3,-5],max:[-3,11,5]})
    const path=reply.url().replace(/crops\/\d+\/data$/,'0/heights')
    const invalid=await page.request.post(path,{headers:{Origin:origin},data:[{min:[-3000,0,-3000],max:[3000,0,3000]},[]]})
    assert.equal(invalid.status(),422)
    await ready3d(page)
    await button(page,'← Back').click()
    await ready(page)
    assert.equal(await field(page,'Bottom').inputValue(),'-3')
    assert.equal(await field(page,'Top').inputValue(),'11')
    await propose(page,east,[9,11])
    await field(page,'Bottom').fill('7')
    await propose(page,west,[7,11])
    // a redraw with both fields fixed has no cached heights for this outline
    const [scan]=await Promise.all([
        page.waitForResponse('**/heights'),
        field(page,'Top').fill(''),
    ])
    assert.deepEqual(await scan.json(),[-3,8])
    await page.locator('.crop-tools button[type=submit]:enabled').waitFor()
    assert.equal(await field(page,'Top').getAttribute('placeholder'),'8')
    assert.equal(await field(page,'Bottom').inputValue(),'7')
    const [fresh]=await Promise.all([
        page.waitForResponse('**/data'),
        page.keyboard.press('Enter'),
    ])
    const packet=await fresh.body()
    assert.deepEqual(JSON.parse(packet.subarray(4,4+packet.readUInt32LE(0))).bounds,{min:[-13,7,-5],max:[-3,8,5]})
    await ready3d(page)
    await button(page,'← Back').click()
    await ready(page)
    assert.equal(await field(page,'Top').inputValue(),'8')
    await propose(page,east,[7,21])
    console.log('Basement, hillside, anchor height, redraw, late replies, clearing a height, focused submit, Back, limits and recovery passed')
}

async function expectLayer(page,n,total){
    await page.locator('canvas[data-layer="'+n+'"]').waitFor({timeout:4000})
    assert.equal(await page.locator('.layer-count').innerText(),'Layer '+n+' of '+total)
    const slider=page.getByRole('slider',{name:'Layer',exact:true})
    assert.equal(await slider.inputValue(),String(n))
    assert.equal(await slider.getAttribute('max'),String(total))
    assert.equal(await button(page,'← Previous').isDisabled(),n===1)
    assert.equal(await button(page,'Next →').isDisabled(),n===total)
}
async function materials(page,select,offset,expected){
    const [r]=await Promise.all([
        page.waitForResponse('**/materials'),
        select(),
    ])
    assert.equal(r.request().postDataJSON().layer,offset)
    assert.deepEqual(totals(await r.json()),expected)
}

async function guide(page){
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,[-2,-8,-2],[2,9,2])
    await button(page,'Continue').click()
    await game(page)
    await ready3d(page)
    await button(page,'Preview').click()
    await button(page,'Layers').click()
    await expectLayer(page,1,7)
    await materials(page,()=>button(page,'Materials').click(),6,{oak_planks:1})
    await materials(page,()=>layer(page,2),7,{})
    await materials(page,()=>layer(page,7),12,{item_frame:1,diamond:1})
    await button(page,'Whole build').click()
    await page.locator('.placement-notes.incomplete summary').click()
    await button(page,'Find Bedrock').click()
    await expectLayer(page,4,7)
    await shot(page,'heights-find')
    await button(page,'← Back').click()
    await button(page,'Box').click()
    await button(page,'Remove').click()
    await box(page,[0,-2,0])
    await button(page,'Apply').click()
    await button(page,'Preview').click()
    await expectLayer(page,1,4)
    await button(page,'← Back').click()
    await button(page,'Undo').click()
    const saved=await store(page)
    assert.equal(saved.size[1],7)
    await expectLayer(page,4,7)
    return saved
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),db=join(dir,'db')
    village(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await map(page)
        await page.close()
    })
    const small=join(dir,'steps')
    save(small,{min:[-2,-8,-2],max:[2,9,2],name:'Lighthouse',block:(x,y,z)=>{
        if(x===0&&z===0)return y===-2?'oak_planks':y===1?'bedrock':undefined
    },entities:[{id:'minecraft:item_frame',Pos:[.5,4.5,.03125],Facing:byte(3),Item:{id:'minecraft:diamond',count:1}}]})
    let saved
    await serve({BLUECRAFTING_WORLD:small,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        saved=await guide(page)
        await page.close()
    })
    await serve({BLUECRAFTING_WORLD:join(dir,'gone'),BLUECRAFTING_JAR:join(dir,'gone'),BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await button(page,'Open '+saved.name).click()
        await ready3d(page)
        await button(page,'Layers').click()
        await expectLayer(page,1,7)
        await shot(page,'heights-reopened')
        await page.close()
        console.log('Occupied layers, intermediate gaps, material offsets, Find, selection changes, Undo and saved guide passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
