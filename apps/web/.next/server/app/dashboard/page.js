(()=>{var e={};e.id=702,e.ids=[702],e.modules={2934:e=>{"use strict";e.exports=require("next/dist/client/components/action-async-storage.external.js")},4580:e=>{"use strict";e.exports=require("next/dist/client/components/request-async-storage.external.js")},5869:e=>{"use strict";e.exports=require("next/dist/client/components/static-generation-async-storage.external.js")},399:e=>{"use strict";e.exports=require("next/dist/compiled/next-server/app-page.runtime.prod.js")},5205:(e,a,t)=>{"use strict";t.r(a),t.d(a,{GlobalError:()=>r.a,__next_app__:()=>x,originalPathname:()=>p,pages:()=>c,routeModule:()=>u,tree:()=>o}),t(8256),t(2029),t(5866);var d=t(3191),s=t(8716),i=t(7922),r=t.n(i),l=t(5231),n={};for(let e in l)0>["default","tree","pages","GlobalError","originalPathname","__next_app__","routeModule"].indexOf(e)&&(n[e]=()=>l[e]);t.d(a,n);let o=["",{children:["dashboard",{children:["__PAGE__",{},{page:[()=>Promise.resolve().then(t.bind(t,8256)),"C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\dashboard\\page.tsx"]}]},{}]},{layout:[()=>Promise.resolve().then(t.bind(t,2029)),"C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\layout.tsx"],"not-found":[()=>Promise.resolve().then(t.t.bind(t,5866,23)),"next/dist/client/components/not-found-error"]}],c=["C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\dashboard\\page.tsx"],p="/dashboard/page",x={require:t,loadChunk:()=>Promise.resolve()},u=new d.AppPageRouteModule({definition:{kind:s.x.APP_PAGE,page:"/dashboard/page",pathname:"/dashboard",bundlePath:"",filename:"",appPaths:[]},userland:{loaderTree:o}})},2380:(e,a,t)=>{Promise.resolve().then(t.bind(t,9530))},9530:(e,a,t)=>{"use strict";t.r(a),t.d(a,{default:()=>o});var d=t(326),s=t(7577),i=t(434),r=t(969),l=t(5428),n=t(9545);function o(){let[e,a]=(0,s.useState)([]),[t,o]=(0,s.useState)(!0),[c,p]=(0,s.useState)(null),x=e=>{let a=new Date(e),t=new Date,d=Math.ceil((a.getTime()-t.getTime())/864e5);return d<0?{text:"Overdue",className:"overdue"}:0===d?{text:"Due Today",className:"due-today"}:1===d?{text:"Due Tomorrow",className:"due-soon"}:d<=7?{text:`${d} days left`,className:"due-week"}:{text:a.toLocaleDateString(),className:"due-later"}},u=e=>{switch(e){case"Assignment":return"bg-blue-100 text-blue-800";case"Examination":return"bg-red-100 text-red-800";case"Quiz":return"bg-yellow-100 text-yellow-800";default:return"bg-gray-100 text-gray-800"}};return(0,d.jsxs)("div",{className:"dashboard-page",children:[d.jsx(l.default,{config:r.A.header}),d.jsx("main",{className:"dashboard-main",children:(0,d.jsxs)("div",{className:"container",children:[(0,d.jsxs)("div",{className:"dashboard-header",children:[d.jsx("h1",{className:"font-size-large futura-heavy",children:"My Dashboard"}),d.jsx("p",{className:"futura-book",children:"Track your upcoming deadlines and progress"})]}),(0,d.jsxs)("div",{className:"stats-grid",children:[(0,d.jsxs)("div",{className:"stat-card",children:[d.jsx("div",{className:"stat-value",children:e.filter(e=>new Date(e.due_date).getTime()-Date.now()<0).length}),d.jsx("div",{className:"stat-label",children:"Overdue"})]}),(0,d.jsxs)("div",{className:"stat-card",children:[d.jsx("div",{className:"stat-value",children:e.filter(e=>{let a=Math.ceil((new Date(e.due_date).getTime()-Date.now())/864e5);return a>=0&&a<=1}).length}),d.jsx("div",{className:"stat-label",children:"Due Today/Tomorrow"})]}),(0,d.jsxs)("div",{className:"stat-card",children:[d.jsx("div",{className:"stat-value",children:e.filter(e=>{let a=Math.ceil((new Date(e.due_date).getTime()-Date.now())/864e5);return a>1&&a<=7}).length}),d.jsx("div",{className:"stat-label",children:"This Week"})]}),(0,d.jsxs)("div",{className:"stat-card",children:[d.jsx("div",{className:"stat-value",children:e.length}),d.jsx("div",{className:"stat-label",children:"Total Upcoming"})]})]}),(0,d.jsxs)("section",{className:"dashboard-section",children:[(0,d.jsxs)("div",{className:"section-header",children:[d.jsx("h2",{className:"font-size-medium futura-heavy",children:"Upcoming Deadlines"}),d.jsx("p",{className:"futura-book",children:"Sorted by due date - closest first"})]}),t?d.jsx("div",{className:"loading-state",children:"Loading deadlines..."}):c?d.jsx("div",{className:"error-state",children:c}):0===e.length?(0,d.jsxs)("div",{className:"empty-state",children:[(0,d.jsxs)("svg",{width:"64",height:"64",viewBox:"0 0 24 24",fill:"none",stroke:"currentColor",strokeWidth:"1.5",className:"empty-icon",children:[d.jsx("circle",{cx:"12",cy:"12",r:"10"}),d.jsx("polyline",{points:"12 6 12 12 16 14"})]}),d.jsx("h3",{children:"No upcoming deadlines"}),d.jsx("p",{children:"You're all caught up! Enjoy your free time."})]}):d.jsx("div",{className:"deadlines-list",children:e.map(e=>{let a=x(e.due_date);return(0,d.jsxs)("article",{className:"deadline-card",children:[(0,d.jsxs)("div",{className:"deadline-card-main",children:[d.jsx("div",{className:"deadline-type",style:{backgroundColor:u(e.deadline_type).includes("blue")?"#dbeafe":u(e.deadline_type).includes("red")?"#fee2e2":"#fef9c3"},children:d.jsx("span",{className:`deadline-type-badge ${u(e.deadline_type)}`,children:e.deadline_type})}),(0,d.jsxs)("div",{className:"deadline-info",children:[d.jsx("h3",{className:"deadline-title",children:e.title}),d.jsx("p",{className:"deadline-course",children:e.course_name}),e.description&&d.jsx("p",{className:"deadline-description",children:e.description})]}),(0,d.jsxs)("div",{className:"deadline-due",children:[d.jsx("span",{className:`due-date ${a.className}`,children:a.text}),d.jsx("time",{className:"due-datetime",children:new Date(e.due_date).toLocaleString()})]})]}),d.jsx("div",{className:"deadline-actions",children:d.jsx(i.default,{href:`/courses/${e.id}`,className:"cmp-button blue-solid",children:"View Details"})})]},e.id)})})]})]})}),d.jsx(n.default,{config:r.A.footer})]})}let c=document.createElement("style");c.textContent=`
  .dashboard-page {
    min-height: 100vh;
  }
  .dashboard-main {
    padding: 32px 0 64px;
  }
  .dashboard-header {
    margin-bottom: 32px;
  }
  .dashboard-header h1 {
    margin-bottom: 8px;
    color: #001731;
  }
  .dashboard-header p {
    color: #757575;
  }
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 24px;
    margin-bottom: 40px;
  }
  .stat-card {
    background: white;
    border: 1px solid #e8e8e8;
    border-radius: 12px;
    padding: 24px;
    text-align: center;
  }
  .stat-value {
    font-size: 42px;
    font-weight: 700;
    color: #001731;
    line-height: 1;
    margin-bottom: 8px;
  }
  .stat-label {
    font-size: 14px;
    color: #757575;
    font-weight: 500;
  }
  .dashboard-section {
    background: white;
    border: 1px solid #e8e8e8;
    border-radius: 12px;
    overflow: hidden;
  }
  .section-header {
    padding: 24px;
    border-bottom: 1px solid #e8e8e8;
  }
  .section-header h2 {
    margin-bottom: 4px;
    color: #001731;
  }
  .section-header p {
    color: #757575;
    font-size: 14px;
  }
  .loading-state, .error-state, .empty-state {
    padding: 60px 24px;
    text-align: center;
    color: #757575;
  }
  .empty-icon {
    color: #ccc;
    margin-bottom: 16px;
  }
  .empty-state h3 {
    margin-bottom: 8px;
    color: #001731;
  }
  .deadlines-list {
    padding: 8px;
  }
  .deadline-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 20px;
    border-bottom: 1px solid #f0f0f0;
    gap: 16px;
    transition: background 0.2s;
  }
  .deadline-card:last-child {
    border-bottom: none;
  }
  .deadline-card:hover {
    background: #fafafa;
  }
  .deadline-card-main {
    display: flex;
    align-items: center;
    gap: 16px;
    flex: 1;
    min-width: 0;
  }
  .deadline-type {
    width: 48px;
    height: 48px;
    border-radius: 10px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .deadline-type-badge {
    font-size: 11px;
    font-weight: 600;
    padding: 4px 8px;
    border-radius: 4px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .bg-blue-100.text-blue-800 { background: #dbeafe; color: #1e40af; }
  .bg-red-100.text-red-800 { background: #fee2e2; color: #991b1b; }
  .bg-yellow-100.text-yellow-800 { background: #fef9c3; color: #854d0e; }
  .bg-gray-100.text-gray-800 { background: #f1f1f1; color: #374151; }
  .deadline-info {
    flex: 1;
    min-width: 0;
  }
  .deadline-title {
    font-size: 16px;
    font-weight: 600;
    color: #001731;
    margin-bottom: 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .deadline-course {
    font-size: 13px;
    color: #0070f0;
    font-weight: 500;
    margin-bottom: 4px;
  }
  .deadline-description {
    font-size: 13px;
    color: #757575;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .deadline-due {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
    min-width: 140px;
  }
  .due-date {
    font-size: 13px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 6px;
    white-space: nowrap;
  }
  .due-date.overdue { background: #fee2e2; color: #991b1b; }
  .due-date.due-today { background: #fee2e2; color: #991b1b; }
  .due-date.due-soon { background: #fef9c3; color: #854d0e; }
  .due-date.due-week { background: #dbeafe; color: #1e40af; }
  .due-date.due-later { background: #f1f1f1; color: #757575; }
  .due-datetime {
    font-size: 11px;
    color: #a7a7a7;
  }
  .deadline-actions {
    flex-shrink: 0;
  }
  .deadline-actions .cmp-button {
    font-size: 13px;
    padding: 10px 20px;
  }
  @media (max-width: 768px) {
    .deadline-card {
      flex-direction: column;
      align-items: flex-start;
    }
    .deadline-due {
      width: 100%;
      justify-content: space-between;
      flex-direction: row;
      align-items: center;
    }
    .deadline-actions {
      width: 100%;
    }
    .deadline-actions .cmp-button {
      width: 100%;
    }
  }
`,document.head.appendChild(c)},8256:(e,a,t)=>{"use strict";t.r(a),t.d(a,{default:()=>d});let d=(0,t(8570).createProxy)(String.raw`C:\Users\FSD\Desktop\LMS\college-lms\apps\web\src\app\dashboard\page.tsx#default`)}};var a=require("../../webpack-runtime.js");a.C(e);var t=e=>a(a.s=e),d=a.X(0,[276,471,434,82],()=>t(5205));module.exports=d})();