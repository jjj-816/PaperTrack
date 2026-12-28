<script setup lang="ts">
import {ref,computed,onMounted,nextTick} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import {LayoutDashboard,BookOpen,Layers,Images,Archive,Settings,Search,FolderOpen,Star,Plus,ChevronRight,ChevronLeft,FileText,RefreshCw,Check,PenLine,X,Copy,ArrowUpRight,History,Image as Photo} from 'lucide-vue-next'
import {art} from './art'
import Preview from './Preview.vue'
type Asset={path:string,missing:boolean,time:number,size:number}
type V={id:number,kind:string,num:number,name:string,note:string,chapter:string,current:boolean,star:boolean,status:string,files:Asset[],used:number,preferred:string}
type Data={library:{versions:V[],no_watch:boolean,no_open:boolean},path:string,backups:string[]}
const data=ref<Data>(),page=ref(0),selected=ref(0),chapter=ref(''),stars=ref(false),q=ref(''),bulk=ref<number[]>([]),busy=ref(false),msg=ref(''),err=ref(''),mode=ref(''),dlg=ref<HTMLDialogElement>(),edit=ref(''),kind=ref(''),ch=ref(''),use=ref(false),attach=ref(0),target=ref(0),search=ref<HTMLInputElement>(),pair=ref<number[]>([]),zoom=ref(false),archiveIds=ref<number[]>([]),backup=ref('')
const nav=['工作台','论文章节','汇总论文','插图管理','归档管理','设置'],icons=[LayoutDashboard,BookOpen,Layers,Images,Archive,Settings],landscape=art()
const files=(v:V)=>v.files.map(f=>f.path.split('/').pop()!).join(' · ')
const time=(v:V)=>Math.max(...v.files.map(f=>f.time))
const date=(v:V)=>new Date(time(v)).toLocaleString('sv-SE').slice(0,16)
const ext=(f:Asset)=>f.path.split('.').pop()!.toUpperCase()
const formats=(v:V)=>[...new Set(v.files.map(ext))].join(' / ')
const key=(v:V)=>v.kind+':'+v.name
const match=(v:V)=>[v.name,v.note,files(v),v.chapter,'V'+v.num].join(' ').toLowerCase().includes(q.value.toLowerCase().trim())
const all=computed(()=>data.value?.library.versions||[])
const byId=(i:number)=>all.value.find(v=>v.id===i)!
const active=computed(()=>all.value.filter(v=>v.status==='active').sort((a,b)=>b.num-a.num))
const pending=computed(()=>all.value.filter(v=>v.status==='pending').reverse())
const missing=computed(()=>active.value.filter(v=>v.files.some(f=>f.missing)))
function chapterOrder(title:string){
 const part=title.match(/^第([0-9一二三四五六七八九十百千零〇两]+)章/)?.[1]
 if(!part)return Number.MAX_SAFE_INTEGER
 if(/^\d+$/.test(part))return Number(part)
 let total=0,digit=0
 for(const c of part){
   const unit=({十:10,百:100,千:1000} as Record<string,number>)[c]
   if(unit){total+=(digit||1)*unit;digit=0}
   else digit=c==='两'?2:Math.max(0,'零一二三四五六七八九'.indexOf(c))
 }
 return total+digit
}
const chapters=computed(()=>[...new Set(active.value.flatMap(v=>[v.chapter,v.kind==='doc'?v.name:'']).filter(Boolean))].sort((a,b)=>chapterOrder(a)-chapterOrder(b)||a.localeCompare(b,'zh',{numeric:true})))
const project=computed(()=>data.value?.path.split('/').pop()?.replace(/^PaperTrack Library$/,'我的论文')||'我的论文')
const sortKey=(v:V)=>v.kind==='doc'?String(chapters.value.indexOf(v.name)).padStart(8,'0')+v.name:v.name
const groups=computed(()=>[...new Set(active.value.map(key))].map(k=>active.value.find(v=>key(v)===k&&v.current)||active.value.find(v=>key(v)===k)!).sort((a,b)=>sortKey(a).localeCompare(sortKey(b),'zh',{numeric:true})))
const full=computed(()=>groups.value.find(v=>v.kind==='full'))
const focus=computed(()=>page.value===2?full.value:groups.value.find(v=>key(v)===keySafe(byId(selected.value))))
const keySafe=(v?:V)=>v?key(v):''
const item=computed(()=>byId(target.value))
const history=computed(()=>active.value.filter(v=>key(v)===keySafe(focus.value)))
const rows=computed(()=>(page.value===4?all.value.filter(v=>v.status==='archive').sort((a,b)=>time(b)-time(a)):history.value).filter(v=>(!stars.value||v.star)&&match(v)))
const cards=computed(()=>groups.value.filter(v=>v.kind===(page.value===3?'fig':'doc')&&(!chapter.value||v.chapter===chapter.value)&&(!stars.value||v.star)&&match(v)))
function syncZoom(e:MouseEvent){
 const el=e.currentTarget as HTMLElement
 const box=el.getBoundingClientRect()
 const x=(e.clientX-box.left)/box.width,y=(e.clientY-box.top)/box.height
 dlg.value?.querySelectorAll('.zoom.large').forEach(p=>{p.scrollLeft=(p.scrollWidth-p.clientWidth)*x;p.scrollTop=(p.scrollHeight-p.clientHeight)*y})
}
const historyCount=(v:V)=>active.value.filter(x=>key(x)===key(v)).length
const recent=computed(()=>groups.value.slice().sort((a,b)=>Math.max(b.used,time(b))-Math.max(a.used,time(a))).slice(0,6))
const choices=computed(()=>groups.value.filter(v=>v.kind===kind.value))
const results=computed(()=>all.value.filter(v=>['active','archive'].includes(v.status)&&match(v)).slice(0,25))
const proposed=computed(()=>active.value.filter(v=>v.kind==='fig'&&v.name===edit.value))
function go(n:number,v?:V){page.value=n;selected.value=v?.id||0;chapter.value='';q.value='';stars.value=false;bulk.value=[];window.scrollTo(0,0)}
function visit(v:V){if(v.status==='archive'){go(4);q.value=v.name}else go(v.kind==='fig'?3:v.kind==='full'?2:1,v)}
let timer:number
function toast(t:string){msg.value=t;clearTimeout(timer);timer=window.setTimeout(()=>msg.value='',5000)}
const api=(op:string,args:object={})=>invoke<any>('api',{a:{op,...args}})
const refresh=async()=>{data.value=await api('state')}
function close(){dlg.value?.close();mode.value='';err.value=''}
function show(m:string,v?:V){mode.value=m;err.value='';target.value=v?.id||0;edit.value=v?.note||'';zoom.value=false;attach.value=0;use.value=false;ch.value=v?.chapter||'';kind.value=v?.kind||'doc'
 if(m==='确认归属'||m==='修改名称')edit.value=v!.name
 if(m==='新增插图'){kind.value='fig';ch.value=chapter.value}
 if(m==='导入完整稿'){kind.value='full';edit.value='汇总论文'}
 if(m==='编辑章节')edit.value=v!.chapter
 if(m==='插图对比')pair.value=[history.value[1].id,history.value[0].id]
 nextTick(()=>{if(!dlg.value?.open)dlg.value?.showModal()})
}
async function run(op:string,args:object={},message=''){
 if(busy.value)return
 busy.value=true;err.value=''
 try{
 let out=await api(op,args)
 if(['attach','import','switch'].includes(op)&&!out)return
 if(op==='switch')go(0)
 await refresh()
 close();bulk.value=[]
 if(op==='adopt'||op==='archive'||op==='unarchive')bulk.value=[]
 if(['confirm','import','new','attach'].includes(op)&&out){
 const v=byId(out);visit(v)
 if(op==='new'&&!data.value!.library.no_open){try{await api('open',{id:v.id,index:preferred(v)})}catch{message='版本已创建，请在所在文件夹中打开'}}
 }
 if(op==='restore'||op==='backup')message='已保存至 '+out
 if(message)toast(message)
 }catch(e){err.value=String(e);if(!mode.value)toast(err.value)}
 finally{busy.value=false}
}
function preferred(v:V){
 for(let fmt of ['VSDX','SVG','DOCX','DOC','PDF','PNG','JPG','JPEG','MD']){
 const j=v.files.findIndex(f=>f.path===v.preferred&&!f.missing)
 if(j>=0)return j
 const i=v.files.findIndex(f=>ext(f)===fmt&&!f.missing)
 if(i>=0)return i
 }return 0
}
function openFile(v:V,index=preferred(v)){run('open',{id:v.id,index})}
function locate(v:V,index=preferred(v)){run('show',{id:v.id,index})}
function create(v:V){run('new',{id:v.id},'已新建并采用，原版本已保留')}
function archive(ids:number[]){archiveIds.value=ids;show('归档版本')}
function submit(){run(mode.value==='确认归属'?'confirm':'import',{id:target.value,kind:kind.value,name:edit.value,chapter:ch.value,attach:attach.value,use:use.value},'文件已登记')}
let polling=false
onMounted(async()=>{
 try{await refresh()}catch(e){err.value=String(e)}
 window.addEventListener('keydown',e=>{if(e.ctrlKey&&e.key==='k'&&!mode.value){e.preventDefault();search.value?.focus()}if(e.key==='Escape'&&!mode.value)q.value=''})
 setInterval(async()=>{if(polling||busy.value||mode.value||!data.value||data.value.library.no_watch)return
 polling=true;try{const r=await api('poll');if(r&&!busy.value&&r.path===data.value?.path)data.value=r}catch(e){toast(String(e))}finally{polling=false}},2000)
})
</script>
<template>
<aside>
<div class="brand row"><img src="./logo.svg" alt="" width="36" height="36">PaperTrack</div>
<button class="project row" @click="run('folder')" :title="data?.path"><BookOpen/><span class="clip">{{project}}</span><ArrowUpRight style="margin-left:auto"/></button>
<small>项目空间</small>
<button v-for="(n,i) in nav.slice(0,5)" :class="{active:page===i}" @click="go(i)"><component :is="icons[i]"/>{{n}}<span v-if="!i&&pending.length" class="tag amber">{{pending.length}}</span></button>
<div class="bottom"></div>
<button @click="run('scan',{},'已重新扫描项目目录')"><RefreshCw/>重新扫描</button>
<button :class="{active:page===5}" @click="go(5)"><Settings/>设置</button>
</aside>
<main v-if="data">
<header><div class="row"><span class="muted clip">{{project}}</span><ChevronRight/>{{nav[page]}}</div>
<div class="row"><label class="search row"><Search/><input type="search" v-model="q" ref="search" placeholder="搜索文件、备注或版本"><kbd>Ctrl K</kbd></label><span class="muted" :title="data.path">{{data.library.no_watch?'监听已关':'● 本地监听中'}}</span></div></header>
<section>
<div v-if="q.trim()&&page!==4" class="panel searchResults"><div class="head row between"><h2>搜索结果</h2><button class="icon" @click="q=''"><X/></button></div>
<button v-for="v in results" class="event" @click="q='';show('文件详情',v)"><span class="grow clip">{{v.name}} · V{{v.num}}　{{files(v)}}</span><span class="tag gray">{{v.status==='archive'?'归档':date(v)}}</span></button><p v-if="!results.length" class="head muted">没有找到对应文件</p></div>
<div class="row between title"><div class="row"><button class="btn" v-if="selected&&page!==2" @click="go(page)"><ChevronLeft/>返回</button><h1>{{focus?.name||nav[page]}}</h1><button v-if="focus&&page!==2" class="icon" title="修改名称" @click="show('修改名称',focus)"><PenLine/></button></div>
<button v-if="focus" class="primary" @click="create(focus)"><Copy/>新建版本</button>
<button v-else-if="page<4&&page>0" class="primary" @click="show(['','新增文档','导入完整稿','新增插图'][page])"><Plus/>{{['','新增文档','导入完整稿','新增插图'][page]}}</button>
<button v-else-if="page===4" class="btn" @click="run('folder',{folder:'archive'})"><FolderOpen/>归档目录</button>
<button v-else-if="!page&&full" class="primary" @click="create(full)"><Copy/>新建完整稿版本</button></div>
<template v-if="page===0">
<div class="hero" v-if="full"><span v-html="landscape"></span><div><div class="row"><Layers/>{{full.current?'当前完整稿':'完整稿 · 待采用'}} <span class="tag">V{{full.num}}</span></div>
<h2 class="clip" style="max-width:78%;font-size:23px">{{files(full).split(' · ')[0].replace(/\.[^.]+$/,'').replace(/[_ -]V\d+$/i,'')}}</h2><p class="clip muted" style="max-width:68%">{{full.note||formats(full)+'　·　'+historyCount(full)+' 个版本'}}　·　{{date(full)}}</p>
<div class="row" style="margin-top:20px"><button v-if="full.current" class="primary" @click="openFile(full)"><PenLine/>打开编辑</button><button class="btn" @click="go(2)"><History/>版本历史</button><button class="btn" @click="locate(full)" title="定位文件"><FolderOpen/></button></div></div></div>
<div v-else class="hero"><span v-html="landscape"></span><div><h2>从一份文稿开始</h2><p class="muted">打开已有论文目录，或导入第一份完整稿。</p><div class="row" style="margin-top:18px"><button class="primary" @click="run('switch')"><FolderOpen/>选择论文目录</button><button class="btn" @click="show('导入完整稿')">导入完整稿</button></div></div></div>
<div class="grid"><div class="panel"><div class="head row between"><h2>最近使用</h2><small>按打开及修改时间排序</small></div>
<p v-if="!recent.length" class="empty">导入文档或插图后，这里会显示最近使用的版本。</p><button class="recent" v-for="v in recent" @click="visit(v)"><span class="tile" :class="{purple:v.kind==='fig',blue:v.kind==='doc'}"><component :is="v.kind==='fig'?Photo:FileText"/></span><span class="grow"><b>{{v.name}}　<span class="tag gray">V{{v.num}}</span></b><span class="clip muted">{{v.note||files(v)}}</span></span><small>{{date(v).slice(5)}}</small><ChevronRight/></button></div>
<div class="col"><div class="panel"><div class="head row between"><h2>待确认文件</h2><span class="tag amber">{{pending.length}}</span></div>
<div v-if="!pending.length" class="empty"><Check/> 暂无待确认文件<p>在项目目录中复制或新增文件后，来这里确认归属。</p></div>
<div class="queue"><div v-for="v in pending" class="hist"><b>{{files(v)}}</b><p class="muted">{{v.name}} · {{date(v)}}</p><div class="row"><button class="link" @click="show('确认归属',v)">确认归属</button><button class="link" @click="locate(v)">定位</button><button class="link" @click="run('ignore',{id:v.id})">忽略</button></div></div></div></div>
<div v-if="missing.length" class="panel head"><h3>文件缺失 · {{missing.length}}</h3><button v-for="v in missing" class="link" @click="show('文件详情',v)">{{v.name}} V{{v.num}}</button></div>
<div class="panel head"><h3>常用操作</h3><div class="shortcuts"><button @click="show('新增文档')"><FileText/>新增文档</button><button @click="show('新增插图')"><Photo/>新增插图</button><button @click="run('folder',{folder:'copy'})"><FolderOpen/>单章排版副本</button></div></div>
</div></div>
</template>
<template v-else-if="page===5">
<div class="panel head col"><div class="row between"><h2>论文目录</h2><button class="btn" @click="run('switch')"><FolderOpen/>切换目录</button></div><div class="box">{{data.path}}</div>
<label><input type="checkbox" :checked="!data.library.no_watch" @change="run('settings',{watch:data.library.no_watch,auto:!data.library.no_open})"> 自动监听文件变化</label>
<label><input type="checkbox" :checked="!data.library.no_open" @change="run('settings',{watch:!data.library.no_watch,auto:data.library.no_open})"> 新建后使用默认程序打开</label>
<p class="muted">新建版本复制全部同版文件，按「名称_V序号」命名。直接保存只更新当前文件。首次建库按修改时间暂选采用版，可在版本历史中更改。</p></div>
<div class="panel head col" v-if="all.some(v=>v.status==='ignored')"><h2>已忽略的文件</h2><div class="row between" v-for="v in all.filter(x=>x.status==='ignored')"><span class="grow clip">{{files(v)}}</span><button class="btn" @click="run('revisit',{id:v.id},'已放回工作台待确认列表')">重新确认</button></div></div>
<div class="panel head col"><div class="row between"><h2>本地备份</h2><button class="primary" @click="show('完整备份')">创建备份</button></div>
<p class="muted">备份包括当前目录的文件和数据库，保存在 .papertrack/backups。恢复会在当前目录旁创建独立副本。</p>
<div v-for="b in data.backups" class="row between">{{b}}<button class="btn" @click="backup=b;show('恢复备份')">恢复到新目录</button></div></div>
</template>

