import { useRef } from "react";
import { normalizeBlocks, type RichBlock } from "./blocks";
import { formatFileSize, thumbnailUrl } from "./media";

const KINDS: { id: RichBlock["kind"]; label: string }[] = [
  { id: "paragraph", label: "段落" },
  { id: "heading1", label: "标题 1" },
  { id: "heading2", label: "标题 2" },
  { id: "quote", label: "引用" },
  { id: "bullet", label: "列表项" },
  { id: "code", label: "代码" },
  { id: "table", label: "表格" },
  { id: "image", label: "图片" },
  { id: "attachment", label: "附件" },
  { id: "callout", label: "Callout" },
];

type Props = {
  blocks: RichBlock[];
  onChange: (blocks: RichBlock[], markdown: string) => void;
  onPromptLink?: (apply: (href: string) => void) => void;
};

function clone(blocks: RichBlock[]): RichBlock[] {
  return structuredClone(blocks);
}

export default function BlockEditor({ blocks, onChange, onPromptLink }: Props) {
  const history = useRef<RichBlock[][]>([]);
  const redo = useRef<RichBlock[][]>([]);
  const textareas = useRef(new Map<string, HTMLTextAreaElement>());

  function commit(next: RichBlock[], record = true) {
    const normalized = normalizeBlocks(next);
    if (record) {
      history.current.push(clone(normalizeBlocks(blocks)));
      redo.current = [];
    }
    onChange(normalized, "");
  }

  function undo() {
    const previous = history.current.pop();
    if (!previous) return;
    redo.current.push(clone(normalizeBlocks(blocks)));
    onChange(previous, "");
  }

  function redoLast() {
    const next = redo.current.pop();
    if (!next) return;
    history.current.push(clone(normalizeBlocks(blocks)));
    onChange(next, "");
  }

  function update(path: number[], patch: Partial<RichBlock>) {
    const next = clone(normalizeBlocks(blocks));
    let list = next;
    let target: RichBlock | undefined;
    for (let index = 0; index < path.length; index += 1) {
      target = list[path[index]];
      if (!target) return;
      if (index < path.length - 1) {
        list = target.children;
      }
    }
    if (!target) return;
    Object.assign(target, patch);
    commit(next);
  }

  function remove(path: number[]) {
    const next = clone(normalizeBlocks(blocks));
    const parent = path.length > 1 ? getAt(next, path.slice(0, -1)) : undefined;
    const list = parent ? parent.children : next;
    const index = path[path.length - 1];
    if (list.length === 1 && !parent) {
      list[0] = normalizeBlocks([])[0];
    } else {
      list.splice(index, 1);
    }
    commit(next);
  }

  function move(path: number[], direction: -1 | 1) {
    const next = clone(normalizeBlocks(blocks));
    const parent = path.length > 1 ? getAt(next, path.slice(0, -1)) : undefined;
    const list = parent ? parent.children : next;
    const index = path[path.length - 1];
    const target = index + direction;
    if (target < 0 || target >= list.length) return;
    [list[index], list[target]] = [list[target], list[index]];
    commit(next);
  }

  function addChild(path: number[]) {
    const next = clone(normalizeBlocks(blocks));
    const parent = getAt(next, path);
    if (!parent || parent.kind !== "bullet") return;
    parent.children.push({ ...normalizeBlocks([])[0], kind: "paragraph", text: "" });
    commit(next);
  }

  function applyMark(block: RichBlock, kind: "bold" | "italic" | "code" | "link") {
    const textarea = textareas.current.get(block.id);
    if (!textarea) return;
    const start = textarea.selectionStart;
    const end = textarea.selectionEnd;
    if (start === end) return;

    const addMark = (href?: string) => {
      const marks = block.marks.filter(
        (mark) => !(mark.start === start && mark.end === end && mark.kind === kind),
      );
      marks.push({ start, end, kind, ...(href ? { href } : {}) });
      updatePathForId(block.id, { marks });
    };

    if (kind === "link") {
      onPromptLink?.((href) => {
        const value = href.trim();
        if (value) addMark(value);
      });
      return;
    }
    addMark();
  }

  function updatePathForId(id: string, patch: Partial<RichBlock>) {
    const next = clone(normalizeBlocks(blocks));
    const target = findById(next, id);
    if (!target) return;
    Object.assign(target, patch);
    commit(next);
  }

  return (
    <div
      className="block-editor"
      onKeyDown={(event) => {
        if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "z") {
          event.preventDefault();
          if (event.shiftKey) redoLast();
          else undo();
        }
      }}
    >
      <div className="block-history">
        <button type="button" className="small" onClick={undo} disabled={history.current.length === 0}>
          撤销
        </button>
        <button type="button" className="small" onClick={redoLast} disabled={redo.current.length === 0}>
          重做
        </button>
      </div>
      {normalizeBlocks(blocks).map((block, index) => (
        <BlockNode
          key={block.id}
          block={block}
          path={[index]}
          textareas={textareas.current}
          onUpdate={update}
          onRemove={remove}
          onMove={move}
          onAddChild={addChild}
          onMark={applyMark}
        />
      ))}
      <button type="button" className="block-add" onClick={() => commit([...blocks, normalizeBlocks([])[0]])}>
        + 添加块
      </button>
    </div>
  );
}

