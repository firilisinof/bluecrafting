const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {save}=require('./fixture.cjs')
const {shot,store,frames,front}=require('./saves.cjs')
const {enter,preview,ready3d}=require('./terrain.cjs')
const {pictures}=require('./library.cjs')

const coord=page=>page.getByLabel('Section coordinate')
const slider=page=>page.getByLabel('Section position')
async function section(page,axis,value,keep=false){
    const select=page.getByLabel('Cross section')
    if(!await select.isVisible())await button(page,'View options').click()
    await select.selectOption(axis)
    if(typeof value==='number')await setPosition(page,value)
    if(!keep)await button(page,'View options').click()
    await frames(page)
}
async function setPosition(page,n){
    await coord(page).fill(String(n))
    await coord(page).press('Enter')
    await frames(page)
}

module.exports={section,coord,setPosition,slider}

if(require.main===module)test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[-3,-1,-1],max=[3,1,2]
    save(folder,{min,max,name:'Quarry',block:(x,y,z)=>{
        if(x< -3||x>3||z< -1||z>2)return
        if(y===0)return x<0?'calcite':'deepslate[axis=y]'
        if(x===0&&z===0&&Math.abs(y)===1)return 'stone_bricks'
    }})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await page.setViewportSize({width:1440,height:900})
        const crop=await enter(page,min,max)
        await ready3d(page)
        const baseline=await preview(page,crop)
        assert.deepEqual(baseline.totals,{calcite:12,deepslate:16,stone_bricks:2})
        const click=await front(page)
        const label=page.locator('.pick-label')
        await click(-1)
        await label.filter({hasText:/Calcite · X -1 · Y 0 · Z 2 · Uncertain/i}).waitFor({timeout:3000})
        await button(page,'Remove').click()
        await click(-2)
        await click(2)
        await page.keyboard.press('Escape')
        await button(page,'Terrain').click()
        await frames(page)
        await shot(page,'edge-and-face-marks')
        const b=await page.locator('canvas').boundingBox()
        const scale=Math.min(112,(b.height-164)/(3*Math.cos(.54)+11*Math.SQRT1_2*Math.sin(.54)))
        async function marks(x){
            const data=await page.screenshot({clip:{x:Math.round(b.width/2+x*scale)-50,y:b.y+b.height/2-40,width:100,height:80}})
            return page.evaluate(async data=>{
                const pic=await createImageBitmap(new Blob([new Uint8Array(data)],{type:'image/png'}))
                const g=new OffscreenCanvas(100,80).getContext('2d')
                g.drawImage(pic,0,0)
                const pixels=g.getImageData(0,0,100,80).data
                let gold=0,center=0,red=0
                for(let i=0;i<pixels.length;i+=4){
                    const [r,g,b]=pixels.subarray(i,i+3)
                    const middle=(i/4%100)>18&&(i/4%100)<82
                    if(r>215&&g>180&&b<160){gold++;if(middle)center++}
                    if(r>220&&g<155&&b<130&&middle)red++
                }
                return {gold,center,red}
            },Array.from(data))
        }
        for(const x of [-1,1]){
            const uncertain=await marks(x)
            const removed=await marks(x*2)
            console.log(x<0?'Light':'Dark',{uncertain,removed})
            assert.ok(uncertain.gold>=40&&!uncertain.center&&!uncertain.red)
            assert.ok(removed.red>=250&&!removed.gold)
        }
        await click(2)
        await label.filter({hasText:/Deepslate · X 2 · Y 0 · Z 2 · Excluded/i}).waitFor({timeout:3000})
        const adjusted=await preview(page,crop)
        assert.deepEqual(adjusted.totals,{calcite:11,deepslate:15,stone_bricks:2})
        await section(page,'Z',0,true)
        await shot(page,'section-options')
        await click(0)
        await label.filter({hasText:/Deepslate · X 0 · Y 0 · Z 0 · Uncertain/i}).waitFor({timeout:3000})
        await shot(page,'section-z')
        const step=slider(page)
        await step.press('ArrowLeft')
        assert.equal(await coord(page).inputValue(),'-1')
        await frames(page)
        assert.ok(!await label.isVisible())
        await click(0)
        await label.filter({hasText:/Z -1/i}).waitFor({timeout:3000})
        await setPosition(page,48)
        assert.equal(await coord(page).inputValue(),'2')
        assert.equal(await step.inputValue(),'2')
        assert.deepEqual(await preview(page,crop),adjusted)
        assert.equal(await coord(page).inputValue(),'2')
        await button(page,'Fit').click()
        await section(page,'X',0)
        await shot(page,'section-x')
        await page.mouse.click(720,450)
        await frames(page)
        await label.filter({hasText:/X 0/i}).waitFor({timeout:3000})
        await setPosition(page,-3)
        assert.equal(await step.inputValue(),'-3')
        assert.deepEqual(await preview(page,crop),adjusted)
        await section(page,'Y',0,true)
        await shot(page,'section-y')
        await button(page,'Show below').click()
        await frames(page)
        await shot(page,'section-context')
        await page.setViewportSize({width:820,height:610})
        await frames(page)
        await shot(page,'section-small')
        await button(page,'View options').click()
        await button(page,'Terrain').click()
        assert.deepEqual(await preview(page,crop),adjusted)
        await button(page,'Close section').click()
        await button(page,'Terrain').click()
        await section(page,'Y',1)
        const saved=await store(page)
        assert.deepEqual(saved.size,[7,3,4])
        assert.ok(!await coord(page).isVisible())
        await button(page,'View options').click()
        assert.ok(!await page.getByLabel('Cross section').isVisible())
        await button(page,'View options').click()
        await frames(page)
        await shot(page,'marks-hidden-guide')
        await button(page,'Library').click()
        await pictures(page,1)
        const colors=await page.locator('.thumbnail img').evaluate(img=>{
            const g=new OffscreenCanvas(512,320).getContext('2d')
            g.drawImage(img,0,0)
            const pixels=g.getImageData(0,0,512,320).data
            let colored=0
            for(let i=0;i<pixels.length;i+=4)if(pixels[i]-pixels[i+2]>70)colored++
            return colored
        })
        assert.equal(colors,0)
        await shot(page,'marks-hidden-card')
        await page.close()
        console.log('Both patterns, XYZ cuts, picks through hidden blocks, totals, preview, thumbnail and section coordinate limits passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
