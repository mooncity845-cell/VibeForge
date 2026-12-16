'use strict';
const fs=require('node:fs');
const path=require('node:path');
const src=fs.readFileSync(path.join(__dirname,'VibeForge.lua'),'utf8');
const xml='<?xml version="1.0" encoding="utf-8"?>\n<roblox version="4"><External>null</External><External>nil</External><Item class="Script" referent="RBX0"><Properties><string name="Name">VibeForge</string><bool name="Disabled">false</bool><ProtectedString name="Source"><![CDATA['+src.replaceAll(']]>',']]]]><![CDATA[>')+']]></ProtectedString></Properties></Item></roblox>\n';
fs.writeFileSync(path.join(__dirname,'VibeForge.rbxmx'),xml);
