const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {harbor,preview,layer}=require('./harbor.cjs')
const {frames}=require('./saves.cjs')

// turn just far enough for each outer line to cross pixel boundaries
async function checkInk(page,density){
    await preview(page)
    await button(page,'Layers').click()
    await layer(page,4)
    const b=await page.locator('canvas').boundingBox()
    const scale=(b.height-164)/(6*Math.cos(.54)+Math.sin(.54)*13*Math.SQRT1_2)
    const x=b.x+b.width/2,y=b.y+b.height/2
    const {mouse}=page
    await mouse.move(525,445)
    await mouse.down()
    await mouse.move(612,585,{steps:10})
    await mouse.up()
    await button(page,'Measure').click()
    const readout=page.locator('.measurement')
    for(const side of [-1,1]){
        await mouse.click(x+3*side*scale,y-1.5*scale)
        await readout.filter({hasText:side<0?'Pick the second block':'7 blocks'}).waitFor()
    }
    await frames(page)
    const image=await page.screenshot()
    const misses=await page.evaluate(async({data,x,y,scale,d})=>{
        const bitmap=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
        const g=new OffscreenCanvas(bitmap.width,bitmap.height).getContext('2d')
        g.drawImage(bitmap,0,0)
        const {width,height}=bitmap
        const pixels=g.getImageData(0,0,width,height).data
        const red=(u,v)=>pixels[(Math.floor(u+x*d)+Math.floor(v+y*d)*width)*4]
        const block=scale*d
        // the brightest paper has red 34. even a half-covered grid line clears 50
        const border=(vertical,offset,span)=>{
            let count=0
            for(let i=-Math.floor(span*block);i<=span*block;i++){
                if(!vertical&&offset<0&&Math.abs(i)<128*d)continue // measurement label
                let brightest=0
                for(let k=-3*d;k<=3*d;k++){
                    const at=offset*block+k
                    brightest=Math.max(brightest,vertical?red(at,i):red(i,at))
                }
                if(brightest<50)count++
            }
            return count
        }
        // between the outlined end blocks the stroke needs light ink with dark ink on both sides
        let measure=0
        for(let i=-Math.floor(2.4*block);i<=2.4*block;i++){
            const strip=Array.from({length:8*d+1},(_,k)=>red(i,-1.5*block+k-4*d))
            const peak=strip.indexOf(Math.max(...strip))
            if(strip[peak]<200||Math.min(...strip.slice(0,peak))>88||Math.min(...strip.slice(peak+1))>88)measure++
        }
        // the 7 × 6 footprint has two blocks of margin on each side
        return {left:border(true,-5.5,4.9),right:border(true,5.5,4.9),
            top:border(false,-5,5.4),bottom:border(false,5,5.4),measure}
    },{data:Array.from(image),x,y,scale,d:density})
    console.log(density+'x grid and measurement gaps',misses)
    assert.deepEqual(misses,{left:0,right:0,top:0,bottom:0,measure:0})
    await page.close()
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    harbor(folder)
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        for(const density of [1,2])await checkInk(await pageFor(null,density,{width:1280,height:840}),density)
    })
}).catch(error=>{console.error(error);process.exitCode=1})
