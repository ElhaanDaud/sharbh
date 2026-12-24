//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/learn/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `srx_island.wasm`,
/// evaluates Sharbh Cedar invariants strictly on user events, and leaves
/// build-time static output visible on failure.
pub const STUDIO_BOOT_JS: &str = r#"const PRESETS=[
{p:0,a:0,au:1,t:2,e:1,f:0},
{p:0,a:0,au:0,t:1,e:1,f:1},
{p:0,a:2,au:0,t:1,e:1,f:0},
{p:0,a:3,au:0,t:1,e:0,f:0},
{p:5,a:8,au:0,t:1,e:1,f:4},
{p:0,a:1,au:0,t:1,e:1,f:32}
];
const s=document.querySelector('script[data-island="studio"]');
const st=document.getElementById("studio-status");
const out=document.getElementById("studio-out");
const pr=document.getElementById("srx-preset");
const pn=document.getElementById("srx-principal");
const ac=document.getElementById("srx-action");
const au=document.getElementById("srx-autonomy");
const tr=document.getElementById("srx-tier");
const eg=document.getElementById("srx-egress");
const cT=document.getElementById("srx-tainted");
const cP=document.getElementById("srx-protected");
const cV=document.getElementById("srx-voice");
const cA=document.getElementById("srx-approved");
const cB=document.getElementById("srx-biometric");
const cM=document.getElementById("srx-pinned");
const cD=document.getElementById("srx-declass");
const say=(m)=>{if(st)st.textContent=m;};
if(!s||!out||!pr||!pn||!ac||!au||!tr||!eg||!cT||!cP||!cV||!cA||!cB||!cM||!cD){
  say("Studio controls unavailable; showing static decision receipt.");
}else{
  const wu=s.dataset.wasmUrl||"";
  const wi=s.dataset.wasmIntegrity||"";
  if(!wu||!wi){
    say("Integrity metadata unavailable; showing static decision receipt.");
  }else{
    (async()=>{
      try{
        const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
        if(!res.ok)throw new Error("HTTP "+res.status);
        const buf=await res.arrayBuffer();
        const {instance}=await WebAssembly.instantiate(buf,{});
        const ex=instance.exports;
        if(!ex.studio_init())throw new Error("init failed");
        const td=new TextDecoder();
        const flags=()=>
          (cT.checked?1:0)|(cP.checked?2:0)|(cV.checked?4:0)|(cA.checked?8:0)|
          (cB.checked?16:0)|(cM.checked?32:0)|(cD.checked?64:0);
        const run=()=>{
          ex.studio_eval(+pn.value||0,+ac.value||0,+au.value||0,+tr.value||0,+eg.value||0,flags());
          const m=ex.memory.buffer;
          out.textContent=td.decode(new Uint8Array(m,ex.studio_out_ptr(),ex.studio_out_len()));
          say(td.decode(new Uint8Array(m,ex.studio_status_ptr(),ex.studio_status_len())));
        };
        const apply=(i)=>{
          const x=PRESETS[i];if(!x)return;
          pn.value=String(x.p);ac.value=String(x.a);au.value=String(x.au);
          tr.value=String(x.t);eg.value=String(x.e);
          cT.checked=!!(x.f&1);cP.checked=!!(x.f&2);cV.checked=!!(x.f&4);
          cA.checked=!!(x.f&8);cB.checked=!!(x.f&16);cM.checked=!!(x.f&32);cD.checked=!!(x.f&64);
          run();
        };
        pr.addEventListener("change",()=>apply(+pr.value||0));
        for(const el of [pn,ac,au,tr,eg,cT,cP,cV,cA,cB,cM,cD])el.addEventListener("change",run);
        apply(0);
      }catch(e){
        say("WASM studio failed ("+(e&&e.message?e.message:"error")+"); showing static receipt.");
      }
    })();
  }
}
"#;
