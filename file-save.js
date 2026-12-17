function toBlob(canvas,type){return new Promise((resolve,reject)=>canvas.toBlob(blob=>blob?resolve(blob):reject(Error('图片生成失败，请重试')),type));}
function tauriInvoke(){return typeof window!=='undefined'?window.__TAURI__?.core?.invoke||null:null;}
function blobToBase64(blob){
  return new Promise((resolve,reject)=>{
    const reader=new FileReader();
    reader.onload=()=>{
      const raw=String(reader.result||'');
      const idx=raw.indexOf(',');
      resolve(idx>=0?raw.slice(idx+1):raw);
    };
    reader.onerror=()=>reject(reader.error||Error('文件读取失败，请重试'));
    reader.readAsDataURL(blob);
  });
}
export class FileSave {
  constructor(){this.last=null;const label=document.querySelector('#png-btn span');if(label)label.textContent='PNG';}
  imageLabel(){return 'PNG';}
  download(blob,name){
    const invoke=tauriInvoke();
    if(invoke){
      return (async()=>{
        const dataBase64=await blobToBase64(blob);
        const path=await invoke('save_file',{defaultName:name,dataBase64});
        if(!path){
          this.last={kind:'file',channel:'tauri-dialog',confirmed:false,cancelled:true,bytes:blob.size};
          return {message:'已取消保存',cancelled:true};
        }
        this.last={kind:'file',channel:'tauri-dialog',confirmed:true,path,bytes:blob.size};
        return {message:'已保存文件',path};
      })();
    }
    const url=URL.createObjectURL(blob),anchor=document.createElement('a');
    anchor.href=url;anchor.download=name;document.body.append(anchor);
    try{anchor.click();}finally{anchor.remove();setTimeout(()=>URL.revokeObjectURL(url),60000);}
    this.last={kind:'file',channel:'browser-download',confirmed:false,bytes:blob.size};
    return {message:'已发起文件下载'};
  }
  async image(canvas,name){
    this.last={kind:'image',stage:'preparing'};
    const result=await this.download(await toBlob(canvas,'image/png'),name);
    this.last={...this.last,kind:'image',format:'png',stage:result.cancelled?'cancelled':'requested',width:canvas.width,height:canvas.height};
    return {message:result.cancelled?result.message:result.message.replace('文件','图片'),cancelled:result.cancelled,path:result.path};
  }
  errorMessage(error){if(error?.name==='AbortError')return '已取消保存';return typeof error==='string'?error:error?.message||'保存失败，请重试';}
  getStats(){return this.last?{...this.last}:null;}
}
