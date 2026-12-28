const assert=require('node:assert/strict')
const {execFile}=require('node:child_process')
const {promisify}=require('node:util')
const {join}=require('node:path')
const {test,button,ready,serve,origin}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const academy=[[577,70,1094],[761,319,1299]]
const controlled=[[0,0,0],[159,127,159]]
const stats=values=>{
    const sorted=values.toSorted((a,b)=>a-b)
    const p=f=>Number(sorted[Math.ceil(sorted.length*f)-1].toFixed(2))
    return {n:sorted.length,median:p(.5),p95:p(.95),max:p(1)}
}

// read the transfer format independently so uniform sections count their full occupancy
function count(bytes){
    let at=4+bytes.readUInt32LE(0)
    const {bounds:{min,max},palette,decorations}=JSON.parse(bytes.subarray(4,at))
    const solid=palette.map(p=>!['minecraft:air','minecraft:void_air','minecraft:cave_air'].includes(p.Name))
    let blocks=0
    const width=(i,s)=>Math.min(max[i]+1,(s+1)*16)-Math.max(min[i],s*16)
    for(let y=min[1]>>4;y<=max[1]>>4;y++)for(let z=min[2]>>4;z<=max[2]>>4;z++)for(let x=min[0]>>4;x<=max[0]>>4;x++){
        const n=bytes.readUInt16LE(at);at+=2
        if(n===1){
            if(solid[bytes.readUInt16LE(at)])blocks+=width(0,x)*width(1,y)*width(2,z)
            at+=2
        }else for(let i=0;i<n;i++,at+=2)if(solid[bytes.readUInt16LE(at)])blocks++
    }
    assert.equal(bytes.length,at)
    return {min,max,blocks,states:palette.length,decorations:decorations.length}
}

async function memory(browser,server){
    const cdp=await browser.newBrowserCDPSession()
    const peak={}
    let reading
    const record=async()=>{
        const {processInfo}=await cdp.send('SystemInfo.getProcessInfo')
        const groups=new Map(processInfo.map(p=>[p.id,p.type==='GPU'||p.type==='renderer'?p.type:'other']))
        groups.set(server.pid,'server')
        const {stdout}=await promisify(execFile)('ps',['-o','pid=,rss=','-p',Array.from(groups.keys()).join(',')])
        const sum={}
        for(const row of stdout.trim().split('\n')){
            const [pid,kib]=row.trim().split(/\s+/).map(Number)
            const group=groups.get(pid)
            sum[group]=(sum[group]||0)+kib
        }
        for(const [k,v] of Object.entries(sum))peak[k]=Math.max(peak[k]||0,Math.round(v/1024))
    }
    await record()
    const interval=setInterval(()=>{if(!reading)reading=record().finally(()=>{reading=null})},250)
    return async()=>{clearInterval(interval);await reading;await cdp.detach();return peak}
}

function instrumentation(){
    const submit=GPUQueue.prototype.submit
    window.samples=0
    GPUQueue.prototype.submit=function(...args){
        const result=submit.apply(this,args)
        window.lastQueue=this
        window.samples++
        return result
    }
}

async function orbit(){
    const canvas=document.querySelector('canvas'),rect=canvas.getBoundingClientRect()
    const frame=()=>new Promise(r=>requestAnimationFrame(r))
    const event=(type,i)=>canvas.dispatchEvent(new PointerEvent(type,{
        bubbles:true,isPrimary:true,clientX:rect.x+rect.width/2-350+i*4,
        clientY:rect.y+rect.height/2+Math.round(34*Math.sin(i*Math.PI*2/175)),pointerId:5,
    }))
    await frame()
    event('pointerdown',0)
    const times=[]
    let before=performance.now()
    const count=window.samples
    for(let i=1;i<=175;i++){
        event('pointermove',i)
        await frame()
        const now=performance.now()
        times.push(now-before)
        before=now
    }
    event('pointerup',175)
    await window.lastQueue.onSubmittedWorkDone()
    if(window.samples-count!==times.length)throw Error('Missing orbit frame')
    return times
}

