// small, independent Java saves for exercising the running application
const {mkdirSync,writeFileSync}=require('node:fs')
const {join}=require('node:path')
const {gzipSync,deflateSync}=require('node:zlib')
const {button,ready}=require('./runtime.cjs')

const bin = Buffer.concat
const int=n=>{const b=Buffer.alloc(4);b.writeInt32BE(n);return b}
const text=s=>{const b=Buffer.from(s);return bin([Buffer.from([b.length>>8,b.length&255]),b])}
const byte=n=>({tag:1,b:Buffer.from([n])})
const intArray=nums=>({tag:11,b:bin([int(nums.length),...nums.map(int)])})
const double=n=>{const b=Buffer.alloc(8);b.writeDoubleBE(n);return {tag:6,b}}
const float=n=>{const b=Buffer.alloc(4);b.writeFloatBE(n);return {tag:5,b}}
const longArray=words=>{
    const data=Buffer.alloc(words.length*8)
    words.forEach((v,i)=>data.writeBigUInt64BE(v,8*i))
    return {tag:12,b:bin([int(words.length),data])}
}
function value(v){
    if(v.tag&&v.b)return v
    if(Number.isInteger(v))return {tag:3,b:int(v)}
    if(typeof v==='string')return {tag:8,b:text(v)}
    if(Array.isArray(v)){
        const list=v.map(value)
        return {tag:9,b:bin([Buffer.from([list[0]?.tag||10]),int(list.length),...list.map(i=>i.b)])}
    }
    const fields=Object.entries(v).map(([k,v])=>{
        const {tag,b}=value(v)
        return bin([Buffer.from([tag]),text(k),b])
    })
    return {tag:10,b:bin([...fields,Buffer.alloc(1)])}
}
const root=v=>bin([Buffer.from([10,0,0]),value(v).b])

function section(cx,cy,cz,block,version){
    const palette=[],ids=new Map(),cells=[]
    for(let i=0;i<4096;i++){
        const s=block(16*cx+(i&15),16*cy+(i>>8),16*cz+((i>>4)&15))||'air'
        if(!ids.has(s)){
            ids.set(s,ids.size)
            const [name,props]=s.split('[')
            const state={Name:name.includes(':')?name:'minecraft:'+name}
            if(props)state.Properties=Object.fromEntries(props.slice(0,-1).split(',').map(p=>p.split('=')))
            palette.push(version>=5023 ? {id:state.Name,...(props?{properties:state.Properties}:{})} : state)
        }
        cells.push(ids.get(s))
    }
    if(version>=5023) {
        const mixed=palette.some(s=>s.properties)
        for(let i=0;i<palette.length;i++){
            const state=palette[i]
            if(!state.properties)palette[i]=mixed?{'':state.id}:state.id
        }
    }
    const block_states={palette}
    if(ids.size>1) {
        const bits=Math.max(4,Math.ceil(Math.log2(ids.size))),per=Math.floor(64/bits)
        const words=new Array(Math.ceil(4096/per)).fill(0n)
        cells.forEach((index,i)=>{words[Math.floor(i/per)]|=BigInt(index)<<BigInt((i%per)*bits)})
        block_states.data=longArray(words)
    }
    return {Y:byte(cy),block_states}
}

