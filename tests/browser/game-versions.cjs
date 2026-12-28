// synthetic archives distinguish identical block IDs by name, recipe and texture
const assert=require('node:assert/strict')
const {execFileSync}=require('node:child_process')
const {existsSync,readFileSync,rmSync,copyFileSync}=require('node:fs')
const {join}=require('node:path')
const {inflateSync}=require('node:zlib')
const {test,button,ready,serve,origin}=require('./runtime.cjs')
const {save,outline}=require('./fixture.cjs')
const {store,shot}=require('./saves.cjs')
const {ready3d}=require('./terrain.cjs')
const {list}=require('./materials.cjs')
const {edit}=require('./restore.cjs')
const {report}=require('./resources.cjs')

const releases=[
    {name:'Harbor',release:'1.21.1',version:3955,color:'bd8032'},
    {name:'Alpine',release:'26.4.1',version:5141,color:'559cc9'},
]
function archive(path,source){
    execFileSync('python3',['-c',`import json,sys,struct,zlib,zipfile
path,name,release,version,color=sys.argv[1:]
def u32(n):return struct.pack('>I',n)
def chunk(k,v):return u32(len(v))+k+v+u32(zlib.crc32(k+v))
raw=(b'\\x00'+bytes.fromhex(color+'ff')*16)*16
png=b'\\x89PNG\\r\\n\\x1a\\n'+chunk(b'IHDR',u32(16)+u32(16)+bytes([8,6,0,0,0]))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b'')
with zipfile.ZipFile(path,'w') as f:
 def put(k,v):f.writestr(k+'.json',json.dumps(v))
 put('version',{'id':release,'world_version':int(version)})
 put('assets/minecraft/lang/en_us',{'block.minecraft.stone':name+' Stone','block.minecraft.cobblestone':'Cobblestone'})
 put('assets/minecraft/blockstates/stone',{'variants':{'':{'model':'minecraft:block/stone'}}})
 put('assets/minecraft/models/block/stone',{'textures':{'all':'block/stone'},'elements':[{'from':[0,0,0],'to':[16,16,16],'faces':{k:{'texture':'#all','cullface':k} for k in ['north','south','east','west','down','up']}}]})
 if name=='Harbor':
  put('assets/minecraft/models/item/stone',{'parent':'minecraft:block/stone'})
 else:
  put('assets/minecraft/items/stone',{'model':{'type':'minecraft:model','model':'minecraft:block/stone'}})
 f.writestr('assets/minecraft/textures/block/stone.png',png)
 put('data/minecraft/recipe/stone',{'type':'minecraft:smelting','ingredient':{'item':'minecraft:cobblestone'} if name=='Harbor' else 'minecraft:cobblestone','result':{'id':'minecraft:stone','count':1 if name=='Harbor' else 2},'cookingtime':200,'experience':0.1})
 f.writestr('inert.class','ignored')
`,path,source.name,source.release,String(source.version),source.color])
}

function savedVersion(db,id) {
    const bytes=readFileSync(join(db,'blueprints',id+'.mcbp'))
    assert.equal(bytes.readUInt32LE(4),1)
    const raw=inflateSync(bytes.subarray(16))
    return JSON.parse(raw.subarray(4,4+raw.readUInt32LE())).game_version
}

test(async({dir,pageFor})=>{
    const folder=join(dir,'worlds'),db=join(dir,'db'),jar=join(dir,'local.jar')
    const env={BLUECRAFTING_DATA_DIR:db,BLUECRAFTING_WORLD:folder,BLUECRAFTING_JAR:jar}
    const min=[0,0,0],max=[2,2,2]
    const cache=r=>join(db,'cache','java-'+r.version+'-v1.pack')
    for(const src of releases)save(join(folder,src.name),{...src,min,max,block:()=> 'stone'})
    async function prepare(src){
        const p=await pageFor(null,1,{width:820,height:610})
        await button(p,'Open a world').click()
        await p.getByRole('button',{name:new RegExp(src.name)}).click()
        await ready(p)
        await outline(p,min,max)
        const [data]=await Promise.all([
            p.waitForResponse(r=>r.url().endsWith('/data')),
            button(p,'Continue').click(),
        ])
        const path=data.url().slice(0,-5)
        await p.getByText(src.release+'.jar',{exact:false}).first().waitFor()
        return {p,path,choose:button(p,'Choose its file')}
    }
    const builds=[]
    await serve(env,async()=>{
        const [a,b]=releases
        const first=await prepare(a)
        archive(jar,a)
        await first.choose.click()
        await ready3d(first.p)
        const second=await prepare(b)
        await shot(second.p,'version-needed')
        await button(second.p,'← Back').focus()
        await second.p.keyboard.press('Tab')
        assert.ok(await second.choose.evaluate(b=>b===document.activeElement && b.matches(':focus-visible')))
        await second.p.keyboard.press('Enter')
        await second.p.getByRole('alert').filter({hasText:/1\.21\.1/}).waitFor()
        await shot(second.p,'version-mismatch')
        assert.equal(await second.p.evaluate(()=>document.documentElement.scrollWidth>innerWidth||document.documentElement.scrollHeight>innerHeight),false)
        assert.equal(existsSync(cache(b)),false)
        assert.ok(existsSync(cache(a)))
        assert.equal((await second.p.request.get(second.path+'/models')).status(),409)
        archive(jar,b)
        await second.choose.click()
        await ready3d(second.p)
        const pictures=new Set()
        for(const [i,{p,path}] of [first,second].entries()){
            const src=releases[i]
            const receipt=await store(p)
            assert.equal(savedVersion(db,receipt.token),src.version)
            const totals=await report(p,path)
            assert.equal(totals.items[0].name,src.name+' Stone')
            await button(p,'Materials').click()
            await list(p,{[src.name+' Stone']:27})
            pictures.add(await p.locator('.item-rows img').first().getAttribute('src'))
            builds.push({src,receipt,totals})
        }
        assert.equal(pictures.size,2)
        assert.notDeepEqual(builds[0].totals.resources,builds[1].totals.resources)
        assert.equal((await first.p.request.get(origin+'/api/java/5142/game')).status(),400)
        await Promise.all([first.p.close(),second.p.close()])
        console.log('Concurrent windows kept distinct versions, textures, names, recipes and build headers')
    })
    rmSync(folder,{recursive:true})
    rmSync(jar)
    await serve(env,async()=>{
        const page=await pageFor()
        for(const {src,receipt,totals} of builds.toReversed()){
            const path=await edit(page,receipt.name)
            await ready3d(page)
            assert.deepEqual(await report(page,path),totals)
            const updated=await store(page)
            assert.equal(savedVersion(db,updated.token),src.version)
            await button(page,'Library').click()
        }
        await page.close()
        console.log('Both builds restored and resaved with the original versions after offline restart')
    })
    copyFileSync(cache(releases[0]),cache(releases[1]))
    await serve(env,async()=>{
        const page=await pageFor()
        await button(page,builds[1].receipt.name).click()
        await page.getByText(/cached game files are unreadable/).waitFor()
        await page.getByText('26.4.1.jar',{exact:false}).first().waitFor()
        await button(page,'← Back').click()
        await button(page,builds[0].receipt.name).click()
        await ready3d(page)
        await page.close()
        console.log('A swapped cache prompted for its own JAR without breaking its neighbor')
    })
}).catch(error=>{console.error(error);process.exitCode=1})
