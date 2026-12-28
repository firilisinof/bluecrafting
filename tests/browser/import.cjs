const assert = require('node:assert/strict')
const {mkdirSync,writeFileSync,rmSync} = require('node:fs')
const {join} = require('node:path')
const {gzipSync} = require('node:zlib')
const {test, button, ready, serve, origin} = require('./runtime.cjs')

// independent minimal gzip NBT for metadata and recovery, without any real save
const str = text => Buffer.concat([Buffer.from([0,text.length]),Buffer.from(text)])
const field = (key,n) => {
        const value = Buffer.alloc(4)
        value.writeInt32BE(n)
        return Buffer.concat([Buffer.from([3]),str(key),value])
    }

function stoneRegion() {
    const compoundList=name=>Buffer.concat([Buffer.from([9]),str(name),Buffer.from([10,0,0,0,1])])
    const raw=Buffer.concat([
        Buffer.from([10,0,0]),field('DataVersion',3953),field('xPos',0),field('zPos',0),
        Buffer.from([8]),str('Status'),str('minecraft:full'),compoundList('sections'),
        Buffer.from([1]),str('Y'),Buffer.from([0,10]),str('block_states'),compoundList('palette'),
        Buffer.from([8]),str('Name'),str('minecraft:stone'),Buffer.from([0,0,0,0]),
    ])
    const bytes=Buffer.alloc(12288)
    bytes.writeUInt32BE(0x201,0)
    bytes.writeUInt32BE(raw.length+1,8192)
    bytes.writeUInt8(3,8196)
    raw.copy(bytes,8197)
    return bytes
}

function save(folder,name,version=3953) {
    const root = Buffer.concat([
        Buffer.from([10,0,0,10]),str('Data'),Buffer.from([8]),str('LevelName'),str(name),
        field('SpawnX',0),field('SpawnY',70),field('SpawnZ',0),field('DataVersion',version),
        Buffer.from([0,0]),
    ])
    mkdirSync(join(folder,'region'),{recursive:true})
    writeFileSync(join(folder,'level.dat'),gzipSync(root))
}

test(async ({dir,pageFor})=>{
    const folder=join(dir,'input')
    const region=join(folder,'region','r.0.0.mca')
    const db=join(dir,'db')
    save(folder,'Old world')
    await serve({BLUECRAFTING_WORLD:folder,BLUECRAFTING_DATA_DIR:db},async()=>{
        const page=await pageFor()
        const open=button(page,'Open a world')
        let resume,arrived
        const held=new Promise(resolve=>{resume=resolve})
        const seen=new Promise(resolve=>{arrived=resolve})
        let intercepted=false
        await page.route(/\/api\/worlds\/[a-f0-9]+$/,async route=>{
            if(route.request().method()!=='GET'||intercepted)return route.continue()
            const response=await route.fetch()
            if(!(await response.json()).Worlds)return route.fulfill({response})
            intercepted=true
            arrived(route.request().url())
            await held
            await route.fulfill({response})
        })
        await open.click()
        const old=await Promise.race([seen,page.waitForTimeout(10000).then(()=>null)])
        assert.ok(old,'expected a completed import in flight')
        await page.getByRole('progressbar').waitFor()
        const [deleted]=await Promise.all([
            page.waitForResponse(r=>r.url()===old&&r.request().method()==='DELETE'),
            button(page,'Cancel').click(),
        ])
        await open.waitFor()
        save(folder,'New world')
        const distant=join(folder,'region','r.2.0.mca')
        writeFileSync(distant,Buffer.alloc(64))
        await open.click()
        assert.equal(deleted.status(),204)
        assert.equal((await page.request.get(old)).status(),404)
        await ready(page)
        resume()
        await page.waitForTimeout(120)
        await page.getByText('New world',{exact:true}).waitFor()
        assert.match(await page.locator('.map-status').innerText(),/Ungenerated/)
        const field=page.getByLabel('X, Z')
        await field.fill('1032, 20')
        await field.press('Enter')
        const alert=page.getByRole('alert').filter({hasText:'r.2.0.mca'})
        await alert.waitFor()
        await button(page,'Spawn').click()
        await alert.waitFor({state:'hidden'})
        await ready(page)
        await page.getByText('New world',{exact:true}).waitFor()
        rmSync(distant)
        await button(page,'Library').click()
        console.log('Cancellation released handle, superseded response ignored')
        // A valid 8 KiB table, one allocated sector and an impossible byte count.
        const bad=stoneRegion()
        bad.writeUInt32BE(5000,8192)
        writeFileSync(region,bad)
        await open.click()
        const broken=page.getByRole('alert').filter({hasText:'chunk 0, 0 in r.0.0.mca'})
        await broken.waitFor()
        await field.fill('12, 9')
        await field.press('Enter')
        await page.getByText('X 12 · Z 9 · Unreadable',{exact:true}).waitFor()
        assert.match(await broken.innerText(),/invalid chunk length 5000 \(expected 1 to 4092 bytes\)/)
        if(process.env.QA)await page.screenshot({path:join(process.env.QA,'damaged-world.png')})
        const active=await page.locator('main').getAttribute('data-world')
        const delay=async route=>{
            if(route.request().method()==='GET')await page.waitForTimeout(500)
            await route.continue()
        }
        const pattern=/\/api\/worlds\/[a-f0-9]+$/
        await page.route(pattern,delay)
        await button(page,'Choose another').click()
        await button(page,'Cancel').click()
        await broken.waitFor()
        await page.waitForTimeout(600)
        await page.unroute(pattern,delay)
        assert.equal(await page.locator('main').getAttribute('data-world'),active)
        await page.getByText('X 12 · Z 9 · Unreadable',{exact:true}).waitFor()
        assert.equal((await page.request.get(origin+'/api/worlds/'+active)).status(),200)
        writeFileSync(region,stoneRegion())
        await button(page,'Retry').click()
        await broken.waitFor({state:'hidden'})
        await page.getByText('X 12 · Z 9 · Y 15',{exact:true}).waitFor()
        await field.fill('-555, 99')
        await field.press('Enter')
        await page.getByText('X -555 · Z 99 · Ungenerated',{exact:true}).waitFor()
        await button(page,'Library').click()
        console.log('Cancel preserved current map, Retry dropped corrupt cached data')
        writeFileSync(region,Buffer.alloc(64))
        await open.click()
        await broken.waitFor()
        assert.match(await page.locator('body').innerText(),/truncated region header/)
        rmSync(region)
        save(folder,'Incompatible',3839)
        await button(page,'Choose another').click()
        await page.getByText(/1\.20\.6 \(3839\)/).waitFor()
        if(process.env.QA)await page.screenshot({path:join(process.env.QA,'unsupported-world.png')})
        await page.route(pattern,delay)
        await button(page,'Choose another').click()
        await button(page,'Cancel').click()
        await page.getByText(/1\.20\.6 \(3839\)/).waitFor()
        await page.waitForTimeout(600)
        await page.unroute(pattern,delay)
        rmSync(folder,{recursive:true})
        writeFileSync(folder,'PK')
        await button(page,'Choose another').click()
        await page.getByText(/Cannot open ZIP/).waitFor()
        rmSync(folder)
        save(join(folder,'one'),'Oak')
        save(join(folder,'two'),'Birch')
        await button(page,'Choose another').click()
        await page.getByRole('button',{name:/Birch/}).click()
        await ready(page)
        await page.getByText('Birch',{exact:true}).waitFor()
        await button(page,'Library').click()
        await open.waitFor()
        await page.unrouteAll({behavior:'wait'})
        console.log('Damaged region, unsupported version, malformed ZIP, multi-root retry passed')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
