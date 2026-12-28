// compare Chrome memory with and without recording image loads in the DevTools Network domain
// Playwright turns that domain on, so use an isolated headless Chrome pipe for the control
const assert=require('node:assert/strict')
const {join}=require('node:path')
const {mkdtempSync}=require('node:fs')
const {spawn}=require('node:child_process')
const {once}=require('node:events')
const {test,serve,origin}=require('./runtime.cjs')
const {min,max}=require('./academy.cjs')
const {ready3d,enter}=require('./terrain.cjs')
const {store}=require('./saves.cjs')
const {processMemory}=require('./memory.cjs')
const rounds=Number(process.env.ROUNDS||96)
assert.ok(Number.isInteger(rounds)&&rounds>0)

// test-only controls in a separate empty headless browser profile
async function exercise(edit){
    const pause=()=>new Promise(r=>requestAnimationFrame(r))
    const see=async fn=>{
        for(let i=0;i<600;i++){
            const item=fn()
            if(item)return item
            await pause()
        }
        throw new Error('Missing '+fn+' on '+document.body.innerText.slice(0,200))
    }
    const sel=q=>document.querySelector(q)
    const btn=name=>[...document.querySelectorAll('button')].find(b=>!b.disabled&&b.offsetHeight&&(b.getAttribute('aria-label')||b.innerText.trim())===name)
    const click=async name=>{
        const el=await see(()=>btn(name))
        el.click()
        await Promise.resolve()
    }
    const wait=q=>see(()=>sel(q))
    const assert=(n,msg)=>{if(!n)throw Error(msg)}
    const editPage=async()=>{
        await wait('.library button.more')
        sel('.library button.more').click()
        await click('Edit')
        await wait('canvas[data-ready=true]')
        const count=()=>Number(sel('.edit-tools').dataset.count)
        assert(count()===294772,'original')
        await click('Terrain options')
        await click('Detect terrain')
        await wait('canvas[data-ready=false]')
        await wait('canvas[data-ready=true]')
        assert(count()===294772,'redetection')
        await click('Box')
        await click('Box options')
        for(const label of ['From','To']){
            const input=await wait('input[aria-label='+label+']')
            input.value='677,201,1204'
            input.dispatchEvent(new Event('input',{bubbles:true}))
        }
        await click('Select box')
        await click('Apply')
        await see(()=>count()===294771)
        await click('Undo')
        await see(()=>count()===294772)
        await click('Save')
        await see(()=>btn('Library'))
    }
    const icons=n=>see(()=>{
        const imgs=Array.from(document.querySelectorAll('.item-rows img'))
        return imgs.length===n&&imgs.every(img=>img.naturalWidth===64)
    })
    if(edit)await editPage()
    else if(!sel('canvas')){
        await wait('.library .thumbnail')
        sel('.thumbnail').click()
        await wait('canvas[data-ready=true]')
    }
    await click('Materials')
    await click('Blocks')
    await icons(252)
    await click('Raw resources')
    await icons(93)
    assert(sel('#material-items').innerText.includes('173,374'),'raw report')
    await click('Materials')
    if(edit){
        await click('Layers')
        const input=await wait('input[aria-label=Layer]')
        for(const layer of [45,112,12,95,167,230,8,90,25,80]){
            input.value=String(layer)
            input.dispatchEvent(new Event('input',{bubbles:true}))
            await pause()
            assert(sel('canvas').dataset.layer===String(layer),'layer '+layer)
        }
    }
    await pause()
    await pause()
    const client=await import('/pkg/bluecrafting_web.js')
    return (await client.default()).memory.buffer.byteLength
}