async function cuts(){
    const slider=document.querySelector('input[type=range][aria-label=Layer]')
    const total=Number(slider.max)
    const frame=()=>new Promise(r=>requestAnimationFrame(r))
    const canvas=document.querySelector('canvas')
    const result={}
    const midpoint=Math.round(total*.35)
    const steps=Array.from({length:60},(_,i)=>midpoint+i)
    const jumps=Array.from({length:40},(_,i)=>1+((i*71)%total))
    const reversals=Array.from({length:40},(_,i)=>i%2===0?total-i:1+i)
    for(const [name,sequence] of Object.entries({steps,jumps,reversals})){
        const samples={complete:[],present:[]}
        for(const n of sequence){
            const count=window.samples
            const start=performance.now()
            slider.value=String(n)
            slider.dispatchEvent(new Event('input',{bubbles:true}))
            await frame()
            await window.lastQueue.onSubmittedWorkDone()
            const done=performance.now()
            await frame()
            const end=performance.now()
            if(window.samples<=count||Number(canvas.dataset.layer)!==n||
               document.querySelector('.layer-count').innerText!=='Layer '+n+' of '+total)throw Error('Stale cut '+n)
            samples.complete.push(done-start)
            samples.present.push(end-start)
        }
        result[name]=samples
    }
    return result
}

test(async({dir,pageFor})=>{
    if(!process.env.BLUEPRINTS_JAR||!process.env.BLUEPRINTS_WORLD)throw Error('Set BLUEPRINTS_WORLD and BLUEPRINTS_JAR')
    for(const [name,bounds] of [['academy',academy],['controlled',controlled]]){
        if(process.env.ONLY&&process.env.ONLY!==name)continue
        const world=name==='academy'?process.env.BLUEPRINTS_WORLD:join(dir,'solid')
        if(name==='controlled'){
            const [min,max]=bounds
            save(world,{min,max,name:'Solid test',spawn:[80,70,80],block:(x,y,z)=>y%32===0?'gold_block':(x+z)%8===0?'cobblestone':'stone_bricks'})
        }
        await serve({BLUEPRINTS_WORLD:world,BLUEPRINTS_DATA_DIR:join(dir,name)},async server=>{
            const page=await pageFor(p=>p.addInitScript(instrumentation))
            const memoryDone=await memory(page.context().browser(),server)
            try{
                console.log('GPU',await page.evaluate(async()=>{
                    const a=await navigator.gpu.requestAdapter()
                    return [a.info.vendor,a.info.architecture,a.info.device,a.info.description,innerWidth,innerHeight,devicePixelRatio]
                }))
                const start=performance.now()
                await page.request.post(origin+'/api/game',{headers:{Origin:origin}})
                for(;;){
                    const status=await (await page.request.get(origin+'/api/game')).json()
                    if(status==='Ready')break
                    assert.ok(performance.now()-start<30000&&!status.Failed,JSON.stringify(status))
                    await page.waitForTimeout(20)
                }
                const game=performance.now()
                await button(page,'Open a world').click()
                await ready(page)
                const map=performance.now()
                await outline(page,...bounds)
                const volume=page.waitForResponse(r=>r.url().endsWith('/data'))
                const request=performance.now()
                await button(page,'Continue').click()
                const canvas=page.locator('canvas[data-ready=true]')
                await canvas.waitFor()
                await page.evaluate(async()=>{await window.lastQueue.onSubmittedWorkDone();await new Promise(r=>requestAnimationFrame(r))})
                const loaded=performance.now()
                const info=count(await (await volume).body())
                console.log(name,JSON.stringify({...info,faces:Number(await canvas.getAttribute('data-faces')),setupMs:Math.round(game-start),mapMs:Math.round(map-game),previewMs:Math.round(loaded-request)}))
                await button(page,'Preview').click()
                await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
                const times=await page.evaluate(orbit)
                console.log(name,'frame ms',stats(times),'mean FPS',Number((times.length*1000/times.reduce((a,b)=>a+b)).toFixed(2)))
                await button(page,'Layers').click()
                await page.locator('canvas[data-layer="1"]').waitFor()
                await page.evaluate(async()=>{await window.lastQueue.onSubmittedWorkDone();await new Promise(r=>requestAnimationFrame(r))})
                for(const [kind,t] of Object.entries(await page.evaluate(cuts))){
                    console.log(name,kind,'gpu done ms',stats(t.complete),'next frame ms',stats(t.present),'over 100 ms',t.present.filter(x=>x>=100).length)
                }
                assert.equal(await page.getByRole('alert').count(),0)
                if(name==='controlled')assert.equal(info.blocks,160*160*128)
            }finally{
                console.log(name,'peak sampled process RSS MiB',await memoryDone())
                await page.close()
            }
        })
    }
}).catch(error=>{console.error(error);process.exitCode=1})
