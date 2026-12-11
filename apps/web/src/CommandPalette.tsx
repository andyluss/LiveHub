import { Modal } from "@livehub/ui";

export type PaletteCommand = {
  label: string;
  key: string;
  run: () => void;
};

export default function CommandPalette({
  open,
  onOpenChange,
  query,
  onQueryChange,
  commands,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  query: string;
  onQueryChange: (value: string) => void;
  commands: PaletteCommand[];
}) {
  return (
    <Modal
      open={open}
      onOpenChange={onOpenChange}
      className="palette"
      ariaLabel="命令面板"
    >
      <input
        autoFocus
        value={query}
        onChange={(event) => onQueryChange(event.target.value)}
        placeholder="输入命令… (Esc 关闭)"
        aria-label="命令面板"
      />
      <div className="palette-list">
        {commands
          .filter((command) =>
            command.label.toLowerCase().includes(query.toLowerCase()),
          )
          .map((command) => (
            <button
              type="button"
              key={command.label}
              onClick={() => {
                onOpenChange(false);
                command.run();
              }}
            >
              <span>{command.label}</span>
              <kbd>{command.key}</kbd>
            </button>
          ))}
      </div>
    </Modal>
  );
}
