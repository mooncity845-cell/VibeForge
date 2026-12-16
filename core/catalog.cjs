'use strict';
const v={type:'array',items:{type:'number'},minItems:3,maxItems:3};
const str={type:'string'};
const num={type:'number'};
const schema=(properties,required=[])=>({type:'object',properties,required,additionalProperties:false});
const tool=(name,description,inputSchema,write=true)=>({name,description,inputSchema,annotations:{readOnlyHint:!write,destructiveHint:false,openWorldHint:false}});
const tools=[
  tool('studio_status','Check if VibeForge plugin is paired and writes have been authorized.',schema({}),false),
  tool('inspect_scene','Inspect top-level Workspace objects and Forge groups. Does not read scripts.',schema({}),false),
  tool('audit_scene','Count scene descendant classes and flag unanchored generated parts.',schema({}),false),
  tool('create_building','Generate a procedural architectural building with real slabs, framed glass, pillars, an open entrance and canopies. Origin is ground center, studs.',schema({name:str,style:{enum:['modern','tropical','industrial']},origin:v,width:num,depth:num,floors:{type:'integer'},floorHeight:num})),
  tool('create_road','Generate a straight asphalt road along Z with sidewalks, curbs and lane markings.',schema({origin:v,length:num,width:num})),
  tool('create_parts','Create a grouped custom 3D model from up to 200 native Roblox parts; positions are world coordinates.',schema({name:str,parts:{type:'array',maxItems:200,items:schema({name:str,position:v,size:v,rotation:v,color:v,material:str,shape:{enum:['Block','Ball','Cylinder','Wedge']},transparency:num,collidable:{type:'boolean'}},['position','size'])}},['name','parts'])),
  tool('create_animation','Create a KeyframeSequence draft inside the Forge folder. Use actual rig joint part names; poses have local rotations in degrees, optional local offset. Publish/test manually.',schema({name:str,loop:{type:'boolean'},frames:{type:'array',maxItems:50,items:schema({time:num,poses:{type:'array',maxItems:30,items:schema({name:str,rotation:v,position:v,parent:str},['name','rotation'])}},['time','poses'])}},['name','frames'])),
  tool('create_vfx','Create a native particle emitter with preset sparks, smoke or magic at a world position.',schema({name:str,position:v,preset:{enum:['sparks','smoke','magic']},rate:num,color:v},['position','preset'])),
  tool('create_sound','Attach an existing Roblox audio asset by numeric asset ID at a world position. Does not generate music or bypass asset permissions.',schema({name:str,position:v,assetId:{type:'string',pattern:'^[0-9]+$'},volume:num,loop:{type:'boolean'}},['position','assetId'])),
  tool('create_script','Create a disabled server Script or LocalScript in the Forge folder; no execution. Review and enable manually.',schema({name:str,kind:{enum:['Script','LocalScript','ModuleScript']},source:{type:'string',maxLength:20000}},['name','kind','source'])),
];
module.exports={tools};
