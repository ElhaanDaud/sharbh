//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/learn/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `srx_island.wasm`,
/// evaluates Sharbh Cedar invariants strictly on user events, and leaves
/// build-time static output visible on failure.
pub const STUDIO_BOOT_JS: &str = r##"const PRESETS=[
{p:0,a:0,au:1,t:2,e:1,f:0},
{p:0,a:0,au:0,t:1,e:1,f:1},
{p:0,a:2,au:0,t:1,e:1,f:0},
{p:0,a:3,au:0,t:1,e:0,f:0},
{p:5,a:8,au:0,t:1,e:1,f:4},
{p:0,a:1,au:0,t:1,e:1,f:32}
];
const $=i=>document.getElementById(i),s=document.querySelector('script[data-island="studio"]');
const st=$("studio-status"),out=$("studio-out"),pr=$("srx-preset"),pn=$("srx-principal"),ac=$("srx-action"),au=$("srx-autonomy"),tr=$("srx-tier"),eg=$("srx-egress");
const cT=$("srx-tainted"),cP=$("srx-protected"),cV=$("srx-voice"),cA=$("srx-approved"),cB=$("srx-biometric"),cM=$("srx-pinned"),cD=$("srx-declass");
const say=(m,k)=>{if(st){st.textContent=m;if(k)st.dataset.state=k;}};
const node=(id,sub,k)=>{const g=$(id),t=$(id+"-sub");if(g&&k)g.dataset.state=k;if(t)t.textContent=sub;};
const lbl=el=>el&&el.options[el.selectedIndex]?el.options[el.selectedIndex].text:"";
if(!s||!out||!pr||!pn||!ac||!au||!tr||!eg||!cT||!cP||!cV||!cA||!cB||!cM||!cD){
  say("Studio controls unavailable; showing static decision receipt.","warn");
}else{
  const wu=s.dataset.wasmUrl||"",wi=s.dataset.wasmIntegrity||"";
  if(!wu||!wi){say("Integrity metadata unavailable; showing static decision receipt.","warn");}
  else{(async()=>{try{
    const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
    if(!res.ok)throw new Error("HTTP "+res.status);
    const {instance}=await WebAssembly.instantiate(await res.arrayBuffer(),{});
    const ex=instance.exports;if(!ex.studio_init())throw new Error("init failed");
    const td=new TextDecoder();
    const flags=()=>(cT.checked?1:0)|(cP.checked?2:0)|(cV.checked?4:0)|(cA.checked?8:0)|(cB.checked?16:0)|(cM.checked?32:0)|(cD.checked?64:0);
    const setFlags=f=>{cT.checked=!!(f&1);cP.checked=!!(f&2);cV.checked=!!(f&4);cA.checked=!!(f&8);cB.checked=!!(f&16);cM.checked=!!(f&32);cD.checked=!!(f&64);};
    const run=(sync)=>{
      const p=+pn.value||0,a=+ac.value||0,u=+au.value||0,t=+tr.value||0,e=+eg.value||0,f=flags();
      const rc=ex.studio_eval(p,a,u,t,e,f),m=ex.memory.buffer;
      const txt=td.decode(new Uint8Array(m,ex.studio_out_ptr(),ex.studio_out_len()));
      const msg=td.decode(new Uint8Array(m,ex.studio_status_ptr(),ex.studio_status_len()));
      out.textContent=txt;
      const tone=rc===1?"ok":rc===3?"warn":"danger",dec=rc===1?"ALLOW":rc===3?"ASK":"DENY";
      let rule="0 forbid rules";try{const j=JSON.parse(txt);if(j.forbid_rules&&j.forbid_rules.length)rule=j.forbid_rules[0];else if(j.advice&&j.advice.length)rule=j.advice[0];}catch{}
      say(msg,tone);
      node("srx-f1",(lbl(pn)+" / "+lbl(ac)).slice(0,26),"info");
      node("srx-f2",(lbl(au)+" / "+lbl(tr)).slice(0,26),u===1&&t===2?"danger":e===0?"info":"warn");
      node("srx-f3",rule.slice(0,26),tone);
      node("srx-f4",dec,tone);
      if(sync)history.replaceState(null,"","#p="+p+"&a="+a+"&au="+u+"&t="+t+"&e="+e+"&f="+f);
    };
    const apply=(i,sync)=>{
      const x=PRESETS[i];if(!x)return;
      pn.value=String(x.p);ac.value=String(x.a);au.value=String(x.au);tr.value=String(x.t);eg.value=String(x.e);setFlags(x.f);
      run(sync);
    };
    pr.addEventListener("change",()=>apply(+pr.value||0,1));
    for(const el of [pn,ac,au,tr,eg,cT,cP,cV,cA,cB,cM,cD])el.addEventListener("change",()=>run(1));
    const hp=new URLSearchParams(location.hash.slice(1));
    if(hp.has("preset")){const i=+hp.get("preset")||0;pr.value=String(i);apply(i,0);}
    else if(hp.has("p")){
      pn.value=hp.get("p")||"0";ac.value=hp.get("a")||"0";au.value=hp.get("au")||"0";
      tr.value=hp.get("t")||"1";eg.value=hp.get("e")||"1";setFlags(+hp.get("f")||0);run(0);
    }else apply(0,0);
  }catch(e){say("WASM studio failed ("+(e&&e.message?e.message:"error")+"); showing static receipt.","warn");}})();}
}
"##;
