const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve,ready,game,sample}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')
const {ready3d}=require('./terrain.cjs')
const {store,shot,frames}=require('./saves.cjs')
const {tab}=require('./raw.cjs')

function smithy(folder) {
    const min=[0,0,0],max=[22,14,16]
    const stair=(wood,facing)=>wood+'_stairs[half=bottom,facing='+facing+',shape=straight,waterlogged=false]'
    save(folder,{min,max,name:'Riverside Smithy',block:(x,y,z)=>{
        if(x>22||y>14||z>16)return
        const a=Math.abs(x-11),b=Math.abs(z-8)
        if(y<3)return y===2?(a===11||b===8?'polished_andesite':'stone_bricks'):'cobblestone'
        const forge=x>=3&&x<=5&&z>=6&&z<=8
        if(forge){
            if(y===14)return x===4&&z===7?'air':'brick_slab[type=bottom,waterlogged=false]'
            if(y===13)return 'polished_blackstone_bricks'
            if(y===3&&z===8&&x===4)return 'furnace[facing=south,lit=true]'
            return 'bricks'
        }
        if(a>10||b>7)return
        if(y===3&&z===13&&a===3)return (x<11?'damaged':'chipped')+'_anvil[facing=south]'
        if(y===3&&z===11&&a===0)return 'smithing_table'
        if(y===8&&b<=5&&a<=9)return a===9||b===5?'dark_oak_log[axis=x]':'spruce_planks'
        if(y===13-b&&b<=5)return b===0?'oxidized_cut_copper':stair(a===10?'deepslate_tile':'weathered_cut_copper',z<8?'south':'north')
        if(a>9||b>5||y>13-b)return
        if((x-2)%6===0&&b===5||a===9&&b===0)return 'stripped_spruce_log[axis=y]'
        if(y>8&&a===9)return b===0?'glowstone':'white_terracotta'
        if(y>8)return
        if(b===5&&a<3)return
        if(y===3&&z===12&&a>3)return ['gold_block','redstone_block','diamond_block','emerald_block','iron_block','amethyst_block'][a-4]
        if(b===5||a===9){
            if(y===3)return 'deepslate_bricks'
            if((y===5||y===6)&&(a===9?b===2||b===3:a>=5&&a<=7))return 'light_blue_stained_glass'
            return y===4?'oak_planks':'smooth_sandstone'
        }
    }})
    return {min,max}
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const {min,max}=smithy(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        await button(page,'Open a world').click()
        await ready(page)
        const zoom=6
        await outline(page,min,max,{zoom})
        await frames(page)
        // the map must distinguish the weathered roof, oxidized ridge and brick chimney before loading textures
        const box=await page.locator('canvas[aria-label="World map"]').boundingBox()
        const scale=3*(4/3)**zoom
        const at=(x,z)=>sample(page,Math.round(box.x+box.width/2+(x-11)*scale),Math.round(box.y+box.height/2+(z-8)*scale))
        const roof=await at(11,11),ridge=await at(11,8),chimney=await at(4,6)
        console.log('Map roof, ridge and chimney before choosing a JAR',roof,ridge,chimney)
        assert.ok(roof[1]>roof[0]+25&&roof[1]>roof[2]+20)
        assert.ok(ridge[2]>ridge[0]+35&&ridge[1]>ridge[0]+45)
        assert.ok(chimney[0]>chimney[1]+50)
        await shot(page,'smithy-map')
        await button(page,'Continue').click()
        await game(page)
        await ready3d(page)
        await store(page)
        await button(page,'Materials').click()
        await tab(page).click()
        const panel=page.getByRole('tabpanel',{name:'Raw resources'})
        await page.waitForFunction(()=>{
            const pics=Array.from(document.querySelectorAll('.item-rows[aria-label="Raw resources"] img'))
            return pics.length>=16&&pics.every(pic=>pic.naturalWidth===64)
        })
        const names=await panel.locator('.item-rows li').evaluateAll(rows=>rows.map(r=>[r.children[1].innerText,r.children[2].innerText]))
        console.log('Smithy supplies',Object.fromEntries(names))
        const supply=Object.fromEntries(names)
        // 782 foundation, 316 for stone bricks and 8 in the furnace
        assert.equal(supply.Cobblestone,'1,106')
        assert.deepEqual(names.slice(0,5).map(([name])=>name),['Raw Copper','Cobblestone','Clay Ball','Coal','Sand'])
        for(let i=1;i<names.length-2;i++){
            const qty=j=>Number(names[j][1].replaceAll(',',''))
            assert.ok(qty(i-1)>=qty(i))
        }
        assert.deepEqual(names.slice(-2),[['Chipped Anvil','?'],['Damaged Anvil','?']])
        assert.equal(supply['Raw Gold'],'18')
        assert.equal(supply.Diamond,'18')
        assert.equal(supply.Emerald,'18')
        assert.equal(supply['Redstone Dust'],'18')
        // 56 stripped logs, plus 144 planks
        assert.equal(supply['Spruce Log'],'92')
        // 146 weathered stairs and 18 oxidized ridge blocks need 224 and 20 copper blocks
        assert.equal(supply['Raw Copper'],'2,196')
        assert.equal(await panel.locator('.placement-notes').count(),0)
        await frames(page)
        await shot(page,'smithy-supplies')
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await shot(page,'smithy-small')
        await panel.focus()
        await panel.press('End')
        await page.waitForFunction(()=>{
            const p=document.getElementById('material-items')
            return p.scrollHeight-p.scrollTop-p.clientHeight<1
        },null,{timeout:2000})
        await shot(page,'smithy-last')
        await tab(page,'Blocks').click()
        assert.equal(await page.getByRole('tabpanel',{name:'Blocks'}).evaluate(el=>el.scrollTop),0)
        await tab(page).click()
        assert.equal(await panel.evaluate(el=>el.scrollTop),0)
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
