const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[6,1,0]
    const facing=['up','east','west','south','north','down']
    const details=['cherry_leaves','potted_fern','pink_petals[facing=north,flower_amount=4]',
        'melon_stem[age=2]','pumpkin_stem[age=7]','attached_melon_stem[facing=east]','water_cauldron[level=3]']
    save(folder,{min,max,spawn:[3,2,0],block:(x,y,z)=>{
        if(z!==0||x<0||x>6)return
        if(y===1)return details[x]
        if(!y)return x===6?'pink_shulker_box[facing=up]':'white_shulker_box[facing='+facing[x]+']'
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
        const snap=async name=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,name+'.png')})}
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        await game(page)
        const canvas=page.locator('canvas[data-ready=true]')
        await canvas.waitFor()
        await button(page,'Preview').click()
        const b=await canvas.boundingBox()
        const left=b.x+b.width/2-392,mid=b.y+b.height/2
        const {mouse}=page
        await mouse.move(525,445)
        await mouse.down()
        await mouse.move(612,385,{steps:5})
        await mouse.up()
        await frames()
        await snap('tint-front')
        const image=await page.screenshot({clip:{x:left,y:mid-112,width:784,height:224}})
        const stats=await page.evaluate(async data=>{
            const bitmap=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
            const g=new OffscreenCanvas(784,224).getContext('2d')
            g.drawImage(bitmap,0,0)
            function count(x,y,width,height,match){
                const rgba=g.getImageData(x,y,width,height).data
                let pixels=0
                for(let i=0;i<rgba.length;i+=4)if(match(rgba[i],rgba[i+1],rgba[i+2]))pixels++
                return pixels
            }
            return {
                leaks:count(2,114,780,108,(r,g,b)=>b>r+55&&b>g+32),
                pink:count(2,2,108,108,(r,g,b)=>r>130&&r>g+20&&b>g),
                fern:count(112,0,112,112,(r,g,b)=>g>r+10&&g>b+10),
                stem:count(448,0,112,112,(r,g,b)=>r>b+50&&g>b+50),
            }
        },Array.from(image))
        console.log('Facing boxes and colored texels',stats)
        assert.equal(stats.leaks,0)
        assert.ok(stats.pink>3000&&stats.fern>200&&stats.stem>40)
        for(let x=0;x<6;x++){
            await mouse.click(left+x*112+56,mid+75)
            await frames()
            assert.equal(await page.locator('.pick-label').innerText(),'White Shulker Box')
        }
        await page.keyboard.press('Escape')
        await mouse.move(525,445)
        await mouse.down()
        await mouse.move(562,466,{steps:5})
        await mouse.up()
        await frames()
        await snap('tint-above')
        await button(page,'Materials').click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length>6&&images.every(img=>img.naturalWidth===64)
        })
        await snap('tint-items')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
