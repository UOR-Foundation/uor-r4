import{c as i,A as _,r as $,j as r,b4 as E,b5 as w,a4 as L,a5 as M,a3 as j}from"./index.js";/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const v=[["path",{d:"m7 20 5-5 5 5",key:"13a0gw"}],["path",{d:"m7 4 5 5 5-5",key:"1kwcof"}]],B=i("chevrons-down-up",v);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const b=[["line",{x1:"6",x2:"6",y1:"3",y2:"15",key:"17qcm7"}],["circle",{cx:"18",cy:"6",r:"3",key:"1h7g24"}],["circle",{cx:"6",cy:"18",r:"3",key:"fqmcym"}],["path",{d:"M18 9a9 9 0 0 1-9 9",key:"n2h4wq"}]],O=i("git-branch",b);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const z=[["path",{d:"M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",key:"v9h5vc"}],["path",{d:"M21 3v5h-5",key:"1q7to0"}],["path",{d:"M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",key:"3uifl3"}],["path",{d:"M8 16H3v5",key:"1cv678"}]],G=i("refresh-cw",z);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const F=[["rect",{width:"14",height:"20",x:"5",y:"2",rx:"2",ry:"2",key:"1yt0o3"}],["path",{d:"M12 18h.01",key:"mhygvu"}]],W=i("smartphone",F);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const R=[["polyline",{points:"4 17 10 11 4 5",key:"akl6gq"}],["line",{x1:"12",x2:"20",y1:"19",y2:"19",key:"q2wloq"}]],K=i("terminal",R),Z=t=>{const e=_.c(13),{errorMessage:s,className:u}=t,k=u===void 0?"":u,[c,m]=$.useState(!1);let l;e[0]!==s?(l=async A=>{A.stopPropagation();try{await navigator.clipboard.writeText(s),m(!0),setTimeout(()=>m(!1),2e3)}catch(C){console.error("Failed to copy error message:",C)}},e[0]=s,e[1]=l):l=e[1];const d=l,g=`flex items-center gap-1 px-2 py-1 rounded text-xs transition-colors ${c?"bg-green-100 dark:bg-green-900 text-green-700 dark:text-green-300":"bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600"} ${k}`;let n;e[2]!==c?(n=c?r.jsxs(r.Fragment,{children:[r.jsx(E,{size:14}),r.jsx("span",{children:"Copied"})]}):r.jsxs(r.Fragment,{children:[r.jsx(w,{size:14}),r.jsx("span",{children:"Copy"})]}),e[2]=c,e[3]=n):n=e[3];let a;e[4]!==d||e[5]!==g||e[6]!==n?(a=r.jsx(L,{asChild:!0,children:r.jsx("button",{onClick:d,className:g,children:n})}),e[4]=d,e[5]=g,e[6]=n,e[7]=a):a=e[7];const y=c?"Copied!":"Copy error message";let o;e[8]!==y?(o=r.jsx(M,{children:y}),e[8]=y,e[9]=o):o=e[9];let p;return e[10]!==a||e[11]!==o?(p=r.jsxs(j,{children:[a,o]}),e[10]=a,e[11]=o,e[12]=p):p=e[12],p},h=80,f="untitled-app",T="Untitled App",I=/^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i,S=/[̀-ͯ]/g;function N(t){return I.test(t.split(".")[0].trimEnd())}function x(t,e){const s=Array.from(t);return s.length<=e?t:s.slice(0,e).join("")}function D(t){const e=t.indexOf("."),s=e===-1?`${t}-app`:`${t.slice(0,e)}-app${t.slice(e)}`;return x(s,h).replace(/[-. ]+$/g,"")}function H(t){return t.replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").trim()||T}function U(t){let e=t.replace(/([A-Z]+)([A-Z][a-z])/g,"$1-$2").replace(/([a-z0-9])([A-Z])/g,"$1-$2").normalize("NFD").replace(S,"").normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu,"-").replace(/^-+|-+$/g,"");return e=x(e,h).replace(/-+$/g,""),e?N(e)?`${e}-app`:e:f}function V(t){let e=t.replace(/[<>:"|?*/\\]/g,"-").replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").replace(/-{2,}/g,"-").trim().replace(/^[-. ]+|[-. ]+$/g,"");return e=x(e,h).replace(/[-. ]+$/g,""),e?N(e)?D(e):e:f}function X(t){return t.replace(/\\/g,"/")}export{Z as C,O as G,G as R,W as S,K as T,U as a,B as b,V as c,X as n,H as s};
