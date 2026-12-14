import type { Item } from "./api";
import { formatFileSize, itemMedia, thumbnailUrl, type MediaImage } from "./media";

type Props = {
  item: Item;
  onOpenImage?: (image: MediaImage) => void;
};

export default function ItemMedia({ item, onOpenImage }: Props) {
  const { images, attachments } = itemMedia(item);
  if (images.length === 0 && attachments.length === 0) return null;

  return (
    <div className="item-media">
      {images.length > 0 ? (
        <div className={`item-media-images${images.length === 1 ? " single" : ""}`}>
          {images.map((image) => (
            <button
              key={image.id}
              type="button"
              className="item-media-image"
              aria-label={`查看图片 ${image.alt}`}
              onClick={() => onOpenImage?.(image)}
            >
              <img
                src={thumbnailUrl(image.src)}
                alt={image.alt}
                loading="lazy"
                onError={(event) => {
                  const imageElement = event.currentTarget;
                  if (imageElement.dataset.fallback === "1") {
                    imageElement.classList.add("is-error");
                    return;
                  }
                  imageElement.dataset.fallback = "1";
                  imageElement.src = image.src;
                }}
              />
              {image.caption ? <span>{image.caption}</span> : null}
            </button>
          ))}
        </div>
      ) : null}

      {attachments.length > 0 ? (
        <div className="item-media-files">
          {attachments.map((attachment) => (
            <a
              key={attachment.id}
              className="item-media-file"
              href={attachment.path}
              download={attachment.name}
              aria-label={`下载 ${attachment.name}`}
            >
              <span className="media-file-icon" aria-hidden="true">↧</span>
              <span className="media-file-copy">
                <strong>{attachment.name}</strong>
                <small>
                  {attachment.mime || "文件"}
                  {attachment.size ? ` · ${formatFileSize(attachment.size)}` : ""}
                </small>
              </span>
              <span className="media-file-action">下载</span>
            </a>
          ))}
        </div>
      ) : null}
    </div>
  );
}
