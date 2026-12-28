const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,serve,button}=require('./runtime.cjs')
const {save,byte}=require('./fixture.cjs')
const {enter,ready3d}=require('./terrain.cjs')
const {tab}=require('./raw.cjs')
const {list}=require('./materials.cjs')
const {store,shot,frames}=require('./saves.cjs')
const {layer}=require('./harbor.cjs')

test(async({dir,pageFor})=>{
    const farm=join(dir,'farm'),wall=join(dir,'wall'),db=join(dir,'db')
    const min=[0,0,0],field=[4,1,2],planks=[3,3,1]
    save(farm,{min,max:field,name:'Harvest',block:(x,y,z)=>{
        if(x>4||z>2||y>1)return
        if(!y)return x?'farmland[moisture=7]':'grass_block[snowy=false]'
        if(x)return 'wheat[age=7]'
        if(!z)return 'hay_block[axis=y]'
    }})
    await serve({BLUECRAFTING_WORLD:farm,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        await enter(page,min,field,false)
        await ready3d(page)
        await store(page)
        const box=await page.locator('canvas').boundingBox()
        await page.mouse.click(box.x+box.width/2,box.y+box.height/2-48)
        const label=page.locator('.pick-label')
        await label.waitFor({timeout:2000})
        assert.equal(await label.innerText(),'Wheat Crops')
        await button(page,'Materials').click()
        await list(page,{'Hay Bale':1,'Wheat Seeds':12,Dirt:12,'Grass Block':3})
        await tab(page).click()
        await list(page,{Wheat:9,'Wheat Seeds':12,Dirt:12,'Grass Block':3})
        assert.equal(await label.innerText(),'Wheat Crops')
        await frames(page)
        await shot(page,'raw-harvest')
        console.log('Inspected Wheat Crops, 12 seed placements and 9 Wheat from one bale')
        await page.close()
    })

    const entities=[['rabbit_foot',1,1],['written_book',2,2],['wheat',1,2]].map(([item,x,y])=>({
        id:'minecraft:item_frame',Pos:[x+.5,y+.5,1.03],Facing:byte(3),Item:{id:'minecraft:'+item,count:1},
    }))
    save(wall,{min,max:planks,name:'Trophy Wall',block:(x,y,z)=>!z&&x<=3&&y<=3?'spruce_planks':'air',entities})
    await serve({BLUECRAFTING_WORLD:wall,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        await enter(page,min,planks,false)
        await ready3d(page)
        await store(page)
        await button(page,'Materials').click()
        await list(page,{'Item Frame':3,"Rabbit's Foot":1,'Written Book':1,Wheat:1,'Spruce Planks':16})
        await tab(page).click()
        await list(page,{Leather:3,'Oak Log':3,'Spruce Log':4,"Rabbit's Foot":1,'Written Book':'?',Wheat:1})
        await frames(page)
        await shot(page,'raw-drops')
        await button(page,'Layers').click()
        await button(page,'This layer').click()
        await layer(page,2)
        await list(page,{Leather:1,'Oak Log':1,'Spruce Log':1,"Rabbit's Foot":1})
        await layer(page,3)
        await list(page,{Leather:2,'Oak Log':2,'Spruce Log':1,'Written Book':'?',Wheat:1})
        await page.close()
        console.log('Three frames, a gathered drop, an unknown book and a carried Wheat item matched at both scopes')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
