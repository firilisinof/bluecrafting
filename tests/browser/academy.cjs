// labels chosen on raw sections of the private academy, independent of suggestions
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {enter,preview,rerun}=require('./terrain.cjs')
const {section}=require('./sections.cjs')
const {frames,store}=require('./saves.cjs')
const {box}=require('./box.cjs')
const {check,apply}=require('./wand.cjs')
const {count}=require('./brush.cjs')
const {edit}=require('./restore.cjs')

const min=[577,70,1094],max=[761,319,1299]
const key=(x,y,z)=>x-min[0]+185*(z-min[2]+206*(y-min[1]))

// index the original clipped sections without using the renderer or the Rust field reader
function index(data,states=false,expected={min,max}){
    const header=data.readUInt32LE(0)
    const {bounds,palette}=JSON.parse(data.subarray(4,4+header))
    assert.deepEqual(bounds,expected)
    const {min,max}=bounds
    const parts=new Map()
    let p=4+header
    for(let b=min[1]>>4;b<=max[1]>>4;b++){
        for(let c=min[2]>>4;c<=max[2]>>4;c++){
            for(let a=min[0]>>4;a<=max[0]>>4;a++){
                const len=data.readUInt16LE(p)
                const x=Math.max(a*16,min[0]),y=Math.max(b*16,min[1]),z=Math.max(c*16,min[2])
                const w=Math.min(a*16+15,max[0])-x+1,d=Math.min(c*16+15,max[2])-z+1
                parts.set([a,b,c].join(),{len,p:p+2,x,y,z,w,d})
                p+=2+len*2
            }
        }
    }
    assert.equal(p,data.length)
    return (x,y,z)=>{
        const s=parts.get([x>>4,y>>4,z>>4].join())
        const n=x-s.x+s.w*(z-s.z+s.d*(y-s.y))
        const slot=data.readUInt16LE(s.p+(s.len===1?0:n*2))
        return states?palette[slot]:palette[slot].Name.slice(10)
    }
}

function audit(at,bytes){
    const errors=[]
    const compare=(name,keep,x0,x1,y0,y1,skip)=>{
        let total=0,bad=0
        for(let y=y0;y<=y1;y++){
            for(let x=x0;x<=x1;x++){
                const id=at(x,y,1199)
                if(['air','cave_air','void_air',skip].includes(id))continue
                total++
                const k=key(x,y,1199)
                const value=bytes[k]
                const included=(value&16)!==0||((value&12)===0&&(value&3)!==2)
                if(included!==keep){
                    bad++
                    errors.push({x,y,z:1199,k,id,keep})
                }
            }
        }
        console.log(name,keep?'missed':'retained',bad,'of',total)
        return total
    }
    const land=compare('Cave',false,607,615,90,127)
        +compare('Hill',false,622,654,100,144,'torch')
        +compare('Cliff',false,691,714,102,133)
    const built=compare('Tower',true,689,718,136,170)
        +compare('Wall',true,679,679,134,176)
        +compare('Pillars',true,724,736,100,178,'birch_leaves')
        +compare('Pilaster',true,717,718,120,135)
        +compare('Foundation',true,690,691,134,135)
        +compare('Foundation step',true,698,698,134,135)
        +compare('Path',true,680,689,134,135)
    assert.equal(built,616)
    assert.equal(land,2401)
    assert.equal(errors.filter(e=>e.keep).length,0)
    assert.ok(errors.length<=6)
    let extra=0
    for(let z=1186;z<=1227;z++)for(let y=136;y<=180;y++){
        if(['air','cave_air','void_air'].includes(at(704,y,z)))continue
        assert.notEqual(bytes[key(704,y,z)]&3,2)
        extra++
    }
    assert.equal(extra,280)
    return errors
}

