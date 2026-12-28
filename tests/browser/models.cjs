const assert=require('node:assert/strict')
const {join}=require('node:path')
const {execFileSync}=require('node:child_process')
const {test, button, game, ready, serve, sample}=require('./runtime.cjs')
const {post,totals}=require('./counts.cjs')
const {outline, save, byte}=require('./fixture.cjs')

const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
const min=[0,0,0],max=[11,4,1]
const base=[
    'stone_brick_stairs[facing=south,half=top,shape=outer_left,waterlogged=false]',
    'oak_slab[type=top,waterlogged=false]',
    'oak_fence[north=false,south=false,east=true,west=false,waterlogged=false]',
    'oak_fence[north=false,south=false,east=false,west=true,waterlogged=false]',
    'glass_pane[north=false,south=false,east=true,west=true,waterlogged=false]',
    'water[level=5]',
    'oak_slab[type=bottom,waterlogged=true]',
    'oak_door[facing=south,half=lower,hinge=left,open=false,powered=false]',
    'chiseled_stone_bricks',
    'oak_wall_sign[facing=south,waterlogged=false]',
    'blue_wall_banner[facing=south]',
    'chest[facing=south,type=single,waterlogged=false]',
]

test(async({dir,pageFor})=>{
    const folder=join(dir,'input'),jar=join(dir,'without-model.jar')
    if(!process.env.BLUECRAFTING_JAR)throw new Error('Provide BLUECRAFTING_JAR for the model check')
    execFileSync('python3',['-c',`import sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as a, zipfile.ZipFile(sys.argv[2],"w") as b:
 for name in a.namelist():
  if name.endswith(('.json','.png')) and not ('/models/' in name and name.endswith('/chiseled_stone_bricks.json')):b.writestr(name,a.read(name))`,process.env.BLUECRAFTING_JAR,jar])
    save(folder,{min,max,block:(x,y,z)=>{
        if(z===0&&y===1)return 'gold_block'
        if(z===1&&y===1)return base[x]
        if(z===1&&y===2&&x===7)return base[7].replace('lower','upper')
    },blockEntities:[
        {x:9,y:1,z:1,id:'minecraft:sign',front_text:{messages:['"Hello"','"WORLD"','""','""'],color:'black'}},
        {x:10,y:1,z:1,id:'minecraft:banner',patterns:[{pattern:'minecraft:cross',color:'red'}]},
    ],entities:[
        {id:'minecraft:painting',Pos:[2,3.5,1.03125],TileX:1,TileY:3,TileZ:1,facing:byte(0),variant:'minecraft:pool'},
        {id:'minecraft:item_frame',Pos:[4.5,3.5,1.03125],TileX:4,TileY:3,TileZ:1,Facing:byte(3),ItemRotation:byte(1),Item:{id:'minecraft:diamond',count:1}},
        {id:'minecraft:armor_stand',Pos:[6.5,3,1.5],ShowArms:byte(1),Pose:{Head:[0,20,0]},ArmorItems:[{},{},{id:'minecraft:iron_chestplate',count:1},{id:'minecraft:diamond_helmet',count:1}]},
        {id:'minecraft:glow_item_frame',Pos:[8.5,3.5,1.03125],TileX:8,TileY:3,TileZ:1,Facing:byte(3),Item:{id:'minecraft:apple',count:1}},
    ]})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db'),BLUECRAFTING_JAR:jar},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        const [models]=await Promise.all([
            page.waitForResponse(r=>r.url().endsWith('/models')),
            button(page,'Continue').click().then(()=>game(page)),
        ])
        const canvas=page.locator('canvas[data-ready=true]')
        await canvas.waitFor()
        const report=await (await post(page,models.url().replace(/models$/,'materials'),null)).json()
        assert.equal(totals(report).chiseled_stone_bricks,1)
        const bytes=await (await models).body()
        const [states,extras]=JSON.parse(bytes.subarray(4,4+bytes.readUInt32LE(0)))
        assert.equal(states.filter(s=>s.missing).length,1)
        assert.equal(extras.length,6)
        assert.ok(extras.every(e=>!e.shape.missing))
        const b=await canvas.boundingBox()
        const scale=Math.min(112,(b.width-100)*Math.SQRT2/14,(b.height-164)/(5*Math.cos(.54)+14*Math.SQRT1_2*Math.sin(.54)))
        const {mouse}=page
        await mouse.move(525,445)
        await mouse.down()
        await mouse.move(612,385,{steps:5})
        await mouse.up()
        await frames(page)
        const label=page.locator('.pick-label')
        const click=async (x,y,want)=>{
            await mouse.click(b.x+b.width/2+(x-6)*scale,b.y+b.height/2+(2.5-y)*scale)
            try{
                await page.waitForFunction(w=>document.querySelector('.pick-label').innerText.toLowerCase().includes(w),want,{timeout:1600})
            }catch{
                assert.fail('at '+x+', '+y+' expected '+want+' got '+await label.innerText())
            }
        }
        const snap=async name=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,name+'.png')})}
        await snap('models')
        for(const simple of [false,true]){
            if(simple){
                await button(page,'View options').click()
                await button(page,'Simple colors').click()
                await button(page,'View options').click()
                await frames(page)
                await snap('models-simple')
            }
            await click(.22,1.24,'gold block')
            await click(.77,1.24,'stone brick stairs')
            await click(.22,1.82,'stone brick stairs')
            await click(1.33,1.25,'gold block')
            await click(1.33,1.78,'oak slab')
            await click(2.87,1.8,'oak fence')
            await click(2.87,1.11,'gold block')
            await click(4.5,1.5,'gold block')
            await click(5.5,1.18,'water')
            await click(5.5,1.65,'gold block')
            await click(6.5,1.68,'oak slab')
            await click(7.5,2.14,'oak door')
            await click(8.5,1.5,'chiseled stone bricks')
            await click(9.5,1.45,'oak wall sign')
            await click(10.5,1.5,'blue wall banner')
            await click(11.5,1.4,'chest')
            await click(2.6,3.5,'painting · x 1')
            await click(4.5,3.5,'item frame · x 4')
            await click(6.5,3.94,'armor stand · x 6')
            await click(8.5,3.5,'glow item frame · x 8')
        }
        console.log('Both color modes passed shape, transparency, level, waterlogging, door, missing model and decoration picks')
        await button(page,'View options').click()
        await button(page,'Simple colors').click()
        await button(page,'View options').click()
        const color=()=>sample(page,Math.round(b.x+b.width/2+2.76*scale),Math.round(b.y+b.height/2+scale))
        await button(page,'Remove').click()
        await button(page,'Terrain').click()
        await mouse.click(b.x+b.width/2+2.5*scale,b.y+b.height/2+scale)
        await button(page,'Undo').waitFor()
        await page.locator('.edit-tools button:enabled').filter({hasText:'Undo'}).waitFor()
        await frames(page)
        const marked=await color()
        assert.ok(marked[0]>marked[2]+10 && marked[2]<205,String(marked))
        await snap('missing-removed')
        await button(page,'Undo').click()
        await frames(page)
        assert.ok((await color()).every(v=>v>230))
        await button(page,'Preview').click()
        await button(page,'Layers').click()
        const slider=page.getByRole('slider',{name:'Layer'})
        // the first occupied layer is Y 1, with the missing model
        await page.locator('canvas[data-layer="1"]').waitFor()
        await click(8.5,1.5,'chiseled stone bricks')
        await frames(page)
        const bright=await color()
        assert.ok(bright.every(v=>v>230),String(bright))
        await snap('missing-picked')
        await button(page,'Materials').click()
        const known=page.locator('.item-rows li').filter({hasText:'Chiseled Stone Bricks'})
        await known.locator('img[src]').waitFor()
        await frames(page)
        assert.equal(await known.locator('span').last().innerText(),'1')
        assert.equal(await label.innerText(),'Chiseled Stone Bricks')
        await snap('missing-counted')
        await button(page,'Materials').click()
        await slider.press('ArrowRight')
        await page.locator('canvas[data-layer="2"]').waitFor()
        await mouse.click(42,160)
        await label.waitFor({state:'hidden'})
        await click(8.5,1.5,'chiseled stone bricks')
        await frames(page)
        const dim=await color()
        assert.ok(dim[0]<200&&dim[2]>dim[0]+40,String(dim))
        await snap('missing-dim')
        await button(page,'View options').click()
        await page.getByLabel('Lower layers',{exact:true}).selectOption('hidden')
        await button(page,'View options').click()
        await label.waitFor({state:'hidden'})
        await mouse.click(b.x+b.width/2+2.5*scale,b.y+b.height/2+scale)
        await frames(page)
        assert.ok(await label.isHidden())
        console.log('Missing model picks and visibility passed, active RGB',bright,'dimmed RGB',dim)
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
