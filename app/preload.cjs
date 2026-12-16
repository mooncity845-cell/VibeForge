'use strict';
const {contextBridge,ipcRenderer}=require('electron');
const invoke=(name,...args)=>ipcRenderer.invoke('vf:'+name,...args);
contextBridge.exposeInMainWorld('forge',{
 boot:()=>invoke('boot'), chooseProject:()=>invoke('project'), detect:()=>invoke('detect'),
 selectExecutable:(id)=>invoke('executable',id), docs:(id)=>invoke('docs',id),
 run:(payload)=>invoke('run',payload), stop:()=>invoke('stop'),
 bridge:()=>invoke('bridge'), installPlugin:()=>invoke('plugin'), setupMcp:(id)=>invoke('mcp',id),
 save:(state)=>invoke('save',state), copy:(text)=>invoke('copy',text),
 onEvent:(fn)=>{const handler=(_e,data)=>fn(data);ipcRenderer.on('vf:event',handler);return()=>ipcRenderer.removeListener('vf:event',handler);}
});
