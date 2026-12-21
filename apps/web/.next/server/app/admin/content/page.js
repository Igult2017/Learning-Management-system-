(()=>{var e={};e.id=975,e.ids=[975],e.modules={2934:e=>{"use strict";e.exports=require("next/dist/client/components/action-async-storage.external.js")},4580:e=>{"use strict";e.exports=require("next/dist/client/components/request-async-storage.external.js")},5869:e=>{"use strict";e.exports=require("next/dist/client/components/static-generation-async-storage.external.js")},399:e=>{"use strict";e.exports=require("next/dist/compiled/next-server/app-page.runtime.prod.js")},4255:(e,t,a)=>{"use strict";a.r(t),a.d(t,{GlobalError:()=>o.a,__next_app__:()=>m,originalPathname:()=>p,pages:()=>c,routeModule:()=>h,tree:()=>d}),a(7405),a(2029),a(5866);var r=a(3191),i=a(8716),s=a(7922),o=a.n(s),n=a(5231),l={};for(let e in n)0>["default","tree","pages","GlobalError","originalPathname","__next_app__","routeModule"].indexOf(e)&&(l[e]=()=>n[e]);a.d(t,l);let d=["",{children:["admin",{children:["content",{children:["__PAGE__",{},{page:[()=>Promise.resolve().then(a.bind(a,7405)),"C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\admin\\content\\page.tsx"]}]},{}]},{}]},{layout:[()=>Promise.resolve().then(a.bind(a,2029)),"C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\layout.tsx"],"not-found":[()=>Promise.resolve().then(a.t.bind(a,5866,23)),"next/dist/client/components/not-found-error"]}],c=["C:\\Users\\FSD\\Desktop\\LMS\\college-lms\\apps\\web\\src\\app\\admin\\content\\page.tsx"],p="/admin/content/page",m={require:a,loadChunk:()=>Promise.resolve()},h=new r.AppPageRouteModule({definition:{kind:i.x.APP_PAGE,page:"/admin/content/page",pathname:"/admin/content",bundlePath:"",filename:"",appPaths:[]},userland:{loaderTree:d}})},556:(e,t,a)=>{Promise.resolve().then(a.t.bind(a,2994,23)),Promise.resolve().then(a.t.bind(a,6114,23)),Promise.resolve().then(a.t.bind(a,9727,23)),Promise.resolve().then(a.t.bind(a,9671,23)),Promise.resolve().then(a.t.bind(a,1868,23)),Promise.resolve().then(a.t.bind(a,4759,23))},7043:(e,t,a)=>{Promise.resolve().then(a.bind(a,3554))},1107:()=>{},3554:(e,t,a)=>{"use strict";a.r(t),a.d(t,{default:()=>o});var r=a(326),i=a(7577),s=a(969);function o(){let[e,t]=(0,i.useState)(s.A),[a,o]=(0,i.useState)("header"),[n,l]=(0,i.useState)(!1),[d,c]=(0,i.useState)(!1),p=async()=>{c(!0);try{(await fetch("/api/admin/content",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(e)})).ok&&(l(!0),setTimeout(()=>l(!1),3e3))}catch(e){console.error("Failed to save content:",e)}finally{c(!1)}},m=(a,r)=>{let i=a.split("."),s=JSON.parse(JSON.stringify(e)),o=s;for(let e=0;e<i.length-1;e++)o=o[i[e]];o[i[i.length-1]]=r,t(s)},h=(a,r)=>{let i=a.split("."),s=JSON.parse(JSON.stringify(e)),o=s;for(let e=0;e<i.length-1;e++)o=o[i[e]];o[i[i.length-1]].push(r),t(s)},u=(a,r)=>{let i=a.split("."),s=JSON.parse(JSON.stringify(e)),o=s;for(let e=0;e<i.length-1;e++)o=o[i[e]];o[i[i.length-1]].splice(r,1),t(s)},g=(e,t,a,i="text")=>(0,r.jsxs)("div",{className:"form-field",children:[r.jsx("label",{children:t}),r.jsx("input",{type:i,value:a??"",onChange:t=>m(e,t.target.value),className:"admin-input"})]}),b=(e,t,a)=>(0,r.jsxs)("div",{className:"form-field",children:[r.jsx("label",{children:t}),r.jsx("textarea",{value:a??"",onChange:t=>m(e,t.target.value),className:"admin-textarea",rows:4})]}),f=(e,t,a,i)=>(0,r.jsxs)("div",{className:"form-array",children:[(0,r.jsxs)("div",{className:"form-array-header",children:[(0,r.jsxs)("h4",{children:[t," (",a.length,")"]}),r.jsx("button",{type:"button",onClick:()=>h(e,i.reduce((e,t)=>({...e,[t.key]:"number"===t.type?0:""}),{})),className:"admin-btn secondary",children:"Add Item"})]}),a.map((t,s)=>(0,r.jsxs)("div",{className:"form-array-item",children:[(0,r.jsxs)("div",{className:"form-array-item-header",children:[(0,r.jsxs)("span",{children:["Item ",s+1]}),r.jsx("button",{type:"button",onClick:()=>u(e,s),className:"admin-btn danger",children:"Remove"})]}),i.map(i=>(0,r.jsxs)("div",{className:"form-field",children:[r.jsx("label",{children:i.label}),r.jsx("input",{type:i.type||"text",value:t[i.key]??"",onChange:t=>{let r=[...a];r[s]={...r[s],[i.key]:t.target.value},m(e,r)},className:"admin-input"})]},i.key))]},s))]});return(0,r.jsxs)("div",{className:"admin-page",children:[(0,r.jsxs)("div",{className:"admin-header",children:[r.jsx("h1",{children:"Content Management"}),(0,r.jsxs)("div",{className:"admin-header-actions",children:[r.jsx("span",{className:n?"saved-badge":"",children:"Saved"}),r.jsx("button",{onClick:p,disabled:d,className:"admin-btn primary",children:d?"Saving...":"Save Changes"})]})]}),(0,r.jsxs)("div",{className:"admin-tabs",children:[r.jsx("button",{className:"header"===a?"active":"",onClick:()=>o("header"),children:"Header"}),r.jsx("button",{className:"footer"===a?"active":"",onClick:()=>o("footer"),children:"Footer"}),r.jsx("button",{className:"hero"===a?"active":"",onClick:()=>o("hero"),children:"Hero"}),r.jsx("button",{className:"courses"===a?"active":"",onClick:()=>o("courses"),children:"Course Sections"})]}),(0,r.jsxs)("div",{className:"admin-content",children:["header"===a&&(0,r.jsxs)("div",{className:"admin-section",children:[r.jsx("h2",{children:"Header Configuration"}),r.jsx("h3",{children:"Logo"}),g("header.logo.text","Logo Text",e.header.logo.text),g("header.logo.subtext","Logo Subtext",e.header.logo.subtext),g("header.logo.color","Logo Color",e.header.logo.color,"color"),g("header.logo.subtextColor","Subtext Color",e.header.logo.subtextColor,"color"),r.jsx("h3",{children:"Utility Bar"}),g("header.utilityBar.phone","Phone Number",e.header.utilityBar.phone),g("header.utilityBar.phoneLabel","Phone Label",e.header.utilityBar.phoneLabel),g("header.utilityBar.searchPlaceholder","Search Placeholder",e.header.utilityBar.searchPlaceholder),g("header.utilityBar.loginLink.label","Login Link Label",e.header.utilityBar.loginLink.label),g("header.utilityBar.loginLink.href","Login Link URL",e.header.utilityBar.loginLink.href),r.jsx("h4",{children:"Canvas Links"}),f("header.utilityBar.canvasLinks","Canvas Links",e.header.utilityBar.canvasLinks,[{key:"label",label:"Label"},{key:"href",label:"URL"},{key:"external",label:"External (true/false)",type:"checkbox"}]),r.jsx("h3",{children:"Main Navigation"}),f("header.navigation","Navigation Items",e.header.navigation,[{key:"label",label:"Label"},{key:"href",label:"URL"},{key:"external",label:"External (true/false)",type:"checkbox"}]),r.jsx("h3",{children:"CTA Buttons"}),f("header.ctaButtons","CTA Buttons",e.header.ctaButtons,[{key:"label",label:"Label"},{key:"href",label:"URL"},{key:"variant",label:"Variant (primary/outline)",type:"text"}])]}),"footer"===a&&(0,r.jsxs)("div",{className:"admin-section",children:[r.jsx("h2",{children:"Footer Configuration"}),r.jsx("h3",{children:"Brand"}),g("footer.brand.logo.text","Logo Text",e.footer.brand.logo.text),g("footer.brand.logo.subtext","Logo Subtext",e.footer.brand.logo.subtext),b("footer.brand.description","Description",e.footer.brand.description),r.jsx("h4",{children:"Social Icons"}),f("footer.brand.socialIcons","Social Icons",e.footer.brand.socialIcons,[{key:"name",label:"Name"},{key:"href",label:"URL"},{key:"path",label:"SVG Path"}]),r.jsx("h3",{children:"Columns"}),f("footer.columns","Footer Columns",e.footer.columns,[{key:"title",label:"Column Title"},{key:"links",label:"Links (comma separated)",type:"textarea"}]),r.jsx("h3",{children:"Bottom Links"}),g("footer.bottomLinks","Bottom Links (comma separated)",e.footer.bottomLinks.join(", ")),g("footer.copyright","Copyright Text",e.footer.copyright)]}),"hero"===a&&(0,r.jsxs)("div",{className:"admin-section",children:[r.jsx("h2",{children:"Hero Configuration"}),g("hero.title","Title",e.hero.title),b("hero.subtitle","Subtitle",e.hero.subtitle),g("hero.backgroundImage","Background Image URL",e.hero.backgroundImage),r.jsx("h3",{children:"CTA Buttons"}),f("hero.ctaButtons","CTA Buttons",e.hero.ctaButtons,[{key:"label",label:"Label"},{key:"href",label:"URL"},{key:"variant",label:"Variant (primary/secondary)"}])]}),"courses"===a&&(0,r.jsxs)("div",{className:"admin-section",children:[r.jsx("h2",{children:"Course Sections"}),f("courseSections","Course Sections",e.courseSections,[{key:"id",label:"Section ID"},{key:"title",label:"Title"},{key:"subtitle",label:"Subtitle",type:"textarea"}]),e.courseSections.map((e,t)=>(0,r.jsxs)("details",{className:"course-section-detail",children:[(0,r.jsxs)("summary",{children:['Courses in "',e.title,'" (',e.courses.length,")"]}),f(`courseSections.${t}.courses`,"Courses",e.courses,[{key:"id",label:"ID",type:"number"},{key:"code",label:"Code"},{key:"term",label:"Term"},{key:"title",label:"Title"},{key:"description",label:"Description",type:"textarea"},{key:"image",label:"Image URL"},{key:"href",label:"Link URL"},{key:"meta",label:"Meta (comma separated)",type:"textarea"}])]},e.id))]})]})]})}let n=document.createElement("style");n.textContent=`
  .admin-page {
    max-width: 1200px;
    margin: 0 auto;
    padding: 24px;
    font-family: 'Jost', Arial, sans-serif;
  }
  .admin-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 24px;
    padding-bottom: 16px;
    border-bottom: 1px solid #e8e8e8;
  }
  .admin-header-actions {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .saved-badge {
    background: #97e152;
    color: #001731;
    padding: 4px 12px;
    border-radius: 20px;
    font-size: 12px;
    font-weight: 600;
  }
  .admin-btn {
    padding: 10px 20px;
    border-radius: 6px;
    font-weight: 600;
    font-size: 14px;
    cursor: pointer;
    transition: all 0.2s;
    border: none;
  }
  .admin-btn.primary {
    background: #0070f0;
    color: white;
  }
  .admin-btn.primary:hover {
    background: #005ac0;
  }
  .admin-btn.secondary {
    background: #f1f1f1;
    color: #001731;
  }
  .admin-btn.secondary:hover {
    background: #e8e8e8;
  }
  .admin-btn.danger {
    background: #fee2e2;
    color: #dc2626;
  }
  .admin-btn.danger:hover {
    background: #fecaca;
  }
  .admin-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
  .admin-tabs {
    display: flex;
    gap: 8px;
    margin-bottom: 24px;
    border-bottom: 1px solid #e8e8e8;
    padding-bottom: 8px;
  }
  .admin-tabs button {
    padding: 12px 20px;
    border: none;
    background: transparent;
    font-size: 14px;
    font-weight: 500;
    color: #757575;
    cursor: pointer;
    border-radius: 6px 6px 0 0;
    transition: all 0.2s;
  }
  .admin-tabs button:hover {
    color: #001731;
    background: #f8f9fa;
  }
  .admin-tabs button.active {
    color: #0070f0;
    background: #f0f7ff;
    font-weight: 600;
  }
  .admin-section {
    background: white;
    border: 1px solid #e8e8e8;
    border-radius: 12px;
    padding: 24px;
  }
  .admin-section h2 {
    margin: 0 0 24px;
    font-size: 24px;
    font-weight: 700;
    color: #001731;
  }
  .admin-section h3 {
    margin: 24px 0 12px;
    font-size: 18px;
    font-weight: 600;
    color: #001731;
  }
  .admin-section h4 {
    margin: 16px 0 8px;
    font-size: 14px;
    font-weight: 600;
    color: #555;
  }
  .form-field {
    margin-bottom: 16px;
  }
  .form-field label {
    display: block;
    margin-bottom: 6px;
    font-size: 13px;
    font-weight: 500;
    color: #333;
  }
  .admin-input {
    width: 100%;
    padding: 10px 14px;
    border: 1px solid #ddd;
    border-radius: 6px;
    font-size: 14px;
    font-family: inherit;
    transition: border-color 0.2s, box-shadow 0.2s;
  }
  .admin-input:focus {
    outline: none;
    border-color: #0070f0;
    box-shadow: 0 0 0 3px rgba(0, 112, 240, 0.15);
  }
  .admin-textarea {
    width: 100%;
    padding: 10px 14px;
    border: 1px solid #ddd;
    border-radius: 6px;
    font-size: 14px;
    font-family: inherit;
    resize: vertical;
    min-height: 80px;
    transition: border-color 0.2s, box-shadow 0.2s;
  }
  .admin-textarea:focus {
    outline: none;
    border-color: #0070f0;
    box-shadow: 0 0 0 3px rgba(0, 112, 240, 0.15);
  }
  .form-array {
    margin-bottom: 24px;
  }
  .form-array-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }
  .form-array-header h4 {
    margin: 0;
    font-size: 14px;
  }
  .form-array-item {
    background: #f8f9fa;
    border: 1px solid #e8e8e8;
    border-radius: 8px;
    padding: 16px;
    margin-bottom: 12px;
  }
  .form-array-item-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }
  .form-array-item-header span {
    font-weight: 500;
    color: #001731;
  }
  .course-section-detail {
    margin-top: 16px;
    padding: 16px;
    background: #f8f9fa;
    border-radius: 8px;
    border: 1px solid #e8e8e8;
  }
  .course-section-detail summary {
    cursor: pointer;
    font-weight: 600;
    color: #001731;
    margin-bottom: 12px;
  }
  @media (max-width: 768px) {
    .admin-page {
      padding: 16px;
    }
    .admin-header {
      flex-direction: column;
      gap: 16px;
      align-items: flex-start;
    }
    .admin-tabs {
      flex-wrap: wrap;
    }
  }
`,document.head.appendChild(n)},969:(e,t,a)=>{"use strict";a.d(t,{A:()=>r});let r={header:{logo:{text:"INTLS",subtext:"Institution",color:"#001731",subtextColor:"#0070f0"},utilityBar:{phone:"1-877-435-7948",phoneLabel:"Call Us",canvasLinks:[{label:"Canvas Sign In",href:"https://canvas.intls.edu/login",external:!0},{label:"Canvas Sign Up",href:"https://canvas.intls.edu/register",external:!0}],searchPlaceholder:"Search INTLS...",loginLink:{label:"Student Login",href:"https://my.intls.edu",external:!0}},navigation:[{label:"Courses",href:"/courses"},{label:"Programs",href:"/programs"},{label:"Admissions",href:"/admissions"},{label:"Tuition & Financial Aid",href:"/tuition"},{label:"About",href:"/about"},{label:"Canvas",href:"https://canvas.intls.edu",external:!0}],ctaButtons:[{label:"Request Info",href:"/request-info",variant:"outline"},{label:"Apply Now",href:"/apply",variant:"primary"}]},footer:{brand:{logo:{text:"INTLS",subtext:"Institution"},description:"INTLS Institution is an accredited, nonprofit online university offering flexible, competency-based degree programs for working adults.",socialIcons:[{name:"Facebook",href:"#",path:"M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z"},{name:"Twitter",href:"#",path:"M23 3a10.9 10.9 0 0 1-3.14 1.53 4.48 4.48 0 0 0-7.86 3v1A10.66 10.66 0 0 1 3 4s-4 9 5 13a11.64 11.64 0 0 1-7 2c9 5 20 0 20-11.5a4.5 4.5 0 0 0-.08-.83A7.72 7.72 0 0 0 23 3z"},{name:"LinkedIn",href:"#",path:"M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-2-2 2 2 0 0 0-2 2v7h-4v-7a6 6 0 0 1 6-6zM2 9h4v12H2zM4 6a2 2 0 1 0 0-4 2 2 0 0 0 0 4z"},{name:"YouTube",href:"#",path:"M22.54 6.42a2.78 2.78 0 0 0-1.94-2C18.88 4 12 4 12 4s-6.88 0-8.6.46a2.78 2.78 0 0 0-1.94 2A29 29 0 0 0 1 11.75a29 29 0 0 0 .46 5.33A2.78 2.78 0 0 0 3.4 19c1.72.46 8.6.46 8.6.46s6.88 0 8.6-.46a2.78 2.78 0 0 0 1.94-2 29 29 0 0 0 .46-5.25 29 29 0 0 0-.46-5.33zM15 13a3 3 0 1 1-6 0 3 3 0 0 1 6 0z"},{name:"Instagram",href:"#",path:"M21 2H3c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 16H3V4h18v14z"}]},columns:[{title:"Courses",links:["Browse All Courses","Single Courses","Certificate Programs","Course Catalog"]},{title:"Degrees",links:["Bachelor's Degrees","Master's Degrees","By College","Accreditation"]},{title:"Admissions",links:["Requirements","Transfer Credits","Enrollment Process","FAQ"]},{title:"Tuition & Aid",links:["Tuition & Fees","Scholarships","Financial Aid","Military Benefits"]},{title:"About INTLS",links:["Our Story","Leadership","Newsroom","Careers"]}],bottomLinks:["Privacy Policy","Terms of Use","Accessibility","Sitemap","Consumer Information"],copyright:"\xa9 2025 INTLS Institution. All rights reserved."},hero:{title:"Single Courses for Career Advancement",subtitle:"Take individual courses from INTLS's accredited degree programs. No application required. Start any month. Finish at your pace.",backgroundImage:"https://www.wgu.edu/content/dam/wgu-65-assets/web-sites/academy/FY26-academy-courses-header-1440x520.jpg",ctaButtons:[{label:"Browse All Courses",href:"#featured-courses",variant:"primary"},{label:"How It Works",href:"#",variant:"secondary"}]},courseSections:[{id:"featured-courses",title:"Featured Single Courses",subtitle:"Explore individual courses from INTLS's accredited degree programs. No application required.",courses:[{id:1,code:"CS 101",term:"Fall 2025",title:"Introduction to Computer Science",description:"Learn core programming concepts including variables, control structures, functions, and object-oriented programming fundamentals.",image:"https://www.wgu.edu/content/dam/wgu-65-assets/web-sites/academy/FY26-academy-courses-header-1440x520.jpg",meta:["Self-paced","8 weeks","3 credits"],href:"/courses/cs101"},{id:2,code:"MATH 201",term:"Fall 2025",title:"Calculus II",description:"Master integration techniques, sequences and series, parametric equations, and polar coordinates.",image:"https://picsum.photos/seed/mathematics/680/360.jpg",meta:["Self-paced","12 weeks","4 credits"],href:"/courses/math201"},{id:3,code:"ENG 102",term:"Fall 2025",title:"Academic Writing & Research",description:"Develop advanced writing skills for academic contexts including research methods, citation, and argumentation.",image:"https://picsum.photos/seed/writing/680/360.jpg",meta:["Self-paced","10 weeks","3 credits"],href:"/courses/eng102"},{id:4,code:"PHYS 150",term:"Fall 2025",title:"Physics for Scientists & Engineers",description:"Classical mechanics, thermodynamics, waves, and electromagnetism with calculus-based problem solving.",image:"https://picsum.photos/seed/physics/680/360.jpg",meta:["Self-paced","12 weeks","4 credits"],href:"/courses/phys150"}]},{id:"degree-programs",title:"Degree Programs",subtitle:"Choose from accredited bachelor's and master's programs designed for working professionals.",courses:[{id:5,code:"BS",term:"4 Years",title:"Computer Science",description:"Software development, algorithms, AI, and cybersecurity.",image:"https://picsum.photos/seed/computer-science-degree/680/360.jpg",meta:["Curriculum","Careers","Apply"],href:"/programs/computer-science"},{id:6,code:"BS",term:"4 Years",title:"Business Administration",description:"Management, finance, marketing, and entrepreneurship.",image:"https://picsum.photos/seed/business-administration/680/360.jpg",meta:["Curriculum","Careers","Apply"],href:"/programs/business"},{id:7,code:"MS",term:"2 Years",title:"Data Science",description:"Machine learning, statistics, big data, and visualization.",image:"https://picsum.photos/seed/data-science/680/360.jpg",meta:["Curriculum","Careers","Apply"],href:"/programs/data-science"},{id:8,code:"BSN",term:"3 Years",title:"Nursing (RN to BSN)",description:"Evidence-based practice, leadership, and community health.",image:"https://picsum.photos/seed/nursing/680/360.jpg",meta:["Curriculum","Careers","Apply"],href:"/programs/nursing"}]},{id:"admissions",title:"Admissions Made Simple",subtitle:"No SAT/ACT required. No application fees. Start any month with our rolling admissions.",courses:[{id:9,code:"STEP 1",term:"Apply",title:"Apply Online",description:"Complete our streamlined application in under 15 minutes. No essays required.",image:"https://picsum.photos/seed/application/680/360.jpg",meta:[],href:"/admissions/apply"},{id:10,code:"STEP 2",term:"Transcripts",title:"Submit Transcripts",description:"Send official transcripts from previous institutions. We evaluate transfer credits automatically.",image:"https://picsum.photos/seed/transcripts/680/360.jpg",meta:[],href:"/admissions/transcripts"},{id:11,code:"STEP 3",term:"Start",title:"Start Learning",description:"Begin your first course the next month. No waiting for semester start dates.",image:"https://picsum.photos/seed/learning/680/360.jpg",meta:[],href:"/admissions/start"}]},{id:"about",title:"About INTLS Institution",subtitle:"We're an accredited, nonprofit online university offering flexible, competency-based education.",courses:[{id:12,code:"VALUE 1",term:"Mission",title:"Accredited & Nonprofit",description:"Regionally accredited with no shareholders - our focus is student success.",image:"https://picsum.photos/seed/accreditation/680/360.jpg",meta:[],href:"/about/mission"},{id:13,code:"VALUE 2",term:"Method",title:"Competency-Based",description:"Advance by demonstrating mastery, not seat time. Graduate faster.",image:"https://picsum.photos/seed/competency-based/680/360.jpg",meta:[],href:"/about/competency-based"},{id:14,code:"VALUE 3",term:"Cost",title:"Affordable Tuition",description:"Flat-rate tuition per term. No hidden fees. Financial aid available.",image:"https://picsum.photos/seed/affordable/680/360.jpg",meta:[],href:"/about/tuition"}]}]}},7405:(e,t,a)=>{"use strict";a.r(t),a.d(t,{default:()=>r});let r=(0,a(8570).createProxy)(String.raw`C:\Users\FSD\Desktop\LMS\college-lms\apps\web\src\app\admin\content\page.tsx#default`)},2029:(e,t,a)=>{"use strict";a.r(t),a.d(t,{default:()=>s,metadata:()=>i});var r=a(9510);a(5023);let i={title:"Single Courses | INTLS Institution",description:"Take individual courses from INTLS's accredited degree programs. No application required. Start any month. Finish at your pace.",themeColor:"#001731"};function s({children:e}){return(0,r.jsxs)("html",{lang:"en",children:[(0,r.jsxs)("head",{children:[r.jsx("link",{rel:"preconnect",href:"https://fonts.googleapis.com"}),r.jsx("link",{rel:"preconnect",href:"https://fonts.gstatic.com",crossOrigin:"anonymous"}),r.jsx("link",{href:"https://fonts.googleapis.com/css2?family=Jost:wght@200;300;400;500;600;700;800;900&display=swap",rel:"stylesheet"})]}),r.jsx("body",{className:"font-['Jost'] antialiased",children:e})]})}},5023:()=>{}};var t=require("../../../webpack-runtime.js");t.C(e);var a=e=>t(t.s=e),r=t.X(0,[276,471],()=>a(4255));module.exports=r})();