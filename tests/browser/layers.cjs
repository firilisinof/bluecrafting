const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[66,40,4]
    const column=['stone','copper_block','lapis_block','diamond_block','emerald_block']
    const names=['stone','block of copper','block of lapis lazuli','block of diamond','block of emerald']
    save(folder,{min:[0,-64,0],max:[66,319,4],block:(x,y,z)=>{
        if(x===65&&z===1&&y===3)return 'blue_stained_glass'
        if(x>=62&&x<=66&&z>=0&&z<=4)return column[(y+65)%5]
        if(x<=4&&y>=0&&y<6&&z<=4){
            if(y===0)return 'gold_block'
            if(x===0||x===4||z===0||z===4||y===5)return 'bricks'
        }
        if(x===6&&z===2&&y===2)return 'iron_block'
        if(x===6&&z===2&&y===4)return 'coal_block'
        if(x===8&&z===2&&y===3)return 'stone_brick_stairs[half=top,facing=north,shape=outer_right,waterlogged=false]'
        if(x===9&&z===2&&y===3)return 'oak_fence[east=true,west=false,north=false,south=false,waterlogged=false]'
        if(x===10&&z===2&&y===3)return 'oak_fence[east=false,west=true,north=false,south=false,waterlogged=false]'
        if(x===12&&z===2&&y>=0&&y<=6)return 'water[level=0]'
    },entities:[{id:'minecraft:armor_stand',Pos:[14.5,3,2.5]}]})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const {mouse}=page
        const enter=async (a,b)=>{
            await outline(page,a,b)
            await button(page,'Continue').click()
            await game(page)
            await page.locator('canvas[data-ready=true]').waitFor()
            await button(page,'Preview').click()
            assert.equal(await page.locator('canvas').count(),1)
            assert.equal(await page.locator('.crop-size').isVisible(),false)
            assert.doesNotMatch(await page.locator('body').innerText(),/Drag to orbit|X [0-9]|[0-9] ×|scene\.|\|_\|/)
            await button(page,'Layers').click()
            await layer(1)
        }
        const leave=async()=>{
            await button(page,'← Back').click()
            await button(page,'Preview').waitFor()
            await button(page,'← Back').click()
            await ready(page)
        }
        const slider=page.getByRole('slider',{name:'Layer'})
        const next=button(page,'Next →')
        const previous=button(page,'← Previous')
        const label=page.locator('.pick-label')
        const layer=async n=>{
            await page.locator('canvas[data-layer="'+n+'"]').waitFor({timeout:2200})
            assert.equal(await slider.inputValue(),String(n))
            assert.equal(await page.locator('.layer-count').innerText(),'Layer '+n+' of '+await slider.getAttribute('max'))
        }
        const set=async n=>{
            await slider.evaluate((range,n)=>{range.value=n;range.dispatchEvent(new Event('input',{bubbles:true}))},n)
            await layer(n)
        }
        const lower=async setting=>{
            await button(page,'View options').click()
            await page.getByLabel('Lower layers',{exact:true}).selectOption(setting)
            await button(page,'View options').click()
            await frames(page)
        }
        await button(page,'Open a world').click()
        await ready(page)
        await enter(min,max)
        assert.ok(await previous.isDisabled())
        const canvas=await page.locator('canvas').boundingBox()
        const scale=Math.min((canvas.width-100)/(72*Math.SQRT1_2),(canvas.height-164)/(41*Math.cos(.54)+Math.sin(.54)*72*Math.SQRT1_2))
        const look=async (dx,dy)=>{
            await mouse.move(525,445)
            await mouse.down()
            await mouse.move(525+dx,445+dy,{steps:5})
            await mouse.up()
            await frames(page)
        }
        await look(87,125)
        const pick=async (x,want,z=2)=>{
            await mouse.click(canvas.x+canvas.width/2+(x-33)*scale,canvas.y+canvas.height/2+(z-2)*scale)
            try{
                await page.waitForFunction(w=>{const el=document.querySelector('.pick-label');return w?el&&!el.hidden&&el.innerText.toLowerCase()===w:!el||el.hidden},want,{timeout:1300})
            }catch{assert.fail('layer '+await slider.inputValue()+' x '+x+' want '+want+' got '+await label.innerText())}
        }
        await pick(64,'stone')
        for(const n of [2,16,17,31,32,33,34,41]){
            await set(n)
            for(const x of [63,64])await pick(x,names[(n-1)%5])
        }
        assert.ok(await next.isDisabled())
        console.log('Selectable top faces across vertical and horizontal seams')
        await set(4)
        await pick(8,'stone brick stairs')
        await previous.click()
        await layer(3)
        await label.waitFor({state:'hidden'})
        await button(page,'Complete model').click()
        await label.waitFor()
        assert.equal(await slider.isVisible(),false)
        await button(page,'Layers').click()
        await layer(3)
        await label.waitFor({state:'hidden'})
        await next.click()
        await layer(4)
        await label.waitFor()
        assert.equal(await label.innerText(),'Stone Brick Stairs')
        await pick(9,'oak fence')
        await pick(12,'water')
        await pick(14,'armor stand')
        await set(3)
        await pick(14,null)
        await set(4)
        await pick(2,'block of gold')
        await pick(6,'block of iron')
        await lower('visible')
        await pick(6,'block of iron')
        await lower('hidden')
        await label.waitFor({state:'hidden'})
        await pick(6,null)
        await pick(2,null)
        // alternating solid and translucent ranges in two spatial chunks share the active plane
        await pick(12,'water')
        await pick(65,'blue stained glass',1)
        await set(5)
        await pick(65,names[4],1)
        await pick(6,'block of coal')
        await set(6)
        await pick(2,'bricks')
        await pick(-1,null)
        await set(33)
        await look(0,-400)
        await pick(64,names[32%5])
        await set(4)
        await pick(65,'blue stained glass',3)
        await pick(12,'water')
        await set(3)
        await pick(65,names[2],3)
        await set(4)
        await pick(65,'blue stained glass',3)
        await set(33)
        console.log('Translucent and solid ranges from both sides in separate chunks passed')
        console.log('Room, stair, fence, water, decoration, empty level, grid and hidden underside passed')
        const box=await slider.boundingBox()
        const sx=box.x+5.5,ex=box.x+box.width-5.5,sy=box.y+box.height/2
        await mouse.click(sx+(ex-sx)*.6,sy)
        await layer(25)
        await mouse.move(sx+(ex-sx)*.6,sy)
        await mouse.down()
        for(const x of [ex,sx,ex,sx])await mouse.move(x,sy,{steps:14})
        await mouse.up()
        await layer(1)
        await leave()
        await enter([64,-64,2],[64,319,2])
        assert.equal(await slider.getAttribute('max'),'384')
        assert.equal(await page.locator('.ticks i').count(),0)
        await slider.press('End')
        await layer(384)
        assert.ok(await next.isDisabled())
        await previous.click()
        await layer(383)
        await slider.press('Home')
        await layer(1)
        assert.ok(await previous.isDisabled())
        await slider.evaluate(r=>{
            for(const n of [384,2,377,3,383,1,191]){
                r.value=n;r.dispatchEvent(new Event('input',{bubbles:true}))
            }
        })
        await layer(191)
        await frames(page)
        await layer(191)
        await leave()
        await enter([64,16,2],[64,16,2])
        assert.ok(await previous.isDisabled()&&await next.isDisabled()&&await slider.isDisabled())
        console.log('Native click, drag, rapid reversals, keyboard, 384 layers and single layer passed')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