// second slice, first scored after freezing the 1.0 detector
function holdout(at,bytes){
    const errors=[]
    const totals=[0,0]
    const score=(x,y,keep)=>{
        const id=at(x,y,1250)
        if(['air','cave_air','void_air'].includes(id))return
        totals[Number(keep)]++
        const k=key(x,y,1250)
        const included=!!(bytes[k]&16)||(!(bytes[k]&12)&&(bytes[k]&3)!==2)
        if(included!==keep)errors.push({x,y,z:1250,k,id,keep})
    }
    for(let x=585;x<=610;x++)for(let y=96;y<=118;y++)score(x,y,true)
    for(let x=617;x<=652;x++)for(let y=169;y<=193;y++)score(x,y,true)
    for(let x=618;x<=662;x++)for(let y=90;y<=122;y++)score(x,y,false)
    // first X of each step along the paved edge, separate the soil below it
    const edge=[660,650,649,638,623]
    for(let x=623;x<=679;x++)for(let y=123;y<=134;y++){
        score(x,y,y>=130&&x>=edge[y-130]&&at(x,y,1250)!=='dirt')
    }
    const missed=errors.filter(e=>e.keep).length
    assert.deepEqual(totals,[1967,847])
    console.log('Holdout missed',missed,'of',totals[1],'retained',errors.length-missed,'of',totals[0])
    assert.equal(errors.length,0)
    return errors
}

async function drag(page,x,y,dx,dy,button='left'){
    await page.mouse.move(x,y)
    await page.mouse.down({button})
    await page.mouse.move(x+dx,y+dy,{steps:6})
    await page.mouse.up({button})
    await frames(page)
}

// align to a known block with the same Fit, orbit, pan and wheel gestures as a player
async function focus(page,point,{rx=87,ry=-60,zoom=3}={}){
    const options=button(page,'View options')
    if(!await button(page,'Fit').isVisible())await options.click()
    await button(page,'Fit').click()
    if(await options.getAttribute('aria-expanded')==='true')await options.click()
    await frames(page)
    const b=await page.locator('canvas').boundingBox()
    const cx=b.x+b.width/2,cy=b.y+b.height/2
    const width=391*Math.SQRT1_2
    const scale=Math.min((b.width-100)/width,(b.height-164)/(250*Math.cos(.54)+width*Math.sin(.54)))
    await drag(page,cx,cy,rx,ry)
    const yaw=Math.PI/4-rx*.009,pitch=Math.min(1.568,.54+ry*.009)
    const project=(x,y,z)=>{
        const a=x-669,h=y-194.5,c=z-1196.5
        return [scale*(a*Math.cos(yaw)-c*Math.sin(yaw)),
            scale*((a*Math.sin(yaw)+c*Math.cos(yaw))*Math.sin(pitch)-h*Math.cos(pitch))]
    }
    const [dx,dy]=project(...point).map(n=>-Math.round(n))
    await page.keyboard.down('Shift')
    await drag(page,cx,cy,dx,dy)
    await page.keyboard.up('Shift')
    await page.mouse.move(cx,cy)
    for(let i=0;i<zoom;i++){
        await page.mouse.wheel(0,-360)
        await frames(page)
    }
    return (x,y,z)=>{
        const [u,v]=project(x,y,z)
        return [cx+(dx+u)*Math.exp(.9*zoom),cy+(dy+v)*Math.exp(.9*zoom)]
    }
}

module.exports={min,max,index,key,audit,holdout,drag,focus}

async function correction(page,initial,errors){
    const lower=Buffer.from(initial.bytes)
    const groups=[]
    for(const {x,y,z,keep,k} of errors.sort((a,b)=>a.k-b.k)){
        const line=groups.at(-1)
        if(line&&line.keep===keep&&line.end[0]+1===x&&line.end[1]===y&&line.end[2]===z){
            line.end[0]=x
        }else{
            groups.push({start:[x,y,z],end:[x,y,z],keep})
        }
        lower[k]|=keep?16:8
    }
    let add=false
    const start=performance.now()
    for(const line of groups){
        if(add!==line.keep){
            add=line.keep
            await button(page,add?'Add':'Remove').click()
        }
        await box(page,line.start,line.end)
        await check(page,1+line.end[0]-line.start[0])
        await apply(page)
    }
    console.log(errors.length,'corrections in',groups.length,'groups ms',Math.round(performance.now()-start))
    return lower
}