<template v-else-if="focus||page===4">
<div v-if="focus" class="panel head" :class="{split:focus.kind==='fig'}">
<button v-if="focus.kind==='fig'" @click="show('放大预览',focus)"><Preview :v="focus"/></button>
<div class="col"><div class="row"><span class="tag">{{focus.current?'当前采用':'尚未采用'}} · V{{focus.num}}</span><small>{{date(focus)}}</small></div>
<h3>{{focus.note||files(focus)}}</h3>
<div v-for="(f,j) in focus.files" class="row"><span class="tag gray">{{ext(f)}}</span><span class="grow clip" :title="f.path">{{f.path.split('/').pop()}}</span><span v-if="f.missing" class="tag amber">缺失</span><template v-else><button v-if="focus.kind==='fig'&&['VSDX','SVG'].includes(ext(f))" class="link" @click="run('preferred',{id:focus.id,index:j})">{{focus.preferred===f.path?'✓ 论文用图':'设为用图'}}</button><button v-if="focus.current" class="link" @click="openFile(focus,j)">打开</button><button class="icon" title="定位文件" @click="locate(focus,j)"><FolderOpen/></button></template></div>
<div class="row wrap"><button v-if="focus.current" class="primary" @click="openFile(focus)"><PenLine/>打开编辑</button><button v-else class="primary" @click="run('adopt',{id:focus.id})">采用该版</button>
<button v-if="page===2" class="btn" @click="run('folder',{folder:'copy'})">单章排版副本</button>
<button v-if="page===3" class="btn" @click="show('编辑章节',focus)">{{focus.chapter||'指定章节'}}<PenLine/></button><button v-if="page===3" class="btn" @click="run('attach' ,{attach:focus.id})">追加格式</button><button v-if="page===3&&history.length>1" class="btn" @click="show('插图对比')">版本对比</button>
</div></div></div>
<div class="panel"><div class="head row between"><h2>{{page===4?'已归档':'版本历史'}}　<small>{{rows.length}} 个版本</small></h2>
<div class="row"><button v-if="bulk.length" class="btn" @click="archive(bulk.slice())">归档所选 ({{bulk.length}})</button><button class="link" @click="stars=!stars"><Star :fill="stars?'currentColor':'none'"/>仅看星标</button></div></div>
<div v-for="v in rows" :key="v.id" class="hist row"><input v-if="page!==4&&!v.current" type="checkbox" v-model="bulk" :value="v.id" aria-label="选中归档">
<div class="grow"><div class="row"><b>{{v.name}} · V{{v.num}}</b><span v-if="v.current" class="tag">当前采用</span><span v-if="v.files.some(f=>f.missing)" class="tag amber">文件缺失</span><button class="icon" title="切换星标" @click="run('star',{id:v.id})"><Star :fill="v.star?'#efb842':'none'" :color="v.star?'#d99a1c':'#83928e'"/></button></div>
<p class="clip" :title="files(v)">{{v.note||files(v)}}</p><small>{{date(v)}}　{{formats(v)}}</small></div>
<div class="row"><button class="link" @click="show('文件详情',v)">详情</button><button class="link" @click="show('修改备注',v)">备注</button>
<button v-if="page===4" class="btn" @click="run('unarchive',{ids:[v.id]},'已放回工作目录')">取消归档</button>
<template v-else-if="!v.current"><button class="btn" @click="run('adopt',{id:v.id},'已更新当前采用版')">采用</button><button class="btn" @click="archive([v.id])">归档</button></template></div></div>
<p class="empty" v-if="!rows.length">暂无符合条件的版本</p></div>
</template>
<template v-else>
<div v-if="page===3" class="tabs row"><button v-for="n in ['',...chapters]" :class="{active:chapter===n}" @click="chapter=n">{{n||'全部插图'}}</button></div>
<div v-if="page===3" class="gallery"><button v-for="v in cards" :key="v.id" class="panel card" @click="visit(v)"><Preview :v="v"/><div class="row between"><h3 class="clip">{{v.name}}</h3><span class="tag">{{v.current?'采用':'备选'}} V{{v.num}}</span></div><p class="clip muted">{{v.note||files(v)}}</p><small>{{formats(v)}}</small></button></div>
<div v-else class="panel"><div class="head row between"><h2>独立文档</h2><small>{{cards.length}} 个文档</small></div>
<button class="recent" v-for="v in cards" @click="visit(v)"><span class="tile blue"><FileText/></span><span class="grow"><b>{{v.name}}</b><span class="clip muted">{{v.note||files(v)}}</span></span><span class="tag">{{v.current?'采用':'备选'}} V{{v.num}}</span><small>{{date(v)}}</small><ChevronRight/></button></div>
<div v-if="!cards.length" class="empty">暂无文件</div>
</template>
</section></main>
<main v-else class="head">{{err||'正在读取本地项目…'}}</main>
<dialog ref="dlg" @cancel.prevent="!busy&&close()" :class="{wide:['插图对比','放大预览'].includes(mode)}">
<div class="row between head"><h2>{{mode}}</h2><button class="icon" @click="close()" :disabled="busy"><X/></button></div>
<div v-if="mode==='文件详情'&&item" class="col"><h3>{{item.name}} · V{{item.num}}</h3>
<Preview v-if="item.kind==='fig'" :v="item"/>
<div class="box row" v-for="(f,j) in item.files"><span class="grow">{{f.path}}<br><small>{{f.missing?'文件缺失':Math.ceil(f.size/1024)+' KB'}}</small></span><button v-if="!f.missing" class="icon" @click="locate(item,j)"><FolderOpen/></button></div>
<div class="row wrap"><button class="btn" @click="visit(item);close()">查看列表</button><button v-if="item.status==='active'" class="primary" @click="create(item)">从此版新建</button><button v-if="item.status==='archive'" class="btn" @click="run('unarchive',{ids:[item.id]})">取消归档</button><button v-if="item.kind==='fig'&&item.status==='active'" class="btn" @click="run('attach',{attach:item.id})">追加格式</button></div></div>
<div v-else-if="mode==='插图对比'" class="split"><div v-for="(_,j) in pair"><select v-model="pair[j]"><option v-for="v in history" :value="v.id">V{{v.num}} · {{date(v)}}</option></select><div class="zoom" @mousemove="syncZoom" @click="zoom=!zoom" :class="{large:zoom}"><Preview :v="byId(pair[j])"/></div><p class="muted">{{files(byId(pair[j]))}}</p></div></div>
<div v-else-if="mode==='放大预览'&&item" class="zoom" @mousemove="syncZoom" @click="zoom=!zoom" :class="{large:zoom}"><Preview :v="item"/></div>
<template v-else-if="['新增文档','新增插图','导入完整稿','确认归属'].includes(mode)">
<div class="col"><div v-if="item" class="box">{{files(item)}}</div>
<label v-if="mode==='确认归属'&&kind!=='fig'">文件类型<select v-model="kind" @change="edit=kind==='full'?'汇总论文':item.name"><option value="full">完整稿</option><option value="doc">独立文档</option></select></label>
<label v-if="kind!=='full'">名称 · 输入新名称或选择已有项目<input v-model="edit" list="choices" maxlength="90" @input="attach=0" :placeholder="kind==='fig'?'例如 图3.1':'例如 第三章'"><datalist id="choices"><option v-for="v in choices" :value="v.name"/></datalist></label>
<label v-if="kind==='fig'">所属章节<input list="chapter-options" v-model="ch" placeholder="输入章节名称或从已有章节选择"><datalist id="chapter-options"><option v-for="c in chapters" :value="c"/></datalist></label>
<label v-if="kind==='fig'&&proposed.length">版本处理<select v-model="attach"><option :value="0">作为新版本</option><option v-for="v in proposed" :value="v.id">追加到 V{{v.num}} · {{date(v)}}</option></select></label>
<label v-if="!attach&&choices.some(v=>v.name===edit)"><input type="checkbox" v-model="use"> 设为当前采用版（默认保留为备选）</label>
<p class="muted">{{mode==='确认归属'?'只记录归属，文件保留在原位置。':kind==='fig'?'可同时选择同一版的 PNG、SVG 和 Visio，文件将复制到项目。':'选择的文档将复制到项目中。'}} 同名文件不会被覆盖。</p>
<button class="primary" @click="submit" :disabled="busy||!edit.trim()">{{mode==='确认归属'?'确认':'选择文件并导入'}}</button></div></template>
<template v-else-if="mode==='归档版本'"><p>将 {{archiveIds.length}} 个版本及其同版文件移至「90 归档文档」，可随时取消归档。</p><footer><button class="btn" @click="close">取消</button><button class="primary" @click="run('archive',{ids:archiveIds},'已归档')">确认归档</button></footer></template>
<template v-else-if="mode==='编辑章节'"><input v-model="edit" maxlength="90" placeholder="输入新章节或选择已有章节" list="edit-chapters"><datalist id="edit-chapters"><option v-for="c in chapters" :value="c"/></datalist><footer><button class="primary" @click="run('chapter',{id:target,chapter:edit})">保存</button></footer></template>
<template v-else-if="mode==='修改备注'||mode==='修改名称'"><textarea v-model="edit" rows="3" maxlength="300"></textarea><small v-if="mode==='修改名称'">仅修改软件内的名称，磁盘文件名不变。</small><footer><button class="primary" @click="run(mode==='修改备注'?'note':'rename',{id:target,note:edit,name:edit})">保存</button></footer></template>
<template v-else-if="mode==='完整备份'||mode==='恢复备份'"><p>{{mode==='完整备份'?'请先关闭正在编辑的文件。备份包含所有辅助文件，可能需要几分钟。':'将备份恢复为独立项目，当前目录不变。'}}</p><footer><button :disabled="busy" class="primary" @click="run(mode==='完整备份'?'backup':'restore',{backup})">{{busy?'处理中…':'确认'}}</button></footer></template>
<p class="error" v-if="err">{{err}}</p></dialog>
<div v-if="msg||busy" id="toast">{{busy?'处理中…':msg}}</div>
</template>
