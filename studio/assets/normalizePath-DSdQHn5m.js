import{c as a}from"./index.js";/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const s=[["line",{x1:"6",x2:"6",y1:"3",y2:"15",key:"17qcm7"}],["circle",{cx:"18",cy:"6",r:"3",key:"1h7g24"}],["circle",{cx:"6",cy:"18",r:"3",key:"fqmcym"}],["path",{d:"M18 9a9 9 0 0 1-9 9",key:"n2h4wq"}]],A=a("git-branch",s);/**
 * @license lucide-react v0.487.0 - ISC
 *
 * This source code is licensed under the ISC license.
 * See the LICENSE file in the root directory of this source tree.
 */const p=[["path",{d:"M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",key:"v9h5vc"}],["path",{d:"M21 3v5h-5",key:"1q7to0"}],["path",{d:"M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",key:"3uifl3"}],["path",{d:"M8 16H3v5",key:"1cv678"}]],N=a("refresh-cw",p),r=80,i="untitled-app",l="Untitled App",u=/^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i,d=/[̀-ͯ]/g;function o(n){return u.test(n.split(".")[0].trimEnd())}function c(n,e){const t=Array.from(n);return t.length<=e?n:t.slice(0,e).join("")}function f(n){const e=n.indexOf("."),t=e===-1?`${n}-app`:`${n.slice(0,e)}-app${n.slice(e)}`;return c(t,r).replace(/[-. ]+$/g,"")}function m(n){return n.replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").trim()||l}function y(n){let e=n.replace(/([A-Z]+)([A-Z][a-z])/g,"$1-$2").replace(/([a-z0-9])([A-Z])/g,"$1-$2").normalize("NFD").replace(d,"").normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu,"-").replace(/^-+|-+$/g,"");return e=c(e,r).replace(/-+$/g,""),e?o(e)?`${e}-app`:e:i}function _(n){let e=n.replace(/[<>:"|?*/\\]/g,"-").replace(/\s+/g," ").replace(/[\x00-\x1f]/g,"").replace(/-{2,}/g,"-").trim().replace(/^[-. ]+|[-. ]+$/g,"");return e=c(e,r).replace(/[-. ]+$/g,""),e?o(e)?f(e):e:i}function h(n){return n.replace(/\\/g,"/")}export{A as G,N as R,y as a,_ as b,h as n,m as s};
