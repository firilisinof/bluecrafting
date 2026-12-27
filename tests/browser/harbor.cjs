const assert=require('node:assert/strict')
const {button,ready,game}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const min=[0,0,0],max=[6,5,5]
// each tower has ten private positions per layer plus two shared with the other tower
function block(x,y,z){
    if(x<0||x>6||y<0||y>5||z<0||z>5)return
    const u=x>=4?x-4:x
    if(x!==3&&((z===0&&u!==1)||(z===5&&u===1)||(z===2&&u===1))){
        if(y===0)return 'oak_planks'
        if(y===5)return 'stone_brick_slab[type=bottom,waterlogged=false]'
    }
    if(x===3?z!==1&&z!==2:z<1||z>4||u===1&&(z===2||z===3))return
    if(y===0)return 'cobblestone'
    const accent=x===3?z===1:u===1||z===3
    if(y===2&&accent)return 'glass'
    if(y===3&&accent){
        const facing=z===4?'north':z===1?'south':u===2?'west':'east'
        return 'stone_brick_stairs[half=top,facing='+facing+',shape=straight,waterlogged=false]'
    }
    return 'stone_bricks'
}
function harbor(folder){
    const layers=[]
    for(let y=0;y<6;y++){
        const layer={}
        for(let x=0;x<7;x++)for(let z=0;z<6;z++){
            const item=block(x,y,z)?.split('[')[0]
            if(item)layer[item]=(layer[item]||0)+1
        }
        layers.push(layer)
    }
    assert.deepEqual(layers,[
        {cobblestone:22,oak_planks:8},{stone_bricks:22},{stone_bricks:13,glass:9},
        {stone_bricks:13,stone_brick_stairs:9},{stone_bricks:22},{stone_bricks:22,stone_brick_slab:8},
    ])
    save(folder,{min,max,name:'Harbor Gate',block})
}
async function preview(page){
    await button(page,'Open a world').click()
    await ready(page)
    await outline(page,min,max)
    await button(page,'Continue').click()
    await game(page)
    await page.locator('canvas[data-ready=true]').waitFor()
    await button(page,'Preview').click()
}
async function layer(page,n){
    const slider=page.getByRole('slider',{name:'Layer'})
    await slider.evaluate((range,n)=>{range.value=n;range.dispatchEvent(new Event('input',{bubbles:true}))},n)
    await page.locator('canvas[data-layer="'+n+'"]').waitFor({timeout:2000})
}
module.exports={harbor,preview,layer,min,max,block}
