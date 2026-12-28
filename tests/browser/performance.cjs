const assert=require('node:assert/strict')
const {execFile}=require('node:child_process')
const {promisify}=require('node:util')
const {join}=require('node:path')
const {test,button,ready,serve,origin}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')

const academy=[[577,70,1094],[761,319,1299]]
const controlled=[[0,0,0],[159,127,159]]
const scale=Number(process.env.SCALE||1)
const viewport=process.env.LARGE?{width:1920,height:1200}:{width:1280,height:840}
assert.ok([1,2].includes(scale),'SCALE must be 1 or 2')
assert.ok(!process.env.ONLY||['academy','controlled'].includes(process.env.ONLY))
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
    performance.setResourceTimingBufferSize(4096)
    // keep the original wall times for M03. also measure in-page, without test runner polling
    window.elapsed={}
    const observe=(when,done)=>{
        const observer=new MutationObserver(()=>{
            if(!when())return
            observer.disconnect()
            done()
        })
        observer.observe(document,{subtree:true,attributes:true,childList:true})
    }
    const label=b=>b?.textContent.trim()
    observe(()=>Array.from(document.querySelectorAll('button')).some(b=>label(b)==='Open a world'),
        ()=>{window.elapsed.home=Math.round(performance.now())})
    document.addEventListener('click',e=>{
        const action=label(e.target.closest('button'))
        const map=action==='Open a world'
        if(!map&&action!=='Continue')return
        const start=performance.now()
        observe(()=>document.querySelector(map?'.loading[hidden]':'canvas[data-ready=true]'),async()=>{
            const elapsed=window.elapsed
            await window.lastQueue.onSubmittedWorkDone()
            await new Promise(resolve=>requestAnimationFrame(resolve))
            elapsed[map?'map':'preview']=Math.round(performance.now()-start)
        })
    },true)
    const submit=GPUQueue.prototype.submit
    const create=GPUDevice.prototype.createBuffer
    window.samples=0
    window.buffers=0
    window.bytes=0
    GPUDevice.prototype.createBuffer=function(spec){
        if(spec.usage&GPUBufferUsage.VERTEX){
            window.buffers++
            window.bytes+=spec.size
        }
        return create.call(this,spec)
    }
    GPUQueue.prototype.submit=function(...args){
        const result=submit.apply(this,args)
        window.submitted=performance.now()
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
        const buffers=window.buffers,bytes=window.bytes
        const samples={submit:[],complete:[],present:[]}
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
            samples.submit.push(window.submitted-start)
            samples.complete.push(done-start)
            samples.present.push(end-start)
        }
        result[name]={...samples,buffers:window.buffers-buffers,bytes:window.bytes-bytes}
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
            const page=await pageFor(p=>p.addInitScript(instrumentation),scale,viewport)
            await button(page,'Open a world').waitFor()
            await page.waitForFunction(()=>window.elapsed.home>0)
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
                await page.waitForFunction(()=>window.elapsed.map>0)
                await outline(page,...bounds)
                const volume=page.waitForResponse(r=>r.url().endsWith('/data'))
                const request=performance.now()
                await button(page,'Continue').click()
                const canvas=page.locator('canvas[data-ready=true]')
                await canvas.waitFor()
                await page.evaluate(async()=>{await window.lastQueue.onSubmittedWorkDone();await new Promise(r=>requestAnimationFrame(r))})
                const loaded=performance.now()
                await page.waitForFunction(()=>window.elapsed.preview>0)
                console.log(name,'page to first action and clicks to next frame ms',await page.evaluate(()=>window.elapsed))
                const info=count(await (await volume).body())
                console.log(name,'transfer',await page.evaluate(()=>{
                    const entries=performance.getEntriesByType('resource')
                    const request=entries.find(e=>e.name.endsWith('/crops/1'))
                    const models=entries.find(e=>e.name.endsWith('/models'))
                    const data=entries.find(e=>e.name.endsWith('/data'))
                    const wasm=entries.find(e=>e.name.endsWith('.wasm'))
                    return {wasm:wasm.encodedBodySize,volume:data.encodedBodySize,models:models.encodedBodySize,
                        readMs:Math.round(data.responseEnd-request.startTime),
                        toModelsMs:Math.round(models.startTime-data.responseEnd),
                        modelsMs:Math.round(models.duration),
                        drawMs:Math.round(window.submitted-models.responseEnd),
                        vertexBuffers:window.buffers,allocatedBytes:window.bytes}
                }))
                console.log(name,JSON.stringify({...info,faces:Number(await canvas.getAttribute('data-faces')),setupMs:Math.round(game-start),mapMs:Math.round(map-game),previewMs:Math.round(loaded-request)}))
                await button(page,'Preview').click()
                await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
                const times=await page.evaluate(orbit)
                console.log(name,'frame ms',stats(times),'mean FPS',Number((times.length*1000/times.reduce((a,b)=>a+b)).toFixed(2)))
                await button(page,'Layers').click()
                await page.locator('canvas[data-layer="1"]').waitFor()
                await page.evaluate(async()=>{await window.lastQueue.onSubmittedWorkDone();await new Promise(r=>requestAnimationFrame(r))})
                const interactions=await page.evaluate(cuts)
                for(const [kind,t] of Object.entries(interactions)){
                    console.log(name,kind,'submit ms',stats(t.submit),'new vertex buffers',t.buffers,'bytes',t.bytes)
                    console.log(name,kind,'gpu done ms',stats(t.complete),'next frame ms',stats(t.present),'over 100 ms',t.present.filter(x=>x>=100).length)
                }
                if(process.env.SAMPLES)console.log('samples',JSON.stringify({name,scale,viewport,times,interactions}))
                assert.equal(await page.getByRole('alert').count(),0)
                if(name==='controlled')assert.equal(info.blocks,160*160*128)
                assert.deepEqual([info.min,info.max],bounds)
                if(name==='academy')assert.equal(info.blocks,1711461)
                assert.equal(Number(await canvas.getAttribute('data-faces')),name==='academy'?960780:133120)
            }finally{
                console.log(name,'peak sampled process RSS MiB',await memoryDone())
                await page.close()
            }
        })
    }
}).catch(error=>{console.error(error);process.exitCode=1})
