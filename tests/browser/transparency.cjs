const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,sample}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[6,3,6]
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const {mouse}=page
        const seen={}
        for(const [name,front,back] of [['both',true,true],['near',true,false],['far',false,true]]){
            save(folder,{min,max,block:(x,y,z)=>{
                if(y===0)return 'stone'
                if(y!==1&&y!==2)return
                if(z===3&&front)return 'red_stained_glass'
                if(z===2&&back)return x<3?'water[level=0]':'blue_stained_glass'
            }})
            await button(page,'Open a world').click()
            await ready(page)
            await outline(page,min,max)
            await button(page,'Continue').click()
            await game(page)
            const canvas=page.locator('canvas[data-ready=true]')
            await canvas.waitFor()
            const b=await canvas.boundingBox()
            const scale=Math.min(112,(b.width-100)/(7*Math.SQRT2),(b.height-164)/(4*Math.cos(.54)+7*Math.SQRT2*Math.sin(.54)))
            for(const [side,dx,dy] of [['south',87,-60],['north',349,0],['above',0,20],['below',0,-40]]){
                if(side==='above'){
                    await button(page,'Preview').click()
                    await button(page,'Layers').click()
                    const slider=page.getByRole('slider',{name:'Layer'})
                    for(let n=0;n<2;n++)await slider.press('ArrowRight')
                    await page.locator('canvas[data-layer="3"]').waitFor()
                    await button(page,'View options').click()
                    await page.getByLabel('Lower layers',{exact:true}).selectOption('visible')
                    await button(page,'View options').click()
                }
                await mouse.move(525,445)
                await mouse.down()
                await mouse.move(525+dx,445+dy,{steps:6})
                await mouse.up()
                await frames(page)
                // stay clear of the near edge of the stone floor when looking up
                const cy=Math.round(b.y+b.height/2+scale*(side==='below'?.19:.48))
                const points=[1,4].map(x=>Math.round(b.x+b.width/2+(x-3)*scale*(side==='south'?1:-1)))
                seen[name+side]=await Promise.all(points.map(x=>sample(page,x,cy)))
                for(const [i,x] of points.entries()){
                    const expected=front&&(!back||side==='south')?'red stained glass':i===0?'water':'blue stained glass'
                    await mouse.click(x,cy)
                    await page.waitForFunction(s=>document.querySelector('.pick-label').innerText.toLowerCase().includes(s),expected,{timeout:1500})
                        .catch(async()=>assert.fail([name,side,x,cy,expected,await page.locator('.pick-label').innerText()].join(' ')))
                }
                await mouse.click(42,160)
                await page.locator('.pick-label').waitFor({state:'hidden'})
            }
            await button(page,'← Back').click()
            await button(page,'← Back').click()
            await ready(page)
            await button(page,'Library').click()
        }
        console.log('Both sides, water and stained glass RGB',seen)
        for(const side of ['south','north','above','below'])for(const i of [0,1]){
            const both=seen['both'+side][i]
            const one=seen[(side==='south'?'near':'far')+side][i]
            const difference=both.reduce((n,v,k)=>n+Math.abs(v-one[k]),0)
            assert.ok(difference>8,'lost rear surface at '+side+' '+i+' '+difference)
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