function save(folder,{version=3953,release,chunkVersion=()=>version,dimension='minecraft:overworld',
    min=[-2,-1,-2],max=[2,1,2],name='Test build',spawn=[0,0,0],block,blockEntities=[],entities=[],skip=()=>false}){
    const base=version>=4786?join(folder,'dimensions/minecraft/overworld'):folder
    mkdirSync(join(base,'region'),{recursive:true})
    const start=version>=4554?{spawn:{dimension,pos:intArray(spawn),yaw:float(0),pitch:float(0)}}:
        {SpawnX:spawn[0],SpawnY:spawn[1],SpawnZ:spawn[2]}
    writeFileSync(join(folder,'level.dat'),gzipSync(root({Data:{
        LevelName:name,...start,DataVersion:version,...(release?{Version:{Name:release,Id:version,Snapshot:byte(0)}}:{}),
    }})))
    const regions=new Map()
    const [x0,y0,z0]=min.map(n=>n>>4),[x1,y1,z1]=max.map(n=>n>>4)
    for(let z=z0;z<=z1;z++)for(let x=x0;x<=x1;x++){
        if(skip(x,z))continue
        const sections=[],DataVersion=chunkVersion(x,z)
        for(let y=y0;y<=y1;y++)sections.push(section(x,y,z,block,DataVersion))
        write('region',x,z,{
            DataVersion, xPos:x,zPos:z,[DataVersion>=5136?'status':'Status']:'minecraft:full',sections,
            block_entities:blockEntities.filter(e=>(e.x>>4)===x&&(e.z>>4)===z),
        })
    }
    const chunks=new Map()
    for(const [i,e] of entities.entries()){
        const [x,,z]=e.Pos.map(n=>Math.floor(n/16))
        const key=x+','+z
        if(!chunks.has(key))chunks.set(key,{x,z,list:[]})
        chunks.get(key).list.push({
            ...e,UUID:intArray([0,0,0,i+1]),Pos:e.Pos.map(double),Rotation:(e.Rotation||[0,0]).map(float),
        })
    }
    for(const {x,z,list} of chunks.values()){
        write('entities',x,z,{DataVersion:chunkVersion(x,z),Position:intArray([x,z]),Entities:list})
    }
    function write(kind,x,z,data){
        mkdirSync(join(base,kind),{recursive:true})
        const region=join(kind,'r.'+(x>>5)+'.'+(z>>5)+'.mca')
        if(!regions.has(region))regions.set(region,{sectors:[Buffer.alloc(8192)],next:2})
        const r=regions.get(region)
        const raw=deflateSync(root(data))
        const count=Math.ceil((raw.length+5)/4096)
        const sector=Buffer.alloc(count*4096)
        sector.writeUInt32BE(raw.length+1,0)
        sector[4]=2
        raw.copy(sector,5)
        r.sectors[0].writeUInt32BE((r.next<<8)|count,4*((z&31)*32+(x&31)))
        r.sectors.push(sector)
        r.next+=count
    }
    for(const [name,r] of regions)writeFileSync(join(base,name),bin(r.sectors))
}

async function outline(page,min,max,{zoom=0,jump=true,detect=false,heights='manual'}={}){
    const x=Math.floor((min[0]+max[0])/2), z=Math.floor((min[2]+max[2])/2)
    if(jump){
        const field=page.getByLabel('X, Z')
        await field.fill(x+', '+z)
        await field.press('Enter')
        for(let i=0;i<Math.abs(zoom);i++)await button(page,zoom>0?'Zoom in':'Zoom out').click()
        await ready(page)
    }
    const b=await page.locator('canvas[aria-label="World map"]').boundingBox()
    const scale=3*Math.pow(4/3,zoom)
    const point=p=>[b.x+b.width/2+(p[0]-x)*scale,b.y+b.height/2+(p[2]-z)*scale].map(Math.round)
    await page.mouse.move(...point(min))
    await page.mouse.down()
    await page.mouse.move(...point(max),{steps:5})
    await page.mouse.up()
    if(heights==='manual'){
        await page.getByLabel('Bottom',{exact:true}).fill(String(min[1]))
        await page.getByLabel('Top',{exact:true}).fill(String(max[1]))
    }
    // baseline renderer and placement fixtures need the complete unfiltered crop
    const terrain=page.getByRole('checkbox',{name:'Detect terrain'})
    if(detect==='default')require('node:assert/strict').ok(await terrain.isChecked())
    else await terrain.setChecked(detect)
}

module.exports={save,outline,byte,value,root}
