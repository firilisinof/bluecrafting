// labels chosen on raw sections of the private academy, independent of suggestions
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {test,button,serve}=require('./runtime.cjs')
const {enter,preview}=require('./terrain.cjs')
const {section}=require('./sections.cjs')
const {frames}=require('./saves.cjs')

const min=[577,70,1094],max=[761,319,1299]
const key=(x,y,z)=>x-min[0]+185*(z-min[2]+206*(y-min[1]))

// index the original clipped sections without using the renderer or the Rust field reader
function index(data){
    const header=data.readUInt32LE(0)
    const {bounds,palette}=JSON.parse(data.subarray(4,4+header))
    assert.deepEqual(bounds,{min,max})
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
        return palette[slot].Name.slice(10)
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
    assert.ok(errors.length<=22)
    let extra=0
    for(let z=1186;z<=1227;z++)for(let y=136;y<=180;y++){
        if(['air','cave_air','void_air'].includes(at(704,y,z)))continue
        assert.notEqual(bytes[key(704,y,z)]&3,2)
        extra++
    }
    assert.equal(extra,280)
    return errors
}

// second slice, labeled only after freezing the detector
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
    assert.ok(missed<=3&&errors.length-missed<=36)
    return errors
}

module.exports={min,max,index,key,audit,holdout}

if(require.main===module)test(async({dir,pageFor})=>{
    await serve({BLUEPRINTS_DATA_DIR:join(dir,'db')},async()=>{
        const page=await pageFor()
        const data=page.waitForResponse(r=>r.url().endsWith('/data'))
        let start=0
        page.on('request',r=>{if(r.method()==='POST'&&r.url().endsWith('/terrain/1'))start=performance.now()})
        const result=page.waitForResponse(r=>r.url().endsWith('/terrain/1/result'))
        const crop=await enter(page,min,max)
        await result
        const elapsed=performance.now()-start
        await page.locator('canvas[data-ready=true]').waitFor()
        await frames(page)
        console.log('Detection to response / displayed ms',Math.round(elapsed),Math.round(performance.now()-start))
        const at=index(await (await data).body())
        const initial=await preview(page,crop)
        const errors=[...audit(at,initial.bytes),...holdout(at,initial.bytes)]
        await section(page,'X',704)
        await button(page,'Terrain').click()
        await frames(page)
        assert.deepEqual(await preview(page,crop),initial)
        await page.close()
        console.log('5,831 hand labels and 280 tower cells,',errors.length,'corrections needed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
