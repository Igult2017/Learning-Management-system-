"use client";

import { useEditor, EditorContent } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import Link from "@tiptap/extension-link";
import Image from "@tiptap/extension-image";
import CodeBlockLowlight from "@tiptap/extension-code-block-lowlight";
import Placeholder from "@tiptap/extension-placeholder";
import { common, createLowlight } from "lowlight";
import { useState, useCallback } from "react";

const lowlight = createLowlight(common);

interface DiscussionEditorProps {
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  disabled?: boolean;
  onMediaUpload?: (files: File[]) => Promise<Array<{
    mediaType: "image" | "video" | "audio" | "document";
    url: string;
    filename: string;
    sizeBytes: number;
    durationSeconds?: number;
    thumbnailUrl?: string;
  }>>;
  mediaAttachments?: Array<{
    mediaType: "image" | "video" | "audio" | "document";
    url: string;
    filename: string;
    sizeBytes: number;
    durationSeconds?: number;
    thumbnailUrl?: string;
  }>;
  onMediaRemove?: (index: number) => void;
}

export function DiscussionEditor({
  value,
  onChange,
  placeholder = "Write your reply...",
  disabled = false,
  onMediaUpload,
  mediaAttachments = [],
  onMediaRemove,
}: DiscussionEditorProps) {
  const [mediaFiles, setMediaFiles] = useState<File[]>([]);
  const [uploadingMedia, setUploadingMedia] = useState(false);

  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        codeBlock: false, // We use CodeBlockLowlight instead
      }),
      Link.configure({
        openOnClick: false,
        HTMLAttributes: {
          class: "tiptap-link",
          target: "_blank",
          rel: "noopener noreferrer",
        },
      }),
      Image.configure({
        HTMLAttributes: {
          class: "tiptap-image",
        },
      }),
      CodeBlockLowlight.configure({
        lowlight,
      }),
      Placeholder.configure({
        placeholder,
      }),
    ],
    content: value,
    editable: !disabled,
    onUpdate: ({ editor }) => {
      onChange(editor.getHTML());
    },
    editorProps: {
      attributes: {
        class: "tiptap-editor",
      },
    },
  });

  const handleMediaFileChange = useCallback(
    async (e: React.ChangeEvent<HTMLInputElement>) => {
      if (!e.target.files || !onMediaUpload) return;

      const files = Array.from(e.target.files);
      const allowedTypes = ["image/", "video/", "audio/", "application/pdf"];
      const maxSize = 50 * 1024 * 1024; // 50MB

      for (const file of files) {
        const isAllowed = allowedTypes.some((type) => file.type.startsWith(type));
        if (!isAllowed) {
          alert(`File type ${file.type} not allowed`);
          return;
        }
        if (file.size > maxSize) {
          alert(`File ${file.name} exceeds 50MB limit`);
          return;
        }
      }

      setUploadingMedia(true);
      try {
        const attachments = await onMediaUpload(files);
        // Insert media into editor
        if (editor) {
          attachments.forEach((attachment) => {
            if (attachment.mediaType === "image") {
              editor.chain().focus().setImage({ src: attachment.url }).run();
            } else {
              // For video/audio/document, insert as link with label
              const label = `[${attachment.mediaType.toUpperCase()}] ${attachment.filename}`;
              editor.chain().focus().setLink({ href: attachment.url }).run();
              // Replace the link text with our label
              editor.chain().focus().deleteRange({ from: editor.state.selection.from - label.length, to: editor.state.selection.from }).run();
            }
          }
        }
      } catch (err) {
        console.error("Media upload failed:", err);
        alert("Failed to process media files");
      } finally {
        setUploadingMedia(false);
      }
    },
    [editor, onMediaUpload]
  );

  const addLink = useCallback(() => {
    if (!editor) return;
    const url = prompt("Enter URL:");
    if (url) {
      editor.chain().focus().extendMarkRange("link").setLink({ href: url }).run();
    }
  }, [editor]);

  const removeMediaFile = useCallback(
    (index: number) => {
      onMediaRemove?.(index);
    },
    [onMediaRemove]
  );

  if (!editor) {
    return (
      <div className="editor-loading">
        Loading editor...
      </div>
    );
  }

  return (
    <div className="discussion-editor">
      {/* Toolbar */}
      <div className="tiptap-toolbar" role="toolbar">
        <div className="toolbar-group">
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleHeading({ level: 1 }).run()}
            disabled={disabled || !editor.can().toggleHeading({ level: 1 })}
            title="Heading 1"
          >
            H1
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
            disabled={disabled || !editor.can().toggleHeading({ level: 2 })}
            title="Heading 2"
          >
            H2
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleHeading({ level: 3 }).run()}
            disabled={disabled || !editor.can().toggleHeading({ level: 3 })}
            title="Heading 3"
          >
            H3
          </button>
        </div>

        <div className="toolbar-divider" />

        <div className="toolbar-group">
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleBold().run()}
            disabled={disabled || !editor.can().toggleBold()}
            title="Bold (Ctrl+B)"
          >
            <strong>B</strong>
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleItalic().run()}
            disabled={disabled || !editor.can().toggleItalic()}
            title="Italic (Ctrl+I)"
          >
            <em>I</em>
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleStrike().run()}
            disabled={disabled || !editor.can().toggleStrike()}
            title="Strikethrough"
          >
            <s>S</s>
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleCode().run()}
            disabled={disabled || !editor.can().toggleCode()}
            title="Inline Code"
          >
            </> </>
          </button>
        </div>

        <div className="toolbar-divider" />

        <div className="toolbar-group">
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleBulletList().run()}
            disabled={disabled || !editor.can().toggleBulletList()}
            title="Bullet List"
          >
            • List
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleOrderedList().run()}
            disabled={disabled || !editor.can().toggleOrderedList()}
            title="Numbered List"
          >
            1. List
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().toggleBlockquote().run()}
            disabled={disabled || !editor.can().toggleBlockquote()}
            title="Quote"
          >
            ⟫
          </button>
        </div>

        <div className="toolbar-divider" />

        <div className="toolbar-group">
          <button
            type="button"
            onClick={addLink}
            disabled={disabled || !editor.can().setLink({ href: "" })}
            title="Add Link (Ctrl+K)"
          >
            🔗 Link
          </button>
          <button
            type="button"
            onClick={() => editor.chain().focus().setCodeBlock().run()}
            disabled={disabled || !editor.can().setCodeBlock()}
            title="Code Block"
          >
            { } Code
          </button>
        </div>

        <div className="toolbar-divider" />

        <div className="toolbar-group">
          <label className="media-upload-label">
            <input
              type="file"
              multiple
              accept="image/*,video/*,audio/*,application/pdf"
              onChange={handleMediaFileChange}
              disabled={disabled || uploadingMedia}
              style={{ display: "none" }}
            />
            <span className="media-upload-button" title="Attach media (images, video, audio, PDF - max 50MB each)">
              📎 Media
            </span>
          </label>
          {uploadingMedia && <span className="upload-status">Uploading...</span>}
        </div>

        {/* Media attachments preview */}
        {mediaAttachments.length > 0 && (
          <div className="media-attachments-preview">
            {mediaAttachments.map((attachment, index) => (
              <div key={index} className="media-attachment-item">
                <span className="attachment-icon">
                  {attachment.mediaType === "image" && "🖼️"}
                  {attachment.mediaType === "video" && "🎥"}
                  {attachment.mediaType === "audio" && "🎵"}
                  {attachment.mediaType === "document" && "📄"}
                </span>
                <span className="attachment-filename">
                  {attachment.filename} ({Math.round(attachment.sizeBytes / 1024)} KB)
                </span>
                <button
                  type="button"
                  className="btn-remove-attachment"
                  onClick={() => onMediaRemove?.(index)}
                  disabled={disabled}
                  aria-label="Remove attachment"
                >
                  ×
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Editor Content */}
      <div className="tiptap-editor-container">
        <EditorContent editor={editor} />
      </div>

      {uploadingMedia && (
        <div className="upload-overlay">
          <div className="upload-spinner" />
          <span>Processing media...</span>
        </div>
      )}
    </div>
  );
}