const {execFile}=require('node:child_process')
const {promisify}=require('node:util')

// group all Chrome renderer processes together and include the native server
async function processMemory(cdp,server){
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
    return Object.fromEntries(Object.entries(sum).map(([k,v])=>[k,Math.round(v/1024)]))
}
module.exports={processMemory}
