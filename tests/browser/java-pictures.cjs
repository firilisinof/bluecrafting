// inspect the actual item rows for every local display-context selector
const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline,byte}=require('./fixture.cjs')

const {BLUECRAFTING_JAR:jar,QA}=process.env
assert.ok(jar,'Set BLUECRAFTING_JAR to a matching local client')
const {release,version,items}=JSON.parse(execFileSync('python3',['-c',`import json,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
 data=json.loads(archive.read("version.json"))
 items=set("clock compass recovery_compass spyglass trident shield turtle_helmet leather_chestplate chest red_bed creeper_head white_banner".split())
 prefix="assets/minecraft/items/"
 for name in archive.namelist():
  if name.startswith(prefix) and name.endswith(".json") and b'display_context' in archive.read(name):
   items.add(name[len(prefix):-5])
 print(json.dumps({"release":data["id"],"version":data["world_version"],"items":sorted(items)}))`,jar]))
const entities=items.map((id,i)=>{
    const x=i%10,z=Math.floor(i/10)
    return {id:'minecraft:item_frame',Pos:[x+.5,1.5,z+.03125],TileX:x,TileY:1,TileZ:z,
        Facing:byte(3),Item:{id:'minecraft:'+id,count:1}}
})

test(async({dir,pageFor})=>{
    const folder=join(dir,'display')
    const min=[0,0,0],max=[9,2,Math.ceil(items.length/10)]
    save(folder,{version,release,min,max,spawn:[4,1,1],block:(_x,y)=>y===0?'stone':undefined,entities})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        const [models]=await Promise.all([page.waitForResponse('**/models'),game(page)])
        const bytes=await models.body()
        const [states,extras]=JSON.parse(bytes.subarray(4,4+bytes.readUInt32LE(0)))
        assert.equal(extras.length,items.length)
        assert.ok(states.every(s=>!s.missing))
        assert.ok(extras.every(e=>!e.shape.missing&&e.shape.end-e.shape.start>30))
        await page.locator('canvas[data-ready=true]').waitFor()
        await button(page,'Preview').click()
        const [response]=await Promise.all([page.waitForResponse('**/materials'),button(page,'Materials').click()])
        const rows=(await response.json()).items
        assert.deepEqual(rows.map(row=>row.id).sort(),[...items,'item_frame','stone'].sort())
        await page.waitForFunction(count=>{
            const images=Array.from(document.querySelectorAll('.item-rows img'))
            return images.length===count&&images.every(img=>img.naturalWidth===64)
        },rows.length)
        const blank=await page.locator('.item-rows img').evaluateAll(images=>images.filter(img=>{
            const ctx=new OffscreenCanvas(30,30).getContext('2d')
            ctx.imageSmoothingEnabled=false
            ctx.drawImage(img,0,0,30,30)
            return !ctx.getImageData(0,0,30,30).data.some((v,i)=>i%4===3&&v>100)
        }).map(img=>img.parentElement.innerText))
        assert.deepEqual(blank,[])
        const brown=await page.locator('.item-rows li').filter({hasText:'Leather Tunic'}).locator('img').evaluate(img=>{
            const ctx=new OffscreenCanvas(30,30).getContext('2d')
            ctx.imageSmoothingEnabled=false
            ctx.drawImage(img,0,0,30,30)
            const pixels=ctx.getImageData(0,0,30,30).data
            let count=0
            for(let i=0;i<pixels.length;i+=4){
                if(pixels[i+3]>170&&pixels[i]>pixels[i+1]+10&&pixels[i+1]>pixels[i+2]+6)count++
            }
            return count
        })
        assert.ok(brown>20,`Expected a leather tint, found ${brown} brown pixels`)
        if(QA){
            await page.locator('.item-rows').evaluate(list=>{
                const sheet=list.cloneNode(true)
                sheet.id='pictures'
                sheet.style.cssText='position:fixed;inset:0 auto auto 0;background:var(--paper-deep);padding:16px;grid-template-columns:repeat(3,280px);column-gap:24px;z-index:10'
                document.body.appendChild(sheet)
                return Promise.all([...sheet.querySelectorAll('img')].map(img=>img.decode()))
            })
            await page.locator('#pictures').screenshot({path:join(QA,'pictures-'+release+'.png')})
        }
        console.log('Java',release,'verified inventory and frames for',items.join(', '))
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
