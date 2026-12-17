const fs = require('node:fs');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {getDefaultConfig} = require('@react-native/metro-config');
const {runBuild,mergeConfig} = require('metro');
const systems={darwin:'osx-bin',linux:'linux64-bin',win32:'win64-bin'};
const hermesc=path.join(__dirname,'node_modules/hermes-compiler/hermesc',systems[process.platform],
    process.platform==='win32'?'hermesc.exe':'hermesc');
async function bundle(platform){
  if(!['android','ios'].includes(platform)) throw new Error("Choose ios or android");
  const dir=path.join(__dirname,'assets',platform);
  fs.mkdirSync(dir,{recursive:true});
  const config=mergeConfig(await getDefaultConfig(__dirname),{watchFolders:[__dirname],maxWorkers:2,resolver:{useWatchman:false}});
  const result=await runBuild(config,{entry:'index.js',platform,dev:false,minify:true,sourceMap:false});
  const src=path.join(__dirname,'assets',platform+'.js');
  fs.writeFileSync(src,result.code);
  const output=path.join(dir,platform==='android'?'index.android.bundle':'main.jsbundle');
  execFileSync(hermesc,['-O','-Wno-undefined-variable','-emit-binary','-out',output,src],{stdio:'inherit'});
  console.log(platform+' HBC bytes '+fs.statSync(output).size);
}
(async()=>{
  const selected=process.argv.slice(2);
  for (const target of selected.length?selected:['android','ios']) await bundle(target);
})().catch(e=>{console.error(e);process.exitCode=1});
