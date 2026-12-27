const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const frames=page=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
// sample the composed canvas and paper after presentation, independently of the pick buffer
async function sample(page,x,y){
    const data=await page.screenshot({clip:{x:x-6,y:y-6,width:12,height:12}})
    return page.evaluate(async bytes=>{
        const image=await createImageBitmap(new Blob([new Uint8Array(bytes)],{type:'image/png'}))
        const g=new OffscreenCanvas(12,12).getContext('2d')
        g.drawImage(image,0,0)
        const sum=[0,0,0,0]
        g.getImageData(0,0,12,12).data.forEach((v,i)=>sum[i%4]+=v)
        return sum.slice(0,3).map(n=>Math.round(n/144))
    },Array.from(data))
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[6,3,6]
    await serve({BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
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
            const cy=Math.round(b.y+b.height/2+scale*.48)
            for(const [side,dx,dy] of [['south',87,-60],['north',349,0]]){
                await mouse.move(525,445)
                await mouse.down()
                await mouse.move(525+dx,445+dy,{steps:6})
                await mouse.up()
                await frames(page)
                const points=[1,4].map(x=>Math.round(b.x+b.width/2+(x-3)*scale*(side==='south'?1:-1)))
                seen[name+side]=await Promise.all(points.map(x=>sample(page,x,cy)))
                for(const [i,x] of points.entries()){
                    const expected=front&&(!back||side==='south')?'red stained glass':i===0?'water':'blue stained glass'
                    await mouse.click(x,cy)
                    await page.waitForFunction(s=>document.querySelector('.pick-label').innerText.toLowerCase().includes(s),expected,{timeout:2000})
                }
                await mouse.click(42,160)
                await page.locator('.pick-label').waitFor({state:'hidden'})
            }
            await button(page,'← Back').click()
            await ready(page)
            await button(page,'← Library').click()
        }
        console.log('Both sides, water and stained glass RGB',seen)
        for(const side of ['south','north'])for(const i of [0,1]){
            const both=seen['both'+side][i]
            const one=seen[(side==='south'?'near':'far')+side][i]
            const difference=both.reduce((n,v,k)=>n+Math.abs(v-one[k]),0)
            assert.ok(difference>8,'lost rear surface at '+side+' '+i+' '+difference)
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
