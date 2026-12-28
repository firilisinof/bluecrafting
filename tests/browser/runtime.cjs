const assert = require('node:assert/strict')
const {execFileSync, spawn} = require('node:child_process')
const {once} = require('node:events')
const {mkdtempSync, rmSync} = require('node:fs')
const {tmpdir} = require('node:os')
const {basename, join} = require('node:path')

const origin = 'http://127.0.0.1:4317'

async function serve(inputs, run) {
    const server = spawn(process.env.SERVER || 'target/release/bluecrafting-server', [], {
        env: {...process.env, ...inputs},
        stdio: ['ignore','pipe','inherit'],
    })
    try {
        await Promise.race([
            once(server.stdout, 'data'),
            once(server, 'exit').then(() => { throw new Error('Could not start test server. Stop other instances first.') }),
        ])
        await run(server)
    } finally {
        if (server.exitCode === null && server.signalCode === null) {
            server.kill()
            await once(server,'exit')
        }
    }
}

async function test(run) {
    const {chromium} = require('playwright-core')
    const args = process.env.BLUECRAFTING_SOFTWARE_GPU === '1' ? ['--enable-unsafe-webgpu'] : []
    const browser = await chromium.launch({
        executablePath:process.env.CHROME, headless:true, args,
        ignoreDefaultArgs:['--hide-scrollbars'], timeout:30_000,
    }).catch(error => {
        if (error.name !== 'TimeoutError') throw error
        throw new Error(`${basename(process.argv[1])} timed out waiting 30 seconds for Chrome to start.`, {cause:error})
    })
    const dir = mkdtempSync(join(tmpdir(), 'bluecrafting-'))
    const localJar = process.env.BLUECRAFTING_JAR
    const errors = []
    const remote = []
    async function pageFor(configure,deviceScaleFactor=1,viewport={width:1280,height:840}) {
        const page = await browser.newPage({viewport,deviceScaleFactor})
        page.setDefaultTimeout(30000)
        page.on('pageerror', e => errors.push(e.message))
        page.on('console', m => {
            if (m.type()==='warning' && /Error while parsing WGSL|\[Invalid |while validating|while encoding|while calling \[Device\]/i.test(m.text())) errors.push(m.text())
            if (m.type()==='error' && !m.text().includes('Failed to load resource')) errors.push(m.text())
        })
        await page.route('**/*', route => {
            if (new URL(route.request().url()).origin === origin) return route.continue()
            remote.push(route.request().url())
            return route.abort()
        })
        if (configure) await configure(page)
        await page.goto(origin)
        return page
    }
    try {
        if (process.env.BLUECRAFTING_SYNTHETIC_CLIENT === '1') {
            const jar = join(dir,'fixture.jar')
            execFileSync('python3',[join(__dirname,'client.py'),jar])
            // serve() still gives explicit inputs priority, including missing files on restart
            process.env.BLUECRAFTING_JAR = jar
        }
        console.log('Chrome',browser.version())
        await run({dir,pageFor})
        assert.deepEqual(errors,[])
        assert.deepEqual(remote,[])
    } finally {
        if (localJar === undefined) delete process.env.BLUECRAFTING_JAR
        else process.env.BLUECRAFTING_JAR = localJar
        await browser.close()
        rmSync(dir,{recursive:true,force:true})
    }
}
const button=(page,name)=>page.getByRole('button',{name,exact:true})
async function ready(page) {
    await page.locator('canvas[aria-label="World map"]').waitFor()
    // a coordinate jump updates the tile count on the next draw, after the old indicator may have been hidden
    await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(resolve)))
    await page.locator('.loading[hidden]').waitFor({state:'attached'})
}

async function game(page) {
    const choose=button(page,'Choose its file')
    // a failed graphics request may hide the canvas before we see it
    await choose.or(page.locator('canvas[aria-label="3D preview"]')).first().waitFor({state:'attached'})
    if(await choose.isVisible()){
        if(!process.env.BLUECRAFTING_JAR)throw new Error('Set BLUECRAFTING_JAR to the matching local Java client JAR')
        await choose.click()
    }
}

// sample the composed canvas and paper after presentation, independently of the pick buffer
async function sample(page,x,y){
    const data=await page.screenshot({clip:{x:x-6,y:y-6,width:12,height:12}})
    return page.evaluate(async bytes=>{
        const image=await createImageBitmap(new Blob([new Uint8Array(bytes)],{type:'image/png'}))
        const g=new OffscreenCanvas(12,12).getContext('2d')
        g.drawImage(image,0,0)
        const sum=[0,0,0,0]
        g.getImageData(0,0,12,12).data.forEach((v,i)=>sum[i%4]+=v)
        return sum.slice(0,3).map(n=>Math.round(n/144))
    },Array.from(data))
}

function contrast(mark,back,minimum=3){
    const luminance=color=>{
        const values=color.match(/rgb\((\d+), (\d+), (\d+)\)/)
        assert.ok(values,color)
        const [r,g,b]=values.slice(1).map(n=>n/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
        return r*.2126+g*.7152+b*.0722
    }
    const [light,dark]=[luminance(mark),luminance(back)].sort((a,b)=>b-a)
    assert.ok((light+.05)/(dark+.05)>=minimum,[mark,back].join(' and '))
}

module.exports={contrast,sample,button,origin,ready,serve,test,game}