function getAt(blocks: RichBlock[], path: number[]): RichBlock | undefined {
  let list = blocks;
  let current: RichBlock | undefined;
  for (const index of path) {
    current = list[index];
    if (!current) return undefined;
    list = current.children;
  }
  return current;
}

function findById(blocks: RichBlock[], id: string): RichBlock | undefined {
  for (const block of blocks) {
    if (block.id === id) return block;
    const child = findById(block.children, id);
    if (child) return child;
  }
  return undefined;
}

type NodeProps = {
  block: RichBlock;
  path: number[];
  textareas: Map<string, HTMLTextAreaElement>;
  onUpdate: (path: number[], patch: Partial<RichBlock>) => void;
  onRemove: (path: number[]) => void;
  onMove: (path: number[], direction: -1 | 1) => void;
  onAddChild: (path: number[]) => void;
  onMark: (block: RichBlock, kind: "bold" | "italic" | "code" | "link") => void;
};

function BlockNode({
  block,
  path,
  textareas,
  onUpdate,
  onRemove,
  onMove,
  onAddChild,
  onMark,
}: NodeProps) {
  const data = block.data as Record<string, unknown>;
  const depth = path.length - 1;
  return (
    <div className={`block-node depth-${depth}`}>
      <div className="block-row">
        <div className="block-controls">
          <select
            value={block.kind}
            onChange={(event) => {
              const kind = event.target.value as RichBlock["kind"];
              const fresh = normalizeBlocks([])[0];
              onUpdate(path, {
                kind,
                data:
                  kind === "table"
                    ? { type: "table", headers: ["列 1", "列 2"], rows: [["", ""]] }
                    : kind === "image"
                      ? { type: "image", src: "", alt: "", caption: "" }
                      : kind === "attachment"
                        ? { type: "attachment", name: "", path: "", mime: "" }
                        : kind === "callout"
                          ? { type: "callout", tone: "note" }
                          : { type: "none" },
                children: kind === "bullet" ? block.children : [],
                id: fresh.id,
              });
            }}
            aria-label={`块类型 ${path.join("-")}`}
          >
            {KINDS.map((kind) => (
              <option key={kind.id} value={kind.id}>
                {kind.label}
              </option>
            ))}
          </select>
          <button type="button" className="block-move" onClick={() => onMove(path, -1)} aria-label="上移块">
            ↑
          </button>
          <button type="button" className="block-move" onClick={() => onMove(path, 1)} aria-label="下移块">
            ↓
          </button>
          <button type="button" className="block-remove" onClick={() => onRemove(path)} aria-label="删除块">
            ×
          </button>
        </div>
        <div className="block-body">
          {block.kind === "table" ? (
            <TableEditor block={block} data={data} onUpdate={(next) => onUpdate(path, { data: next })} />
          ) : block.kind === "image" ? (
            <div className="rich-fields">
              {String(data.src ?? "") ? (
                <div className="media-edit-preview">
                  <img
                    src={thumbnailUrl(String(data.src))}
                    alt={String(data.alt ?? "")}
                    loading="lazy"
                    onError={(event) => {
                      const imageElement = event.currentTarget;
                      if (imageElement.dataset.fallback === "1") return;
                      imageElement.dataset.fallback = "1";
                      imageElement.src = String(data.src);
                    }}
                  />
                  <span>{String(data.alt ?? "") || "已上传图片"}</span>
                </div>
              ) : (
                <p className="hint">上传图片，或展开高级填写图片地址。</p>
              )}
              <input
                value={String(data.alt ?? "")}
                onChange={(event) => onUpdate(path, { data: { ...data, type: "image", alt: event.target.value } })}
                placeholder="替代文本 alt"
                aria-label="图片替代文本"
              />
              <input
                value={String(data.caption ?? "")}
                onChange={(event) => onUpdate(path, { data: { ...data, type: "image", caption: event.target.value } })}
                placeholder="图片说明 caption"
                aria-label="图片说明"
              />
              <details className="media-advanced">
                <summary>图片地址（高级）</summary>
                <input
                  value={String(data.src ?? "")}
                  onChange={(event) => onUpdate(path, { data: { ...data, type: "image", src: event.target.value } })}
                  placeholder="图片 URL / /api/assets/<id>"
                  aria-label="图片地址"
                />
              </details>
            </div>
          ) : block.kind === "attachment" ? (
            <div className="rich-fields">
              {String(data.path ?? "") ? (
                <a
                  className="media-edit-file"
                  href={String(data.path)}
                  download={String(data.name ?? "")}
                  aria-label={`下载 ${String(data.name ?? "附件")}`}
                >
                  <span className="media-file-icon" aria-hidden="true">↧</span>
                  <span className="media-file-copy">
                    <strong>{String(data.name ?? "") || "附件"}</strong>
                    <small>
                      {String(data.mime ?? "") || "文件"}
                      {Number(data.size) > 0 ? ` · ${formatFileSize(Number(data.size))}` : ""}
                    </small>
                  </span>
                  <span className="media-file-action">下载</span>
                </a>
              ) : (
                <p className="hint">上传附件，或展开高级填写路径。</p>
              )}
              <details className="media-advanced">
                <summary>文件名 / 路径 / MIME（高级）</summary>
                <input
                  value={String(data.name ?? "")}
                  onChange={(event) => onUpdate(path, { data: { ...data, type: "attachment", name: event.target.value } })}
                  placeholder="文件名"
                  aria-label="附件文件名"
                />
                <input
                  value={String(data.path ?? "")}
                  onChange={(event) => onUpdate(path, { data: { ...data, type: "attachment", path: event.target.value } })}
                  placeholder="路径 / 资产 URL"
                  aria-label="附件路径"
                />
                <input
                  value={String(data.mime ?? "")}
                  onChange={(event) => onUpdate(path, { data: { ...data, type: "attachment", mime: event.target.value } })}
                  placeholder="MIME"
                  aria-label="附件 MIME"
                />
              </details>
            </div>
          ) : block.kind === "callout" ? (
            <div className="rich-fields">
              <select
                value={String(data.tone ?? "note")}
                onChange={(event) => onUpdate(path, { data: { ...data, type: "callout", tone: event.target.value } })}
              >
                <option value="note">Note</option>
                <option value="tip">Tip</option>
                <option value="warning">Warning</option>
                <option value="danger">Danger</option>
              </select>
              <textarea
                value={block.text}
                onChange={(event) => onUpdate(path, { text: event.target.value })}
                placeholder="Callout 内容"
                rows={2}
              />
            </div>
          ) : (
            <>
              <div className="mark-toolbar">
                {(["bold", "italic", "code", "link"] as const).map((kind) => (
                  <button key={kind} type="button" className="small" onClick={() => onMark(block, kind)}>
                    {kind === "bold" ? "B" : kind === "italic" ? "I" : kind === "code" ? "</>" : "Link"}
                  </button>
                ))}
                {block.marks.length > 0 ? <span className="hint">{block.marks.length} marks</span> : null}
              </div>
              <textarea
                ref={(element) => {
                  if (element) textareas.set(block.id, element);
                  else textareas.delete(block.id);
                }}
                className={`block-input ${block.kind}`}
                value={block.text}
                onChange={(event) => {
                  const text = event.target.value;
                  onUpdate(path, {
                    text,
                    marks: block.marks.filter((mark) => mark.end <= text.length),
                  });
                }}
                rows={block.kind === "code" ? 4 : 2}
                placeholder={placeholderFor(block.kind)}
              />
            </>
          )}
          {block.kind === "bullet" ? (
            <button type="button" className="small block-add-child" onClick={() => onAddChild(path)}>
              + 子块
            </button>
          ) : null}
        </div>
      </div>
      {block.children.map((child, index) => (
        <BlockNode
          key={child.id}
          block={child}
          path={[...path, index]}
          textareas={textareas}
          onUpdate={onUpdate}
          onRemove={onRemove}
          onMove={onMove}
          onAddChild={onAddChild}
          onMark={onMark}
        />
      ))}
    </div>
  );
}

