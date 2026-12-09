import { useEffect, useRef, useState } from "react";
import {
  parseBlocks,
  serializeBlocks,
  type Block,
  type BlockKind,
} from "./blocks";

const KINDS: { id: BlockKind; label: string }[] = [
  { id: "paragraph", label: "段落" },
  { id: "heading1", label: "标题 1" },
  { id: "heading2", label: "标题 2" },
  { id: "quote", label: "引用" },
  { id: "bullet", label: "列表项" },
  { id: "code", label: "代码" },
];

type Props = {
  value: string;
  onChange: (value: string) => void;
};

export default function BlockEditor({ value, onChange }: Props) {
  const [blocks, setBlocks] = useState<Block[]>(() => parseBlocks(value));
  const lastValue = useRef(value);

  useEffect(() => {
    if (value !== lastValue.current) {
      setBlocks(parseBlocks(value));
      lastValue.current = value;
    }
  }, [value]);

  function commit(next: Block[]) {
    setBlocks(next);
    const serialized = serializeBlocks(next);
    lastValue.current = serialized;
    onChange(serialized);
  }

  function update(index: number, patch: Partial<Block>) {
    commit(
      blocks.map((block, current) =>
        current === index ? { ...block, ...patch } : block,
      ),
    );
  }

  function addBlock() {
    commit([...blocks, { kind: "paragraph", text: "" }]);
  }

  function removeBlock(index: number) {
    if (blocks.length === 1) {
      commit([{ kind: "paragraph", text: "" }]);
      return;
    }
    commit(blocks.filter((_, current) => current !== index));
  }

  function moveBlock(index: number, direction: -1 | 1) {
    const target = index + direction;
    if (target < 0 || target >= blocks.length) {
      return;
    }
    const next = [...blocks];
    [next[index], next[target]] = [next[target], next[index]];
    commit(next);
  }

  return (
    <div className="block-editor">
      {blocks.map((block, index) => (
        <div className="block-row" key={index}>
          <div className="block-controls">
            <select
              value={block.kind}
              onChange={(event) =>
                update(index, { kind: event.target.value as BlockKind })
              }
              aria-label={`第 ${index + 1} 块类型`}
            >
              {KINDS.map((kind) => (
                <option key={kind.id} value={kind.id}>
                  {kind.label}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="block-move"
              onClick={() => moveBlock(index, -1)}
              disabled={index === 0}
              aria-label="上移块"
            >
              ↑
            </button>
            <button
              type="button"
              className="block-move"
              onClick={() => moveBlock(index, 1)}
              disabled={index === blocks.length - 1}
              aria-label="下移块"
            >
              ↓
            </button>
            <button
              type="button"
              className="block-remove"
              onClick={() => removeBlock(index)}
              aria-label="删除块"
            >
              ×
            </button>
          </div>
          <textarea
            className={`block-input ${block.kind}`}
            value={block.text}
            onChange={(event) => update(index, { text: event.target.value })}
            rows={block.kind === "code" ? 4 : 2}
            placeholder={placeholderFor(block.kind)}
          />
        </div>
      ))}
      <button type="button" className="block-add" onClick={addBlock}>
        + 添加块
      </button>
    </div>
  );
}

function placeholderFor(kind: BlockKind): string {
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
