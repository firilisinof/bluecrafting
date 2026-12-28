const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {shot,frames}=require('./saves.cjs')
const {enter,ready3d}=require('./terrain.cjs')

// a long gatehouse with stone towers, course lines and arched bays
const min=[-60,-4,-27],max=[60,64,27]
function gatehouse(folder){
    save(folder,{min,max,name:'West Gate',block:(x,y,z)=>{
        if(y<0)return 'stone'
        const a=Math.abs(x),b=Math.abs(z)
        const r=Math.max(Math.abs(a-45),b)
        const stone=(x*31+y*11+z*13)%7?'stone':'andesite'
        if(r<=11){
            if(y>=36){
                const w=11-Math.floor((y-36)/2)
                if(w>=0&&r===w)return 'deepslate_tiles'
                if(w<0&&!r&&y<62)return 'stone_bricks'
                return
            }
            if(r>9||y%11===1){
                if([1,12,23,34,35].includes(y))return 'stone_bricks'
                if(r===11&&Math.min(Math.abs(a-45),b)<9)return
                if(r===10&&y%11>=5&&y%11<=9&&(b%5===0||(a-45)%5===0))return 'black_stained_glass'
                return stone
            }
            return
        }
        if(a>35||b>9)return
        if(y>=20&&y<=29&&b===29-y)return 'deepslate_tiles'
        if(y>19||b<7)return
        const local=(x+55)%10-5
        if(y===19||y===12)return 'stone_bricks'
        if(y>13&&y<18&&local===0)return 'black_stained_glass'
        if(y<=7&&Math.abs(local)<4||y<12&&local**2+(y-7)**2<16)return
        return stone
    }})
}

async function gold(page){
    const data=await page.screenshot({clip:{x:150,y:155,width:980,height:590}})
    return page.evaluate(async data=>{
        const pic=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
        const g=new OffscreenCanvas(pic.width,pic.height).getContext('2d')
        g.drawImage(pic,0,0)
        const pixels=g.getImageData(0,0,pic.width,pic.height).data
        let n=0
        for(let i=0;i<pixels.length;i+=4)
            if(pixels[i]>215&&pixels[i+1]>180&&pixels[i+2]<160)n++
        return n
    },Array.from(data))
}

module.exports={gatehouse,min,max}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    gatehouse(folder)
    await serve({BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const result=page.waitForResponse(r=>r.url().endsWith('/terrain/1/result'))
        await enter(page,min,max)
        await ready3d(page)
        await frames(page)
        const uncertain=(await (await result).body()).filter(n=>n===3).length
        assert.ok(uncertain>1000)
        const far=await gold(page)
        await shot(page,'distant-marks')
        await page.mouse.move(453,445)
        for(let i=0;i<2;i++){
            const event=page.evaluate(()=>new Promise(resolve=>document.querySelector('canvas').addEventListener('wheel',()=>resolve(true),{once:true})))
            await page.mouse.wheel(0,-325)
            await event
            await frames(page)
        }
        const near=await gold(page)
        await shot(page,'close-marks')
        console.log('Uncertain positions',uncertain,'gold pixels at fit',far,'close',near)
        assert.equal(far,0)
        assert.ok(near>1000)
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