function TableEditor({
  block,
  data,
  onUpdate,
}: {
  block: RichBlock;
  data: Record<string, unknown>;
  onUpdate: (data: RichBlock["data"]) => void;
}) {
  const headers = (data.headers as string[]) ?? [""];
  const rows = (data.rows as string[][]) ?? [[]];
  function setTable(nextHeaders: string[], nextRows: string[][]) {
    onUpdate({ type: "table", headers: nextHeaders, rows: nextRows });
  }
  return (
    <div className="table-editor">
      <div className="table-row">
        {headers.map((header, index) => (
          <input
            key={`h-${index}`}
            value={header}
            onChange={(event) => {
              const next = [...headers];
              next[index] = event.target.value;
              setTable(next, rows);
            }}
            placeholder={`列 ${index + 1}`}
          />
        ))}
      </div>
      {rows.map((row, rowIndex) => (
        <div className="table-row" key={`r-${rowIndex}`}>
          {headers.map((_, colIndex) => (
            <input
              key={`c-${rowIndex}-${colIndex}`}
              value={row[colIndex] ?? ""}
              onChange={(event) => {
                const next = rows.map((value) => [...value]);
                next[rowIndex][colIndex] = event.target.value;
                setTable(headers, next);
              }}
            />
          ))}
        </div>
      ))}
      <div className="table-actions">
        <button type="button" className="small" onClick={() => setTable([...headers, `列 ${headers.length + 1}`], rows.map((row) => [...row, ""]))}>
          + 列
        </button>
        <button type="button" className="small" onClick={() => setTable(headers, [...rows, headers.map(() => "")])}>
          + 行
        </button>
        <span className="hint">{block.text || "table"}</span>
      </div>
    </div>
  );
}

function placeholderFor(kind: RichBlock["kind"]): string {
  switch (kind) {
    case "heading1":
      return "一级标题";
    case "heading2":
      return "二级标题";
    case "quote":
      return "引用";
    case "bullet":
      return "列表项";
    case "code":
      return "代码";
    default:
      return "写点什么…";
  }
}
