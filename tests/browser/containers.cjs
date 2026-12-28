const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,sample}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[6,1,2]
    const heads=['skeleton_skull','wither_skeleton_skull','player_head','zombie_head','creeper_head','piglin_head','dragon_head']
    const chests=['chest','trapped_chest','ender_chest','chest','chest','trapped_chest','trapped_chest']
    save(folder,{min,max:[6,1,4],spawn:[3,2,1],block:(x,y,z)=>{
        if(x<0||x>6)return
        if(z===0&&y===1)return heads[x]+'[rotation=0]'
        if(z===4&&y===1)return heads[x].replace(/_(skull|head)$/,'_wall_$1')+'[facing=south]'
        if(z===2&&y===0)return chests[x]+'[facing=south,waterlogged=false,type='+(x<3?'single':x%2?'right':'left')+']'
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
        const snap=async name=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,name+'.png')})}
        const {mouse}=page
        const enter=async (min,max)=>{
            await outline(page,min,max)
            await button(page,'Continue').click()
            await game(page)
            await page.locator('canvas[data-ready=true]').waitFor()
            await button(page,'Preview').click()
        }
        const drag=async(dx,dy)=>{
            await mouse.move(525,445)
            await mouse.down()
            await mouse.move(525+dx,445+dy,{steps:5})
            await mouse.up()
            await frames()
        }
        await page.setViewportSize({width:1440,height:900})
        await button(page,'Open a world').click()
        await ready(page)
        await enter(min,max)
        await drag(87,-60)
        const b=await page.locator('canvas').boundingBox()
        const cx=b.x+b.width/2,cy=b.y+b.height/2
        const px=i=>cx+(i-3)*112
        await snap('heads-front')
        const face=await page.screenshot({clip:{x:px(6)-42,y:cy-84,width:84,height:84}})
        const eyes=await page.evaluate(async data=>{
            const bitmap=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
            const g=new OffscreenCanvas(84,84).getContext('2d')
            g.drawImage(bitmap,0,0)
            const a=g.getImageData(0,0,84,42).data
            let counts=[0,0]
            for(let i=0;i<a.length;i+=4){
                if(a[i]>140&&a[i+1]<130&&a[i+2]>180)counts[+(i/4%84>=42)]++
            }
            return counts
        },Array.from(face))
        console.log('Dragon eyes, colored pixels',eyes)
        assert.ok(eyes.every(n=>n>80))
        const names=['Skeleton Skull','Wither Skeleton Skull','Player Head','Zombie Head','Creeper Head','Piglin Head','Dragon Head']
        const pick=async (x,y,want)=>{
            await mouse.click(x,y)
            await frames()
            assert.equal(await page.locator('.pick-label').innerText(),want)
        }
        for(const [i,name] of names.entries())await pick(px(i),cy-25,name)
        for(const [x,name] of [[3,'Chest'],[5,'Trapped Chest']]){
            for(const sign of [-1,1])await pick(px(x)+56+sign*3,cy+48,name)
        }
        await page.keyboard.press('Escape')
        await drag(0,186)
        await snap('heads-top')
        const colors=[]
        for(let i=0;i<7;i++){
            const color=await sample(page,px(i),cy+112)
            colors.push(color)
            if(i===2)assert.ok(color[0]>35&&color[1]>45&&color[2]>50,color.join())
            else assert.ok(color[0]>130&&color[1]>80,color.join())
        }
        console.log('Closed chest top samples',colors)
        for(const i of [3,5]){
            const seam=await sample(page,px(i)+56,cy+112)
            assert.ok(seam[0]>130&&seam[1]>80,seam.join())
        }
        await drag(-37,-92)
        await snap('heads-angle')
        await button(page,'Materials').click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===9&&images.every(img=>img.naturalWidth===64)
        })
        const dragon=page.locator('.item-rows li').filter({hasText:'Dragon Head'}).locator('img')
        const painted=await dragon.evaluate(pic=>{
            const g=new OffscreenCanvas(30,30).getContext('2d')
            g.imageSmoothingEnabled=false
            g.drawImage(pic,0,0,30,30)
            const a=g.getImageData(0,0,30,30).data
            let silhouette=0,purple=0
            for(let i=0;i<a.length;i+=4){
                if(a[i+3])silhouette++
                if(a[i]>130&&a[i+1]<130&&a[i+2]>165)purple++
            }
            return {silhouette,purple}
        })
        console.log('Dragon Head at 30 px',painted)
        assert.ok(painted.silhouette>=120&&painted.purple>=1)
        await snap('heads-items')
        await button(page,'← Back').click()
        await button(page,'← Back').click()
        await ready(page)
        await enter([0,1,4],[6,1,4])
        await drag(87,-60)
        await snap('heads-wall')
        for(let i=0;i<7;i++){
            await mouse.click(px(i),cy)
            await frames()
            assert.match(await page.locator('.pick-label').innerText(),new RegExp(['Skeleton','Wither','Player','Zombie','Creeper','Piglin','Dragon'][i]))
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