async function chrome(dir,server,watch,editing,rounds){
    const profile=mkdtempSync(join(dir,'profile-'))
    const browser=spawn(process.env.CHROME,[
        '--headless=new','--remote-debugging-pipe','--user-data-dir='+profile,
        '--disable-background-timer-throttling','--disable-backgrounding-occluded-windows','--disable-renderer-backgrounding',
        '--no-first-run','--no-default-browser-check','--disable-sync','--disable-default-apps',
        '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1','--disable-background-networking',
        '--disable-extensions','--disable-component-update','--disable-breakpad',
        '--disable-features=OptimizationHints,MediaRouter,Translate','--enable-automation','--mute-audio','about:blank'
    ],{stdio:['ignore','ignore','pipe','pipe','pipe']})
    const exited=once(browser,'exit')
    browser.stderr.resume()
    let id=0,buf=''
    const pending=new Map(),errors=[],remote=[]
    const send=(method,params={},sessionId)=>new Promise((resolve,reject)=>{
        const signal=++id
        const timer=setTimeout(()=>{
            pending.delete(signal)
            reject(new Error('Timeout '+method))
        },25000)
        pending.set(signal,msg=>{
            clearTimeout(timer)
            if(msg.error)reject(new Error(method+' '+msg.error.message))
            else resolve(msg.result)
        })
        browser.stdio[3].write(JSON.stringify({id:signal,method,params,sessionId})+'\0')
    })
    browser.once('exit',()=>{
        for(const done of pending.values())done({error:{message:'Chrome stopped'}})
        pending.clear()
    })
    let session
    const action=(method,params)=>send(method,params,session)
    // split each chunk once, even when a selection upload spans many chunks
    browser.stdio[4].setEncoding('utf8')
    browser.stdio[4].on('data',text=>{
        let delim
        while((delim=text.indexOf('\0'))!==-1){
            const msg=JSON.parse(buf+text.slice(0,delim))
            buf=''
            text=text.slice(delim+1)
            if(msg.id){
                pending.get(msg.id)?.(msg)
                pending.delete(msg.id)
            }else if(msg.method==='Runtime.exceptionThrown'){
                errors.push(msg.params.exceptionDetails.text)
            }else if(msg.method==='Fetch.requestPaused'){
                const {request,requestId}=msg.params
                const local=new URL(request.url).origin===origin
                if(!local)remote.push(request.url)
                const reply=local?action('Fetch.continueRequest',{requestId})
                    :action('Fetch.failRequest',{requestId,errorReason:'BlockedByClient'})
                reply.catch(e=>errors.push(e.message))
            }
        }
        buf+=text
    })
    const evaluate=async expression=>{
        const reply=await action('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true})
        if(reply.exceptionDetails)throw Error(reply.exceptionDetails.exception?.description||reply.exceptionDetails.text)
        return reply.result.value
    }
    try{
        const {targetInfos}=await send('Target.getTargets')
        const targetId=targetInfos.find(t=>t.type==='page')?.targetId||(await send('Target.createTarget',{url:'about:blank'})).targetId
        session=(await send('Target.attachToTarget',{targetId,flatten:true})).sessionId
        await action('Emulation.setDeviceMetricsOverride',{width:1280,height:840,deviceScaleFactor:1,mobile:false})
        await action('Runtime.enable')
        await action('Fetch.enable',{patterns:[{urlPattern:'http://*'},{urlPattern:'https://*'}]})
        if(watch)await action('Network.enable')
        await action('Page.enable')
        await action('Page.bringToFront')
        await action('Page.navigate',{url:origin})
        for(let i=0;i<60;i++){
            await new Promise(r=>setTimeout(r,70))
            if(await evaluate("document.querySelector('.library button.more')!=null").catch(()=>false))break
        }
        console.log('Network domain',watch,'editing',editing,'rounds',rounds)
        for(let i=1;i<=rounds;i++){
            const start=performance.now()
            const wasm=await evaluate('('+exercise.toString()+')('+editing+')')
            const elapsed=Math.round(performance.now()-start)
            await action('HeapProfiler.collectGarbage')
            const {nodes,jsEventListeners}=await action('Memory.getDOMCounters')
            const {usedSize,backingStorageSize}=await action('Runtime.getHeapUsage')
            const rss=await processMemory({send},server)
            console.log(JSON.stringify({i,elapsed,nodes,jsEventListeners,usedSize,backingStorageSize,wasm,rss}))
            if(editing)await evaluate("Array.from(document.querySelectorAll('button')).find(b=>b.innerText==='Library'&&b.offsetHeight).click()")
        }
        assert.deepEqual(errors,[])
        assert.deepEqual(remote,[])
    }finally{
        if(browser.exitCode===null&&browser.signalCode===null){
            await send('Browser.close').catch(()=>browser.kill())
        }
        await exited
    }
}
test(async({dir,pageFor})=>{
    const db=join(dir,'db')
    await serve({BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        await enter(page,min,max)
        await ready3d(page)
        await store(page)
        await page.close()
    })
    await serve({BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_JAR:join(dir,'missing'),BLUECRAFTING_WORLD:join(dir,'missing')},async(server)=>{
        await chrome(dir,server,process.env.RECORD==='1',process.env.EDIT==='1',rounds)
    })
}).catch(error=>{console.error(error);process.exitCode=1})
