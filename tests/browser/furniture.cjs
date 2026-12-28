const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,ready,game,serve,sample}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')
const {post,totals}=require('./counts.cjs')

test(async({dir,pageFor})=>{
    const folder=join(dir,'input')
    const row=[
        'blue_bed[facing=east,part=foot,occupied=false]','blue_bed[facing=east,part=head,occupied=false]',
        ...['floor','ceiling','single_wall','double_wall'].map(a=>'bell[attachment='+a+',facing=south,powered=false]'),
        ...Array(2).fill('decorated_pot[facing=north,cracked=false,waterlogged=false]'),
        'enchanting_table','lectern[facing=south,has_book=true,powered=false]','lectern[facing=south,has_book=false,powered=false]',
    ]
    const displays=[
        'oak_sign[rotation=0]','spruce_wall_sign[facing=south]','oak_hanging_sign[attached=true,rotation=0]',
        'oak_hanging_sign[attached=false,rotation=0]','oak_wall_hanging_sign[facing=south]',
        'red_banner[rotation=0]','white_wall_banner[facing=south]','conduit[waterlogged=false]',
        'campfire[lit=true,facing=south]','soul_campfire[lit=true,facing=south]','beacon',
    ]
    const others=[
        'spawner','trial_spawner[trial_spawner_state=active,ominous=false]','vault[ominous=false,vault_state=active,facing=south]',
        'suspicious_sand[dusted=1]','suspicious_gravel[dusted=2]','structure_block[mode=save]','end_portal',
        'end_gateway','chest[type=left,facing=east,waterlogged=false]','magenta_shulker_box[facing=up]','moving_piston[facing=south,type=normal]',
    ]
    const min=[0,0,0],max=[10,0,5]
    save(folder,{min,max,spawn:[5,1,2],block:(x,y,z)=>{
        if(y!==0)return
        if(z===5&&x===8)return 'chest[type=right,facing=east,waterlogged=false]'
        return ({0:row,2:displays,4:others})[z]?.[x]
    },blockEntities:[
        {x:7,y:0,z:0,id:'minecraft:decorated_pot',sherds:['minecraft:unknown_pottery_sherd','minecraft:archer_pottery_sherd','minecraft:blade_pottery_sherd','minecraft:heart_pottery_sherd'],item:{id:'minecraft:diamond',count:42}},
        {x:2,y:0,z:2,id:'minecraft:hanging_sign',front_text:{messages:['','{"text":"Town"}','',''],color:'black'}},
        {x:6,y:0,z:2,id:'minecraft:banner',patterns:[{pattern:'minecraft:cross',color:'red'}]},
    ]})
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const frames=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
        const snap=async name=>{if(process.env.QA)await page.screenshot({path:join(process.env.QA,name+'.png')})}
        await page.setViewportSize({width:1540,height:900})
        await button(page,'Open a world').click()
        await ready(page)
        const {mouse}=page
        const drag=async(dx,dy)=>{
            await mouse.move(525,445)
            await mouse.down()
            await mouse.move(525+dx,445+dy,{steps:5})
            await mouse.up()
            await frames()
        }
        for(const [z,name] of [[0,'furniture'],[2,'signs'],[4,'mechanisms']]){
            await outline(page,[0,0,z],[10,0,z===4?5:z])
            const [res]=await Promise.all([
                page.waitForResponse(r=>r.url().endsWith('/models')),
                button(page,'Continue').click().then(()=>game(page)),
            ])
            const canvas=page.locator('canvas[data-ready=true]')
            await canvas.waitFor()
            const bytes=await res.body()
            const [states,extras]=JSON.parse(bytes.subarray(4,4+bytes.readUInt32LE(0)))
            const report=await (await post(page,(await res).url().replace(/models$/,'materials'),null)).json()
            assert.equal(states.filter(s=>s.missing).length,z===4?1:0,name)
            assert.ok(extras.every(e=>!e.shape.missing))
            const box=await canvas.boundingBox()
            const cx=box.x+box.width/2,cy=box.y+box.height/2
            const px=i=>cx+(i-5)*112
            const pick=async (x,y,want)=>{
                await mouse.click(x,y)
                await frames()
                assert.equal(await page.locator('.pick-label').innerText(),want)
                await page.keyboard.press('Escape')
                await frames()
            }
            await button(page,'Preview').click()
            await drag(87,-60)
            await snap(name+'-front')
            if(z===0){
                const counts=totals(report)
                assert.deepEqual([counts.blue_bed,counts.bell,counts.decorated_pot,counts.lectern,counts.diamond],[1,4,2,2,undefined])
                assert.equal(extras.length,1)
                assert.equal(extras[0].shape.end-extras[0].shape.start,3)
                for(let i=2;i<=5;i++){
                    const [r,g,b]=await sample(page,px(i),cy)
                    assert.ok(r>155&&g>110&&b<130,[r,g,b].join())
                    await pick(px(i),cy,'Bell')
                }
                const clay=await sample(page,px(6),cy)
                const heart=await sample(page,px(7),cy)
                console.log('Clay and heart motif',clay,heart)
                assert.ok(heart[0]<clay[0]-12)
                for(const i of [6,7]){
                    for(const x of [-46,46])await pick(px(i)+x,cy+35,'Decorated Pot')
                    await pick(px(i),cy-74,'Decorated Pot')
                }
                await pick(px(8),cy-57,'Enchanting Table')
                await pick(px(9),cy-59,'Lectern')
                const rail=await sample(page,px(1)+40,cy+25)
                assert.ok(rail[0]>rail[2]&&rail[1]>40,rail.join())
            }
            if(z===2){
                assert.equal(extras.length,2)
                await pick(px(2),cy+12,'Oak Hanging Sign')
                await pick(px(4),cy-50,'Oak Wall Hanging Sign')
                await pick(px(6),cy,'White Wall Banner')
            }
            await drag(0,186)
            await snap(name+'-top')
            if(z===0){
                const pillow=await sample(page,px(1)+36,cy)
                const sheet=await sample(page,px(1)-36,cy)
                const book=await sample(page,px(9)+16,cy)
                const empty=await sample(page,px(10)+16,cy)
                console.log('Pillow, blanket, open book, bare lectern',pillow,sheet,book,empty)
                assert.ok(pillow.every(c=>c>180)&&sheet[2]>sheet[0]+45)
                assert.ok(book[0]>empty[0]+32&&book[2]>empty[2]+32)
            }
            if(z===4){
                for(const y of [-3,3])await pick(px(8)+49,cy+y,'Chest')
                await pick(px(10),cy-56,'Moving Piston')
            }
            await drag(-44,-110)
            await snap(name+'-above')
            if(z===0){
                await button(page,'Materials').click()
                await page.waitForFunction(()=>Array.from(document.querySelectorAll('.item-rows img')).filter(i=>i.naturalWidth===64).length===5)
                await snap('furniture-items')
                await button(page,'Materials').click()
            }
            await button(page,'← Back').click()
            await button(page,'← Back').click()
            await ready(page)
        }
        console.log('Special models, sherds, bed surfaces, four bell mounts, books and east-facing latch passed')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
