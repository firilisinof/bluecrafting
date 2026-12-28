const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {join}=require('node:path')
const {test,button,ready,game,serve}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const min=[0,0,0],max=[1,0,1]
    const order=['skull','archer','blade','heart']
    const tiles=JSON.parse(execFileSync('python3',['-c',`import base64,json,sys,zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
 print(json.dumps({name:base64.b64encode(archive.read("assets/minecraft/textures/entity/decorated_pot/"+name+"_pottery_pattern.png")).decode() for name in sys.argv[2:]}))`,process.env.BLUECRAFTING_JAR,...order]))
    save(folder,{min,max,spawn:[0,1,0],block:(x,y,z)=>{
        if(y===0&&x===z&&x<2)return 'decorated_pot[facing='+(x?'east':'north')+',cracked=false,waterlogged=false]'
    },blockEntities:[0,1].map(x=>({x,y:0,z:x,id:'minecraft:decorated_pot',sherds:order.map(id=>'minecraft:'+id+'_pottery_sherd')}))})
    // both pots sit on a diagonal so neither hides a face of the other
    // Java 1.21 renders the front toward the player at placement
    const cases=[
        ['south',87,-60,'heart','blade'],
        ['east',-174,0,'skull','blade'],
        ['north',-175,0,'archer','skull'],
        ['west',-174,0,'archer','heart'],
    ]
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        await button(page,'Open a world').click()
        await ready(page)
        await outline(page,min,max)
        await button(page,'Continue').click()
        await game(page)
        const box=await page.locator('canvas[data-ready=true]').boundingBox()
        await button(page,'Preview').click()
        const {mouse}=page
        for(const [side,dx,dy,left,right] of cases){
            await mouse.move(525,445)
            await mouse.down()
            await mouse.move(525+dx,445+dy,{steps:5})
            await mouse.up()
            await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
            if(process.env.QA)await page.screenshot({path:join(process.env.QA,'pots-from-'+side+'.png')})
            const image=await page.screenshot({clip:{x:box.x+box.width/2-112,y:box.y+box.height/2-56,width:224,height:112}})
            const errors=await page.evaluate(async({data,tiles,shade,expected})=>{
                async function pixels(bytes) {
                    const image=await createImageBitmap(new Blob([bytes],{type:'image/png'}))
                    const g=new OffscreenCanvas(image.width,image.height).getContext('2d')
                    g.drawImage(image,0,0)
                    return g.getImageData(0,0,image.width,image.height).data
                }
                const actual=await pixels(new Uint8Array(data))
                return Promise.all(expected.map(async(name,i)=>{
                    const target=await pixels(Uint8Array.from(atob(tiles[name]),c=>c.charCodeAt(0)))
                    let changed=0
                    // one point per source pixel, omitting the transparent side margins
                    for(let y=0;y<16;y++)for(let x=1;x<15;x++){
                        for(let c=0;c<3;c++){
                            const a=actual[4*((y*7+3)*224+i*112+x*7+3)+c]
                            const b=target[4*(y*16+x)+c]*shade
                            if(Math.abs(a-b)>2){changed++;break}
                        }
                    }
                    return changed
                }))
            },{data:Array.from(image),tiles,shade:['south','north'].includes(side)?.86:.72,expected:[left,right]})
            console.log('Pots from',side,left,right,'mismatches out of 224 per side',errors)
            assert.deepEqual(errors,[0,0])
        }
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
