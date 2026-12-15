import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { Collection } from "./api";

function parseLabels(value: string): string[] {
  const seen = new Set<string>();
  const result: string[] = [];
  for (const part of value.split(/[,，]/)) {
    const label = part.trim();
    if (label && !seen.has(label)) {
      seen.add(label);
      result.push(label);
    }
  }
  return result;
}

export default function CollectionPicker({
  id,
  value,
  options,
  onChange,
}: {
  id: string;
  value: string;
  options: Collection[];
  onChange: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const [dropUp, setDropUp] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const selected = useMemo(() => parseLabels(value), [value]);
  const filtered = useMemo(() => {
    const needle = search.trim().toLocaleLowerCase();
    if (!needle) return options;
    return options.filter((collection) =>
      collection.name.toLocaleLowerCase().includes(needle),
    );
  }, [options, search]);

  useLayoutEffect(() => {
    if (!open) return;
    const rect = root.current?.getBoundingClientRect();
    if (!rect) return;
    const spaceBelow = window.innerHeight - rect.bottom;
    const spaceAbove = rect.top;
    setDropUp(spaceBelow < 320 && spaceAbove > spaceBelow);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const closeOnOutside = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) setOpen(false);
    };
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    document.addEventListener("pointerdown", closeOnOutside);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutside);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [open]);

  function toggle(name: string, checked: boolean) {
    const next = checked
      ? [...new Set([...selected, name])]
      : selected.filter((label) => label !== name);
    onChange(next.join(", "));
  }

  return (
    <div className="collection-picker" ref={root}>
      <div className="collection-picker-input">
        <input
          id={id}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          onFocus={() => setOpen(true)}
          placeholder="reading, work"
          aria-label="集合（逗号分隔）"
          aria-expanded={open}
          aria-controls={`${id}-panel`}
        />
        <button
          type="button"
          className="collection-picker-toggle"
          aria-label="展开集合列表"
          aria-expanded={open}
          onClick={() => setOpen((previous) => !previous)}
        >
          ▾
        </button>
      </div>
      {open ? (
        <div
          className={`collection-picker-panel${dropUp ? " up" : ""}`}
          id={`${id}-panel`}
          role="dialog"
          aria-label="选择集合"
        >
          <input
            className="collection-picker-search"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            placeholder="筛选集合…"
            aria-label="筛选集合"
          />
          <div className="collection-picker-options">
            {filtered.length === 0 ? (
              <p className="hint">没有匹配的集合。</p>
            ) : (
              filtered.map((collection) => (
                <label className="collection-picker-option" key={collection.id}>
                  <input
                    type="checkbox"
                    checked={selected.includes(collection.name)}
                    onChange={(event) =>
                      toggle(collection.name, event.target.checked)
                    }
                  />
                  <span>{collection.name}</span>
                </label>
              ))
            )}
          </div>
          <div className="collection-picker-footer">
            <small>{selected.length} 个已选</small>
            {selected.length > 0 ? (
              <button type="button" className="small" onClick={() => onChange("")}>
                清空
              </button>
            ) : null}
            <button type="button" className="small primary" onClick={() => setOpen(false)}>
              完成
            </button>
          </div>
        </div>
      ) : null}
    </div>
  );
}
