'use client';

import { useState } from 'react';
import { defaultSiteContent, SiteContent } from '@/config/siteContent';

type ContentEditorProps = {
  initialContent: SiteContent;
};

export default function ContentEditorPage() {
  const [content, setContent] = useState<SiteContent>(defaultSiteContent);
  const [activeTab, setActiveTab] = useState<'header' | 'footer' | 'hero' | 'courses'>('header');
  const [saved, setSaved] = useState(false);
  const [saving, setSaving] = useState(false);

  const handleSave = async () => {
    setSaving(true);
    try {
      const response = await fetch('/api/admin/content', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(content),
      });
      if (response.ok) {
        setSaved(true);
        setTimeout(() => setSaved(false), 3000);
      }
    } catch (error) {
      console.error('Failed to save content:', error);
    } finally {
      setSaving(false);
    }
  };

  const updateNested = (path: string, value: any) => {
    const keys = path.split('.');
    const newContent = JSON.parse(JSON.stringify(content));
    let obj = newContent;
    for (let i = 0; i < keys.length - 1; i++) {
      obj = obj[keys[i]];
    }
    obj[keys[keys.length - 1]] = value;
    setContent(newContent);
  };

  const addArrayItem = (path: string, newItem: any) => {
    const keys = path.split('.');
    const newContent = JSON.parse(JSON.stringify(content));
    let obj = newContent;
    for (let i = 0; i < keys.length - 1; i++) {
      obj = obj[keys[i]];
    }
    obj[keys[keys.length - 1]].push(newItem);
    setContent(newContent);
  };

  const removeArrayItem = (path: string, index: number) => {
    const keys = path.split('.');
    const newContent = JSON.parse(JSON.stringify(content));
    let obj = newContent;
    for (let i = 0; i < keys.length - 1; i++) {
      obj = obj[keys[i]];
    }
    obj[keys[keys.length - 1]].splice(index, 1);
    setContent(newContent);
  };

  const renderInput = (path: string, label: string, value: any, type = 'text') => (
    <div className="form-field">
      <label>{label}</label>
      <input
        type={type}
        value={value ?? ''}
        onChange={(e) => updateNested(path, e.target.value)}
        className="admin-input"
      />
    </div>
  );

  const renderTextarea = (path: string, label: string, value: any) => (
    <div className="form-field">
      <label>{label}</label>
      <textarea
        value={value ?? ''}
        onChange={(e) => updateNested(path, e.target.value)}
        className="admin-textarea"
        rows={4}
      />
    </div>
  );

  const renderArray = (path: string, label: string, items: any[], fields: Array<{key: string, label: string, type?: string}>) => (
    <div className="form-array">
      <div className="form-array-header">
        <h4>{label} ({items.length})</h4>
        <button 
          type="button" 
          onClick={() => addArrayItem(path, fields.reduce((acc, f) => ({ ...acc, [f.key]: f.type === 'number' ? 0 : '' }), {}))}
          className="admin-btn secondary"
        >
          Add Item
        </button>
      </div>
      {items.map((item, index) => (
        <div key={index} className="form-array-item">
          <div className="form-array-item-header">
            <span>Item {index + 1}</span>
            <button 
              type="button" 
              onClick={() => removeArrayItem(path, index)}
              className="admin-btn danger"
            >
              Remove
            </button>
          </div>
          {fields.map((field) => (
            <div key={field.key} className="form-field">
              <label>{field.label}</label>
              <input
                type={field.type || 'text'}
                value={item[field.key] ?? ''}
                onChange={(e) => {
                  const newItems = [...items];
                  newItems[index] = { ...newItems[index], [field.key]: e.target.value };
                  updateNested(path, newItems);
                }}
                className="admin-input"
              />
            </div>
          ))}
        </div>
      ))}
    </div>
  );

  return (
    <div className="admin-page">
      <div className="admin-header">
        <h1>Content Management</h1>
        <div className="admin-header-actions">
          <span className={saved ? 'saved-badge' : ''}>Saved</span>
          <button 
            onClick={handleSave} 
            disabled={saving}
            className="admin-btn primary"
          >
            {saving ? 'Saving...' : 'Save Changes'}
          </button>
        </div>
      </div>

      <div className="admin-tabs">
        <button 
          className={activeTab === 'header' ? 'active' : ''}
          onClick={() => setActiveTab('header')}
        >Header</button>
        <button 
          className={activeTab === 'footer' ? 'active' : ''}
          onClick={() => setActiveTab('footer')}
        >Footer</button>
        <button 
          className={activeTab === 'hero' ? 'active' : ''}
          onClick={() => setActiveTab('hero')}
        >Hero</button>
        <button 
          className={activeTab === 'courses' ? 'active' : ''}
          onClick={() => setActiveTab('courses')}
        >Course Sections</button>
      </div>

      <div className="admin-content">
        {activeTab === 'header' && (
          <div className="admin-section">
            <h2>Header Configuration</h2>
            
            <h3>Logo</h3>
            {renderInput('header.logo.text', 'Logo Text', content.header.logo.text)}
            {renderInput('header.logo.subtext', 'Logo Subtext', content.header.logo.subtext)}
            {renderInput('header.logo.color', 'Logo Color', content.header.logo.color, 'color')}
            {renderInput('header.logo.subtextColor', 'Subtext Color', content.header.logo.subtextColor, 'color')}

            <h3>Utility Bar</h3>
            {renderInput('header.utilityBar.phone', 'Phone Number', content.header.utilityBar.phone)}
            {renderInput('header.utilityBar.phoneLabel', 'Phone Label', content.header.utilityBar.phoneLabel)}
            {renderInput('header.utilityBar.searchPlaceholder', 'Search Placeholder', content.header.utilityBar.searchPlaceholder)}
            {renderInput('header.utilityBar.loginLink.label', 'Login Link Label', content.header.utilityBar.loginLink.label)}
            {renderInput('header.utilityBar.loginLink.href', 'Login Link URL', content.header.utilityBar.loginLink.href)}
            
            <h4>Canvas Links</h4>
            {renderArray('header.utilityBar.canvasLinks', 'Canvas Links', content.header.utilityBar.canvasLinks, [
              { key: 'label', label: 'Label' },
              { key: 'href', label: 'URL' },
              { key: 'external', label: 'External (true/false)', type: 'checkbox' },
            ])}

            <h3>Main Navigation</h3>
            {renderArray('header.navigation', 'Navigation Items', content.header.navigation, [
              { key: 'label', label: 'Label' },
              { key: 'href', label: 'URL' },
              { key: 'external', label: 'External (true/false)', type: 'checkbox' },
            ])}

            <h3>CTA Buttons</h3>
            {renderArray('header.ctaButtons', 'CTA Buttons', content.header.ctaButtons, [
              { key: 'label', label: 'Label' },
              { key: 'href', label: 'URL' },
              { key: 'variant', label: 'Variant (primary/outline)', type: 'text' },
            ])}
          </div>
        )}

        {activeTab === 'footer' && (
          <div className="admin-section">
            <h2>Footer Configuration</h2>
            
            <h3>Brand</h3>
            {renderInput('footer.brand.logo.text', 'Logo Text', content.footer.brand.logo.text)}
            {renderInput('footer.brand.logo.subtext', 'Logo Subtext', content.footer.brand.logo.subtext)}
            {renderTextarea('footer.brand.description', 'Description', content.footer.brand.description)}
            
            <h4>Social Icons</h4>
            {renderArray('footer.brand.socialIcons', 'Social Icons', content.footer.brand.socialIcons, [
              { key: 'name', label: 'Name' },
              { key: 'href', label: 'URL' },
              { key: 'path', label: 'SVG Path' },
            ])}

            <h3>Columns</h3>
            {renderArray('footer.columns', 'Footer Columns', content.footer.columns, [
              { key: 'title', label: 'Column Title' },
              { key: 'links', label: 'Links (comma separated)', type: 'textarea' },
            ])}

            <h3>Bottom Links</h3>
            {renderInput('footer.bottomLinks', 'Bottom Links (comma separated)', content.footer.bottomLinks.join(', '))}
            {renderInput('footer.copyright', 'Copyright Text', content.footer.copyright)}
          </div>
        )}

        {activeTab === 'hero' && (
          <div className="admin-section">
            <h2>Hero Configuration</h2>
            
            {renderInput('hero.title', 'Title', content.hero.title)}
            {renderTextarea('hero.subtitle', 'Subtitle', content.hero.subtitle)}
            {renderInput('hero.backgroundImage', 'Background Image URL', content.hero.backgroundImage)}
            
            <h3>CTA Buttons</h3>
            {renderArray('hero.ctaButtons', 'CTA Buttons', content.hero.ctaButtons, [
              { key: 'label', label: 'Label' },
              { key: 'href', label: 'URL' },
              { key: 'variant', label: 'Variant (primary/secondary)' },
            ])}
          </div>
        )}

        {activeTab === 'courses' && (
          <div className="admin-section">
            <h2>Course Sections</h2>
            {renderArray('courseSections', 'Course Sections', content.courseSections, [
              { key: 'id', label: 'Section ID' },
              { key: 'title', label: 'Title' },
              { key: 'subtitle', label: 'Subtitle', type: 'textarea' },
            ])}
            
            {content.courseSections.map((section, sectionIndex) => (
              <details key={section.id} className="course-section-detail">
                <summary>Courses in "{section.title}" ({section.courses.length})</summary>
                {renderArray(`courseSections.${sectionIndex}.courses`, 'Courses', section.courses, [
                  { key: 'id', label: 'ID', type: 'number' },
                  { key: 'code', label: 'Code' },
                  { key: 'term', label: 'Term' },
                  { key: 'title', label: 'Title' },
                  { key: 'description', label: 'Description', type: 'textarea' },
                  { key: 'image', label: 'Image URL' },
                  { key: 'href', label: 'Link URL' },
                  { key: 'meta', label: 'Meta (comma separated)', type: 'textarea' },
                ])}
              </details>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

// Styles
const style = document.createElement('style');
style.textContent = `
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
`;
document.head.appendChild(style);