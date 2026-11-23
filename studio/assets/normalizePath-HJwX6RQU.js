import{c as t}from"./index.js";/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const s=[["path",{d:"m7 20 5-5 5 5",key:"13a0gw"}],["path",{d:"m7 4 5 5 5-5",key:"1kwcof"}]],N=t("chevrons-down-up",s);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const p=[["line",{x1:"6",x2:"6",y1:"3",y2:"15",key:"17qcm7"}],["circle",{cx:"18",cy:"6",r:"3",key:"1h7g24"}],["circle",{cx:"6",cy:"18",r:"3",key:"fqmcym"}],["path",{d:"M18 9a9 9 0 0 1-9 9",key:"n2h4wq"}]],_=t("git-branch",p);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const l=[["path",{d:"M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",key:"v9h5vc"}],["path",{d:"M21 3v5h-5",key:"1q7to0"}],["path",{d:"M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",key:"3uifl3"}],["path",{d:"M8 16H3v5",key:"1cv678"}]],A=t("refresh-cw",l);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const d=[["rect",{width:"14",height:"20",x:"5",y:"2",rx:"2",ry:"2",key:"1yt0o3"}],["path",{d:"M12 18h.01",key:"mhygvu"}]],$=t("smartphone",d);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const u=[["polyline",{points:"4 17 10 11 4 5",key:"akl6gq"}],["line",{x1:"12",x2:"20",y1:"19",y2:"19",key:"q2wloq"}]],k=t("terminal",u),r=80,o="untitled-app",y="Untitled App",h=/^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i,g=/[̀-ͯ]/g;function i(n){return h.test(n.split(".")[0].trimEnd())}function a(n,e){const c=Array.from(n);return c.length<=e?n:c.slice(0,e).join("")}function f(n){const e=n.indexOf("."),c=e===-1?`${n}-app`:`${n.slice(0,e)}-app${n.slice(e)}`;return a(c,r).replace(/[-. ]+$/g,"")}function x(n){return n.replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").trim()||y}function L(n){let e=n.replace(/([A-Z]+)([A-Z][a-z])/g,"$1-$2").replace(/([a-z0-9])([A-Z])/g,"$1-$2").normalize("NFD").replace(g,"").normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu,"-").replace(/^-+|-+$/g,"");return e=a(e,r).replace(/-+$/g,""),e?i(e)?`${e}-app`:e:o}function w(n){let e=n.replace(/[<>:"|?*/\\]/g,"-").replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").replace(/-{2,}/g,"-").trim().replace(/^[-. ]+|[-. ]+$/g,"");return e=a(e,r).replace(/[-. ]+$/g,""),e?i(e)?f(e):e:o}function M(n){return n.replace(/\\/g,"/")}export{N as C,_ as G,A as R,$ as S,k as T,L as a,w as b,M as n,x as s};
