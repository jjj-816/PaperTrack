<script setup lang="ts">
import {ref,watchEffect,onMounted,onUnmounted} from 'vue'
import {invoke} from '@tauri-apps/api/core'
const props=defineProps<{v:{id:number,files:{path:string,missing:boolean,time:number}[]}}>()
const host=ref<HTMLElement>(),visible=ref(false),url=ref('')
let observer:IntersectionObserver
onMounted(()=>{observer=new IntersectionObserver(items=>visible.value=items[0].isIntersecting,{rootMargin:'160px'});observer.observe(host.value!)})
onUnmounted(()=>observer?.disconnect())
watchEffect(cleanup=>{
 const v=props.v
 url.value=''
 if(!visible.value||!v)return
 let index=-1,mime=''
 for(const fmt of ['png','jpg','jpeg','svg']){
 index=v.files.findIndex(f=>!f.missing&&f.path.toLowerCase().endsWith('.'+fmt))
 if(index>=0){mime='image/'+(fmt==='svg'?'svg+xml':fmt==='jpg'?'jpeg':fmt);break}
 }
 if(index<0)return
 let valid=true,blob=''
 cleanup(()=>{valid=false;if(blob)URL.revokeObjectURL(blob)})
 invoke<ArrayBuffer>('preview',{id:v.id,index}).then(buf=>{
 if(valid){blob=URL.createObjectURL(new Blob([buf],{type:mime}));url.value=blob}
 }).catch(()=>{})
})
</script>
<template><div ref="host" class="thumb"><img v-if="url" :src="url" alt="插图预览" @error="url=''"><span v-else>暂无预览</span></div></template>
