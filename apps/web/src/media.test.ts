import { describe, expect, it } from "vitest";
import type { Item } from "./api";
import { itemMedia, itemPreviewText, thumbnailUrl } from "./media";

function item(overrides: Partial<Item> = {}): Item {
  return {
    id: "item-1",
    title: "Media",
    body: "",
    created_at: "2026-12-14T00:00:00Z",
    updated_at: "2026-12-14T00:00:00Z",
    version: 1,
    lifecycle: "active",
    tags: [],
    collections: [],
    relations: [],
    blocks: { schema_version: 1, blocks: [] },
    ...overrides,
  };
}

describe("media", () => {
  it("extracts image and attachment blocks", () => {
    const media = itemMedia(
      item({
        blocks: {
          schema_version: 1,
          blocks: [
            {
              id: "image-1",
              kind: "image",
              text: "",
              marks: [],
              data: {
                type: "image",
                src: "/api/assets/photo",
                alt: "Photo",
                caption: "Caption",
              },
              children: [],
            },
            {
              id: "file-1",
              kind: "attachment",
              text: "",
              marks: [],
              data: {
                type: "attachment",
                name: "notes.pdf",
                path: "/api/assets/file",
                mime: "application/pdf",
                size: 2048,
              },
              children: [],
            },
          ],
        },
      }),
    );

    expect(media.images).toEqual([
      {
        id: "image-1",
        src: "/api/assets/photo",
        alt: "Photo",
        caption: "Caption",
      },
    ]);
    expect(media.attachments[0]).toMatchObject({
      name: "notes.pdf",
      path: "/api/assets/file",
      mime: "application/pdf",
      size: 2048,
    });
  });

  it("falls back to legacy body markdown", () => {
    const media = itemMedia(
      item({
        body: "![Old](/api/assets/old)\n\n[attachment:doc.pdf](/api/assets/doc)",
      }),
    );
    expect(media.images[0]).toMatchObject({ src: "/api/assets/old", alt: "Old" });
    expect(media.attachments[0]).toMatchObject({
      name: "doc.pdf",
      path: "/api/assets/doc",
    });
  });

  it("builds thumbnails and strips media from the preview", () => {
    expect(thumbnailUrl("/api/assets/abc")).toBe("/api/assets/abc/thumbnail");
    expect(thumbnailUrl("https://example.com/a.png")).toBe("https://example.com/a.png");
    expect(
      itemPreviewText(
        item({
          body: "Hello\n\n![x](/api/assets/x)\n\n[attachment:a.pdf](/api/assets/a)",
        }),
      ),
    ).toBe("Hello");
  });
});
