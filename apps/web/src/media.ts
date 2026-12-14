import type { Item, StructuredBlock } from "./api";
import { normalizeMediaBlocks } from "./blocks";

export type MediaImage = {
  id: string;
  src: string;
  alt: string;
  caption: string;
};

export type MediaAttachment = {
  id: string;
  name: string;
  path: string;
  mime: string;
  size?: number;
};

export type ItemMedia = {
  images: MediaImage[];
  attachments: MediaAttachment[];
};

function flattenBlocks(blocks: StructuredBlock[]): StructuredBlock[] {
  return blocks.flatMap((block) => [block, ...flattenBlocks(block.children)]);
}

export function thumbnailUrl(src: string): string {
  return /^\/api\/assets\/[^/]+$/.test(src) ? `${src}/thumbnail` : src;
}

export function formatFileSize(bytes?: number): string {
  if (!bytes || bytes < 0) return "";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function legacyMedia(body: string): ItemMedia {
  const images: MediaImage[] = [];
  const attachments: MediaAttachment[] = [];
  const imagePattern = /!\[([^\]]*)\]\(([^)\s]+)\)/g;
  const attachmentPattern = /\[attachment:([^\]]*)\]\(([^)\s]+)\)/g;

  for (const match of body.matchAll(imagePattern)) {
    images.push({
      id: `legacy-image-${images.length}`,
      src: match[2],
      alt: match[1] || "图片",
      caption: "",
    });
  }
  for (const match of body.matchAll(attachmentPattern)) {
    attachments.push({
      id: `legacy-attachment-${attachments.length}`,
      name: match[1] || "附件",
      path: match[2],
      mime: "",
    });
  }
  return { images, attachments };
}

export function itemMedia(item: Item): ItemMedia {
  const blocks = item.blocks?.blocks ?? [];
  if (blocks.length === 0) return legacyMedia(item.body);

  const images: MediaImage[] = [];
  const attachments: MediaAttachment[] = [];
  for (const block of flattenBlocks(normalizeMediaBlocks(blocks))) {
    const data = block.data as Record<string, unknown>;
    if (block.kind === "image") {
      const src = String(data.src ?? "").trim();
      if (!src) continue;
      images.push({
        id: block.id,
        src,
        alt: String(data.alt ?? "").trim() || "图片",
        caption: String(data.caption ?? "").trim(),
      });
    } else if (block.kind === "attachment") {
      const path = String(data.path ?? "").trim();
      if (!path) continue;
      const size = Number(data.size);
      attachments.push({
        id: block.id,
        name: String(data.name ?? "").trim() || "附件",
        path,
        mime: String(data.mime ?? "").trim(),
        size: Number.isFinite(size) && size > 0 ? size : undefined,
      });
    }
  }
  return { images, attachments };
}

export function itemPreviewText(item: Item, limit = 240): string {
  const blocks = item.blocks?.blocks ?? [];
  if (blocks.length > 0) {
    const text = flattenBlocks(normalizeMediaBlocks(blocks))
      .filter((block) =>
        ["paragraph", "heading1", "heading2", "quote", "bullet", "callout"].includes(
          block.kind,
        ),
      )
      .map((block) => block.text.trim())
      .filter(Boolean)
      .join(" ");
    if (text) return text.slice(0, limit);
  }

  return item.body
    .replace(/!\[[^\]]*\]\([^)\s]+\)/g, "")
    .replace(/\[attachment:[^\]]*\]\([^)\s]+\)/g, "")
    .replace(/[ \t]+\n/g, "\n")
    .trim()
    .slice(0, limit);
}
