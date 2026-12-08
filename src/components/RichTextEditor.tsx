
import { useEffect, useRef } from "react";
import { useEditor, EditorContent } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import Underline from "@tiptap/extension-underline";
import Link from "@tiptap/extension-link";

type RichTextEditorProps = {
  content: string;
  setContent: (content: string) => void;
};

function getEditorContent(content: string) {
  if (content) {
    try {
      const parsed = JSON.parse(content);

      if (parsed?.type === "doc") {
        return parsed;
      }
    } catch {
      // Existing plain-text entry
    }
  }

  return {
    type: "doc",
    content: [
      {
        type: "paragraph",
        content: content
          ? [{ type: "text", text: content }]
          : [],
      },
    ],
  };
}

function RichTextEditor({
  content,
  setContent,
}: RichTextEditorProps) {
  const lastEmittedContent = useRef(content);
  const editor = useEditor({
    extensions: [
      StarterKit,
      Underline,
      Link.configure({
        openOnClick: false,
        autolink: true,
        defaultProtocol: "https",
      }),
    ],
    content: getEditorContent(content),
    immediatelyRender: false,
    onUpdate: ({ editor }) => {
      const updatedContent = JSON.stringify(editor.getJSON());

      lastEmittedContent.current = updatedContent;
      setContent(updatedContent);
    },
  });

  useEffect(() => {
    if (!editor) return;

    if (content === lastEmittedContent.current) {
      return;
    }

    lastEmittedContent.current = content;

    editor.commands.setContent(
      getEditorContent(content),
      { emitUpdate: false }
    );
  }, [editor, content]);

  return (
    <div className="rich-text-editor">
      {editor && (
        <div className="editor-toolbar">
          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleBold().run()}
            title="Bold"
          >
            <strong>B</strong>
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleItalic().run()}
            title="Italic"
          >
            <em>I</em>
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleUnderline().run()}
            title="Underline"
          >
            <u>U</u>
          </button>

          <span className="toolbar-divider"></span>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() =>
              editor.chain().focus().toggleHeading({ level: 1 }).run()
            }
            title="Heading 1"
          >
            H1
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() =>
              editor.chain().focus().toggleHeading({ level: 2 }).run()
            }
            title="Heading 2"
          >
            H2
          </button>

          <span className="toolbar-divider"></span>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleBulletList().run()}
            title="Bullet list"
          >
            • List
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().toggleOrderedList().run()}
            title="Numbered list"
          >
            1. List
          </button>

          <span className="toolbar-divider"></span>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => {
              const url = window.prompt("Enter the link URL:");

              if (url) {
                editor.chain().focus().extendMarkRange("link").setLink({
                  href: url,
                }).run();
              }
            }}
            title="Add link"
          >
            Link
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().unsetLink().run()}
            title="Remove link"
          >
            Unlink
          </button>

          <span className="toolbar-divider"></span>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().undo().run()}
            disabled={!editor.can().undo()}
            title="Undo"
          >
            ↶
          </button>

          <button
            type="button"
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => editor.chain().focus().redo().run()}
            disabled={!editor.can().redo()}
            title="Redo"
          >
            ↷
          </button>
        </div>
      )}

      <EditorContent editor={editor} />
    </div>
  );
}

export default RichTextEditor;
