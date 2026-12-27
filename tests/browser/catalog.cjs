const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const blocks=JSON.parse(execFileSync('python3',['-c',`import json,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
 prefix="assets/minecraft/blockstates/"
 print(json.dumps(sorted(n[len(prefix):-5] for n in archive.namelist() if n.startswith(prefix) and n.endswith(".json"))))`,process.env.BLUEPRINTS_JAR]))
    assert.equal(blocks.length,1062)
    const min=[0,0,0],max=[35,0,29]
    save(folder,{min,max,spawn:[16,1,16],block:(x,y,z)=>!y&&x>=0&&x<36?blocks[z*36+x]:undefined})
    await serve({BLUEPRINTS_WORLD:folder,BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        await game(page)
        await page.locator('canvas[data-ready=true]').waitFor()
        await button(page,'Preview').click()
        await button(page,'Materials').click()
        await page.waitForFunction(()=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===899&&images.every(img=>img.naturalWidth===64)
        })
        const missing=await page.locator('.item-rows img').evaluateAll(pics=>{
            const g=new OffscreenCanvas(64,64).getContext('2d',{willReadFrequently:true})
            const missing=[]
            for(const pic of pics) {
                g.clearRect(0,0,64,64)
                g.drawImage(pic,0,0)
                const raw=new Uint32Array(g.getImageData(0,0,64,64).data.buffer)
                if(raw.filter(n=>n).length<8)missing.push(pic.parentElement.innerText)
            }
            return missing
        })
        assert.deepEqual(missing,[])
        console.log('All 899 placeable item pictures from the 1.21 block ID audit have visible pixels')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
