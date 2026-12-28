const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,origin}=require('./runtime.cjs')
const {save,outline,byte}=require('./fixture.cjs')

const min=[0,15,0],max=[17,16,2]
function fixture(folder,{lintel=false}={}){
    const row=[
        'oak_door[facing=south,half=lower,hinge=left,open=false,powered=false]',
        'oak_slab[type=double,waterlogged=false]',
        'stone_brick_stairs[half=top,facing=north,shape=straight,waterlogged=false]',
        'stone_brick_stairs[half=bottom,facing=south,shape=straight,waterlogged=false]',
        'bedrock','not_registered','white_candle[candles=3,lit=false,waterlogged=false]',
        'oak_slab[type=bottom,waterlogged=true]','water[level=3]','water[level=0]',
        'potted_dandelion','blue_wall_banner[facing=south]','bedrock','infested_chiseled_stone_bricks','redstone_wire[power=0,east=none,west=none,north=none,south=none]',
        'blue_bed[facing=east,part=foot,occupied=false]','blue_bed[facing=east,part=head,occupied=false]',
        'chest[facing=south,type=single,waterlogged=false]',
    ]
    save(folder,{min,max,spawn:[8,17,1],block:(x,y,z)=>{
        if(lintel&&x===0&&z===1&&y===18)return 'oak_planks'
        if(z===1&&y===15)return row[x]
        if(z===1&&x===0&&y===16)return row[0].replace('lower','upper')
    },entities:[
        {id:'minecraft:item_frame',Pos:[10.5,16.5,1.03],Facing:byte(3),Item:{id:'minecraft:diamond',count:1}},
        {id:'minecraft:armor_stand',Pos:[11.5,16,1.5],ArmorItems:[{},{},{},{id:'minecraft:diamond_helmet',count:1}]},
    ],blockEntities:[
        {x:11,y:15,z:1,id:'minecraft:banner',patterns:[{pattern:'minecraft:cross',color:'red'}]},
        {x:17,y:15,z:1,id:'minecraft:chest',Items:[{id:'minecraft:gold_ingot',count:24}]},
    ]})
}
async function enter(page){
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,min,max)
    const [result]=await Promise.all([
        page.waitForResponse(r=>r.url().endsWith('/models')),
        button(page,'Continue').click().then(()=>game(page)),
    ])
    await page.locator('canvas[data-ready=true]').waitFor()
    return result.url().replace(/models$/,'materials')
}
const totals=report=>Object.fromEntries(report.items.map(r=>[r.id,r.total]))
const post=(page,url,layer,after)=>page.request.post(url,{headers:{Origin:origin},data:{layer,after}})
module.exports={fixture,enter,min,max,totals,post}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    fixture(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const url=await enter(page)
        const all=await (await post(page,url,null)).json()
        const top=await (await post(page,url,1)).json()
        const bottom=await (await post(page,url,0)).json()
        const gear={item_frame:1,diamond:1,armor_stand:1,diamond_helmet:1}
        const placed={oak_door:1,oak_slab:3,stone_brick_stairs:2,white_candle:3,water:2,flower_pot:1,dandelion:1,blue_banner:1,
            redstone:1,blue_bed:1,chest:1}
        assert.deepEqual(totals(all),{...placed,...gear})
        assert.deepEqual(totals(top),gear)
        assert.deepEqual(totals(bottom),placed)
        assert.deepEqual(top.notices.map(n=>n.kind),['FromBelow'])
        assert.deepEqual(all.notices.map(n=>n.kind),['Unknown','Survival','Survival','Flowing','Waterlogged'])
        const next=await (await post(page,url,null,22)).json()
        assert.equal(all.notices[1].key,22)
        assert.equal(next.notices[1].key,30)
        assert.equal((await post(page,url,2)).status(),422)
        await button(page,'← Back').click()
        await ready(page)
        assert.equal((await post(page,url,null)).status(),409)
        await page.close()
        console.log('Placement API passed across a seam, variants, equipment, excluded inventory, unknown and survival warnings, cancelled crop')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