if(require.main===module)test(async({dir,pageFor})=>{
    const db=join(dir,'db')
    let saved,raw,corrected
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        let start=0
        page.on('request',r=>{if(r.method()==='POST'&&r.url().endsWith('/terrain/1'))start=performance.now()})
        const [crop,data]=await Promise.all([
            enter(page,min,max),
            page.waitForResponse(r=>r.url().endsWith('/data')),
            page.waitForResponse(r=>r.url().endsWith('/terrain/1/result')),
        ])
        const elapsed=performance.now()-start
        await page.locator('canvas[data-ready=true]').waitFor()
        await frames(page)
        console.log('Detection to response / displayed ms',Math.round(elapsed),Math.round(performance.now()-start))
        raw=await data.body()
        const at=index(raw)
        const initial=await preview(page,crop)
        assert.equal(initial.bytes.filter(n=>n===3).length,60787)
        assert.equal(await count(page),282282)
        const errors=[...audit(at,initial.bytes),...holdout(at,initial.bytes)]
        await section(page,'X',704)
        await button(page,'Terrain').click()
        await frames(page)
        assert.deepEqual(await preview(page,crop),initial)
        console.log('5,831 hand labels and 280 tower cells,',errors.length,'corrections needed')
        await section(page,'')
        const before=await count(page)
        await button(page,'Box').click()
        await box(page,min,max)
        const label=await page.locator('.target-panel:visible span').innerText()
        assert.match(label,/^Remove 1,711,46[0-9] blocks$/)
        const entire=Number(label.split(' ')[1].replaceAll(',',''))
        assert.ok(entire>=1711461)
        const timed=async(name,n)=>{
            const t=performance.now()
            await button(page,name).click()
            await frames(page)
            assert.equal(await count(page),n)
            return Math.round(performance.now()-t)
        }
        const remove=await timed('Apply',0)
        assert.ok(await button(page,'Save').isDisabled())
        const bytes=Number(await page.locator('.edit-tools').getAttribute('data-history-bytes'))
        assert.ok(bytes>0&&bytes<5*1024*1024)
        const undo=await timed('Undo',before)
        const redo=await timed('Redo',0)
        await timed('Undo',before)
        assert.deepEqual(await preview(page,crop),initial)
        console.log('Included',before,'whole crop',entire,'history bytes',bytes,'Remove, Undo, Redo ms',remove,undo,redo)

        const expected=await correction(page,initial,errors)
        corrected=await preview(page,crop)
        assert.ok(corrected.bytes.equals(expected),'unexpected edits outside the hand labels')
        assert.deepEqual(audit(at,corrected.bytes),[])
        assert.deepEqual(holdout(at,corrected.bytes),[])
        assert.equal(await count(page),before+errors.reduce((n,e)=>n+(e.keep?1:-1),0))
        await rerun(page)
        assert.deepEqual(await preview(page,crop),corrected)
        saved=await store(page)
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:join(dir,'gone'),BLUECRAFTING_JAR:join(dir,'gone')},async()=>{
        const page=await pageFor()
        const crop=await edit(page,saved.name)
        const bytes=await (await page.request.get(crop+'/data')).body()
        assert.ok(bytes.equals(raw))
        const reopened=await preview(page,crop)
        assert.ok(reopened.bytes.equals(corrected.bytes))
        assert.deepEqual(reopened.totals,corrected.totals)
        const at=index(bytes)
        assert.deepEqual(audit(at,reopened.bytes),[])
        assert.deepEqual(holdout(at,reopened.bytes),[])
        console.log('Offline saved academy matched',reopened.bytes.length,'decisions and',Object.keys(reopened.totals).length,'material totals with both sections corrected')
        await page.close()
    })
}).catch(error=>{console.error(error);process.exitCode=1})
