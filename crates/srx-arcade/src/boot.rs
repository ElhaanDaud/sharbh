//! Build-time generator for `boot.js` keeping Rust and JS ABI offsets single-source.

use crate::protocol::{
    ARCADE_ABI_VERSION, ARCADE_MAGIC, ArcadeHeader, GAME_ID_CEDAR, HEADER_SIZE, INPUT_BUF_LEN,
};
use core::mem::offset_of;

/// Hard gzip budget for emitted `boot.js` (`4 KiB`).
pub const BOOT_JS_GZIP_HARD_CAP: usize = 4_096;

/// Render the minimal WebGL2 bootstrap JS module from Rust layout constants.
pub fn render_boot_js() -> String {
    let off_magic = offset_of!(ArcadeHeader, magic);
    let off_ver = offset_of!(ArcadeHeader, abi_version);
    let off_cmd = offset_of!(ArcadeHeader, cmd_bytes);
    let off_aud = offset_of!(ArcadeHeader, audio_event_count);
    let off_hud_off = offset_of!(ArcadeHeader, hud_offset);
    let off_hud_len = offset_of!(ArcadeHeader, hud_bytes);
    let off_flags = offset_of!(ArcadeHeader, flags);
    let off_draws = offset_of!(ArcadeHeader, draw_calls);

    format!(
        r#"const MAGIC={ARCADE_MAGIC},ABI={ARCADE_ABI_VERSION},HDR={HEADER_SIZE},GAME={GAME_ID_CEDAR},IN_LEN={INPUT_BUF_LEN};
const O_MAGIC={off_magic},O_VER={off_ver},O_CMD={off_cmd},O_AUD={off_aud},O_HO={off_hud_off},O_HL={off_hud_len},O_FL={off_flags},O_DR={off_draws};
const root=document.getElementById("arcade-root");
const script=document.querySelector('script[data-wasm-url]');
if(root&&script){{
const canvas=document.getElementById("arcade-canvas");
const btnStart=document.getElementById("arcade-start");
const btnClassic=document.getElementById("arcade-classic");
const btnCopy=document.getElementById("arcade-copy");
const btnXray=document.getElementById("arcade-xray-btn");
const hudEl=document.getElementById("arcade-hud");
const statusEl=document.getElementById("arcade-status");
const utcDay=Math.floor(Date.now()/86400000);
let ex=null,actx=null,raf=0,last=0,classic=false,pending=0,laneClick=255,preset=255,opts=0;
let lastSummary="";
const mq=window.matchMedia?window.matchMedia("(prefers-reduced-motion: reduce)"):null;
if(mq&&mq.matches)opts|=1;
const dv=()=>new DataView(ex.memory.buffer);
const setClassic=on=>{{classic=on;root.classList.toggle("arcade-active",!on);if(on&&raf){{cancelAnimationFrame(raf);raf=0;}}}};
const cue=id=>{{
if(!actx||actx.state!=="running")return;
const t=actx.currentTime,o=actx.createOscillator(),g=actx.createGain(),f=actx.createBiquadFilter();
o.type=id===1||id===4||id===7?"sawtooth":"triangle";
const fq=[0,110,440,293,185,220,523,98,392][id]||220;
o.frequency.setValueAtTime(fq,t);
o.frequency.exponentialRampToValueAtTime(Math.max(55,id===1?48:fq*1.25),t+.14);
f.type="lowpass";f.frequency.setValueAtTime(id===5?600:1800,t);
g.gain.setValueAtTime(.0001,t);g.gain.linearRampToValueAtTime(.14,t+.012);g.gain.exponentialRampToValueAtTime(.0001,t+.16);
o.connect(f);f.connect(g);g.connect(actx.destination);o.start(t);o.stop(t+.18);
}};
const ensureAudio=()=>{{if(!actx&&window.AudioContext)actx=new AudioContext();if(actx&&actx.state==="suspended")actx.resume().catch(()=>{{}});}};
const writeInput=()=>{{
const p=ex.arcade_input_ptr(),m=dv();
m.setUint8(p,pending);m.setUint8(p+1,laneClick);m.setUint8(p+2,preset);m.setUint8(p+3,opts);
pending=0;laneClick=255;preset=255;opts&=~8;
}};
const renderFrame=now=>{{
if(classic||!ex||document.hidden){{raf=0;return;}}
const dt=Math.min(50000,Math.max(1000,Math.round((now-last)*1000)||16667));last=now;
writeInput();ex.arcade_tick(dt);ex.arcade_render();
const p=ex.arcade_cmd_ptr(),m=dv();
if(m.getUint32(p+O_MAGIC,true)!==MAGIC||m.getUint32(p+O_VER,true)!==ABI){{setClassic(true);return;}}
const nAud=m.getUint32(p+O_AUD,true),cLen=m.getUint32(p+O_CMD,true);
for(let i=0;i<nAud;i++)cue(m.getUint8(p+HDR+i));
const hOff=m.getUint32(p+O_HO,true),hLen=m.getUint32(p+O_HL,true);
if(hLen>0&&hudEl){{
const txt=new TextDecoder().decode(new Uint8Array(ex.memory.buffer,p+hOff,hLen));
try{{const h=JSON.parse(txt);lastSummary=h.summary||"";if(statusEl)statusEl.textContent=h.caption||"";hudEl.dataset.score=String(h.score||0);hudEl.dataset.wave=String(h.wave||1);hudEl.dataset.hp=String(h.hp||0);}}catch{{}}
}}
const gl=canvas?canvas.getContext("webgl2"):null;
if(gl){{const fl=m.getUint32(p+O_FL,true);gl.viewport(0,0,canvas.width,canvas.height);gl.clearColor(fl&1?.04:.05,fl&2?.1:.07,fl&1?.16:.11,1);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);}}
void cLen;raf=requestAnimationFrame(renderFrame);
}};
const bindKey=e=>{{
if(classic||!ex)return;const k=e.key.toLowerCase();
if(k==="arrowleft"||k==="a"||k==="h")pending|=1;
else if(k==="arrowright"||k==="d"||k==="l")pending|=2;
else if(k==="f"||k==="1")pending|=4;
else if(k==="p"||k==="2")pending|=8;
else if(k==="e"||k==="3")pending|=16;
else if(k===" "){{pending|=32;e.preventDefault();}}
else if(k==="x"||k==="`"){{pending|=64;e.preventDefault();}}
else if(k==="escape"){{pending|=128;if(document.activeElement&&document.activeElement.blur)document.activeElement.blur();}}
}};
window.addEventListener("keydown",bindKey);
if(btnClassic)btnClassic.addEventListener("click",()=>setClassic(!classic));
if(btnXray)btnXray.addEventListener("click",()=>{{pending|=64;ensureAudio();}});
if(btnCopy)btnCopy.addEventListener("click",()=>{{if(lastSummary&&navigator.clipboard)navigator.clipboard.writeText(lastSummary).catch(()=>{{}});}});
if(btnStart)btnStart.addEventListener("click",()=>{{ensureAudio();opts|=8;if(!raf&&ex){{last=performance.now();raf=requestAnimationFrame(renderFrame);}}}});
(async()=>{{
const gl=canvas?canvas.getContext("webgl2",{{antialias:true,alpha:false}}):null;
if(!gl)return;
const url=script.dataset.wasmUrl,sri=script.dataset.wasmIntegrity;
const res=await fetch(url,sri?{{integrity:sri}}:undefined);
if(!res.ok)return;
const buf=await res.arrayBuffer();
const mod=await WebAssembly.instantiate(buf,{{}});
ex=mod.instance.exports;
if(ex.arcade_init(GAME,utcDay,canvas.width||960,canvas.height||540,opts)!==0)return;
canvas.addEventListener("webglcontextlost",e=>{{e.preventDefault();setClassic(true);}});
canvas.addEventListener("webglcontextrestored",()=>setClassic(false));
document.addEventListener("visibilitychange",()=>{{if(!document.hidden&&!classic&&!raf){{last=performance.now();raf=requestAnimationFrame(renderFrame);}}}});
setClassic(false);last=performance.now();raf=requestAnimationFrame(renderFrame);
}})().catch(()=>setClassic(true));
}}
"#
    )
}
