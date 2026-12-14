import { forwardRef, useEffect, useImperativeHandle, useRef, useState, type ReactNode } from "react";
import { Button, Checkbox, Dialog, Input, Select, Text, Toast, TamaguiProvider, XStack, YStack, toast, useTheme } from "tamagui";
import { fontSizes, radii, spacing } from "@livehub/tokens";

export { config } from "./tamagui.config";

export type UiSelectOption = {
  value: string;
  label: string;
};

export function UiCheckbox({
  checked,
  onCheckedChange,
  ariaLabel,
}: {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  ariaLabel?: string;
}) {
  return (
    <Checkbox
      size="sm"
      checked={checked}
      onCheckedChange={(value) => onCheckedChange(Boolean(value))}
      aria-label={ariaLabel}
    >
      <Checkbox.Indicator>
        <Text fontSize={11}>✓</Text>
      </Checkbox.Indicator>
    </Checkbox>
  );
}

export function Badge({
  tone = "active",
  children,
}: {
  tone?: string;
  children: ReactNode;
}) {
  return (
    <XStack className={`badge ${tone}`} items="center">
      <Text fontSize={11}>{children}</Text>
    </XStack>
  );
}

export function Banner({
  tone = "info",
  role,
  children,
}: {
  tone?: "info" | "error" | "success";
  role?: "alert" | "status";
  children: ReactNode;
}) {
  return (
    <XStack className={`banner ${tone}`} role={role} items="center">
      <Text fontSize={13}>{children}</Text>
    </XStack>
  );
}

export function UiSelect({
  value,
  options,
  onChange,
  ariaLabel,
  width = 120,
}: {
  value: string;
  options: UiSelectOption[];
  onChange: (value: string) => void;
  ariaLabel?: string;
  width?: number;
}) {
  const theme = useTheme();
  return (
    <Select value={value} onValueChange={onChange}>
      <Select.Trigger
        size="sm"
        w={width}
        aria-label={ariaLabel}
        style={{
          backgroundColor: theme.background?.val,
          color: theme.color?.val,
          borderColor: theme["border-color"]?.val,
        }}
      >
        <Select.Value />
        <Select.Icon />
      </Select.Trigger>
      <Select.Content>
        <Select.Viewport>
          {options.map((option) => (
            <Select.Item key={option.value} value={option.value}>
              <Select.ItemText>{option.label}</Select.ItemText>
              <Select.ItemIndicator />
            </Select.Item>
          ))}
        </Select.Viewport>
      </Select.Content>
    </Select>
  );
}

export function ToastHost() {
  return (
    <Toast>
      <Toast.Viewport>
        <Toast.List />
      </Toast.Viewport>
    </Toast>
  );
}

export { TamaguiProvider, YStack, toast };

export function Modal({
  open,
  onOpenChange,
  children,
  className,
  ariaLabel,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: ReactNode;
  className?: string;
  ariaLabel?: string;
}) {
  const theme = useTheme();
  return (
    <Dialog modal open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="modal-backdrop" />
        <Dialog.Content
          className={className ? `modal ${className}` : "modal"}
          aria-label={ariaLabel}
          style={{
            backgroundColor: theme["background-hover"]?.val,
            borderColor: theme["border-color"]?.val,
            borderWidth: 1,
          }}
        >
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog>
  );
}

export function ConfirmDialog({
  open,
  title,
  message,
  confirmLabel = "删除",
  cancelLabel = "取消",
  busy = false,
  onConfirm,
  onOpenChange,
}: {
  open: boolean;
  title: string;
  message: string;
  confirmLabel?: string;
  cancelLabel?: string;
  busy?: boolean;
  onConfirm: () => void;
  onOpenChange: (open: boolean) => void;
}) {
  return (
    <Modal
      open={open}
      onOpenChange={onOpenChange}
      className="confirm-dialog"
      ariaLabel={title}
    >
      <div className="confirm-head">
        <span className="confirm-icon" aria-hidden="true">!</span>
        <div>
          <p className="eyebrow">Confirm action</p>
          <h3>{title}</h3>
        </div>
      </div>
      <p className="confirm-message">{message}</p>
      <div className="modal-actions">
        <button type="button" onClick={() => onOpenChange(false)} disabled={busy}>
          {cancelLabel}
        </button>
        <button
          type="button"
          className="danger-fill"
          onClick={onConfirm}
          disabled={busy}
        >
          {busy ? "处理中…" : confirmLabel}
        </button>
      </div>
    </Modal>
  );
}

export function PromptDialog({
  open,
  title,
  message,
  label,
  defaultValue = "",
  placeholder,
  inputType = "text",
  confirmLabel = "确定",
  busy = false,
  onConfirm,
  onOpenChange,
}: {
  open: boolean;
  title: string;
  message?: string;
  label?: string;
  defaultValue?: string;
  placeholder?: string;
  inputType?: "text" | "url" | "password";
  confirmLabel?: string;
  busy?: boolean;
  onConfirm: (value: string) => void;
  onOpenChange: (open: boolean) => void;
}) {
  const [value, setValue] = useState(defaultValue);
  useEffect(() => {
    if (open) setValue(defaultValue);
  }, [open, defaultValue]);

  return (
    <Modal
      open={open}
      onOpenChange={onOpenChange}
      className="prompt-dialog"
      ariaLabel={title}
    >
      <div className="confirm-head">
        <span className="confirm-icon prompt-icon" aria-hidden="true">✎</span>
        <div>
          <p className="eyebrow">Input required</p>
          <h3>{title}</h3>
        </div>
      </div>
      {message ? <p className="confirm-message">{message}</p> : null}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          onConfirm(value);
        }}
      >
        {label ? <label className="prompt-label" htmlFor="prompt-input">{label}</label> : null}
        <input
          id="prompt-input"
          autoFocus
          className="prompt-input"
          type={inputType}
          value={value}
          placeholder={placeholder}
          onChange={(event) => setValue(event.target.value)}
        />
        <div className="modal-actions">
          <button type="button" onClick={() => onOpenChange(false)} disabled={busy}>
            取消
          </button>
          <button type="submit" className="primary" disabled={busy}>
            {busy ? "处理中…" : confirmLabel}
          </button>
        </div>
      </form>
    </Modal>
  );
}

export function StatPill({ value, label }: { value: number; label: string }) {
  return (
    <XStack className="pill" items="center" gap={4}>
      <Text fontSize={12}>{value}</Text>
      <Text fontSize={12} color="color-10">
        {label}
      </Text>
    </XStack>
  );
}

export function Brand({
  name,
  subtitle,
  mark = "LH",
}: {
  name: string;
  subtitle?: string;
  mark?: string;
}) {
  return (
    <XStack className="brand" items="center" gap={12}>
      <XStack className="brand-mark" items="center" justify="center">
        <Text fontSize={14} fontWeight="800">
          {mark}
        </Text>
      </XStack>
      <YStack>
        <Text fontSize={17} fontWeight="700">
          {name}
        </Text>
        {subtitle ? (
          <Text fontSize={12} color="color-10">
            {subtitle}
          </Text>
        ) : null}
      </YStack>
    </XStack>
  );
}

export function AppHeader({
  title,
  subtitle,
}: {
  title: string;
  subtitle?: string;
}) {
  return (
    <YStack gap={spacing.xs}>
      <Text fontSize={fontSizes.xxl} fontWeight="700" color="color">
        {title}
      </Text>
      {subtitle ? (
        <Text fontSize={fontSizes.sm} color="color-10">
          {subtitle}
        </Text>
      ) : null}
    </YStack>
  );
}

export function SearchField({
  value,
  onChangeText,
  placeholder,
}: {
  value: string;
  onChangeText: (value: string) => void;
  placeholder?: string;
}) {
  return (
    <Input
      value={value}
      onChangeText={onChangeText}
      placeholder={placeholder}
      size="md"
      rounded={radii.md}
    />
  );
}

export type SearchBarHandle = {
  focus: () => void;
};

export type SearchBarProps = {
  value: string;
  onChangeText: (value: string) => void;
  onSubmit: () => void;
  disabled?: boolean;
  placeholder?: string;
};

export const SearchBar = forwardRef<SearchBarHandle, SearchBarProps>(
  function SearchBar({ value, onChangeText, onSubmit, disabled, placeholder }, ref) {
    const inputRef = useRef<{ focus: () => void } | null>(null);
    useImperativeHandle(ref, () => ({
      focus: () => inputRef.current?.focus(),
    }));

    return (
      <form
        className="search"
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit();
        }}
      >
        <label htmlFor="search" className="sr-only">
          搜索
        </label>
        <Input
          id="search"
          ref={inputRef as never}
          value={value}
          onChangeText={onChangeText}
          placeholder={placeholder}
          disabled={disabled}
          size="md"
          flex={1}
          minW={0}
        />
        <UiButton type="submit" disabled={disabled}>
          搜索
        </UiButton>
      </form>
    );
  },
);

export function EmptyState({
  title,
  description,
  action,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <YStack
      flex={1}
      minH={220}
      items="center"
      justify="center"
      gap={spacing.md}
      p={spacing.xl}
      borderWidth={1}
      borderColor="border-color"
      rounded={radii.lg}
    >
      <Text fontSize={fontSizes.xl} fontWeight="600" color="color">
        {title}
      </Text>
      {description ? (
        <Text fontSize={fontSizes.sm} color="color-10" text="center">
          {description}
        </Text>
      ) : null}
      {action ? <XStack mt={spacing.sm}>{action}</XStack> : null}
    </YStack>
  );
}

export function UiButton({
  children,
  onPress,
  disabled,
  ariaLabel,
  ariaPressed,
  active,
  ghost,
  type,
  className,
}: {
  children: ReactNode;
  onPress?: () => void;
  disabled?: boolean;
  ariaLabel?: string;
  ariaPressed?: boolean;
  active?: boolean;
  ghost?: boolean;
  type?: "button" | "submit" | "reset";
  className?: string;
}) {
  const theme = useTheme();
  const activeStyle = active
    ? {
        backgroundColor: theme["accent-background"]?.val,
        color: theme["accent-color"]?.val,
      }
    : undefined;
  const ghostStyle = ghost
    ? { backgroundColor: "transparent", borderWidth: 0, borderColor: "transparent" }
    : undefined;
  const baseStyle = {
    backgroundColor: theme["background-hover"]?.val,
    color: theme.color?.val,
    borderColor: theme["border-color"]?.val,
  };
  return (
    <Button
      size="md"
      type={type}
      onPress={onPress}
      disabled={disabled}
      aria-label={ariaLabel}
      aria-pressed={ariaPressed}
      style={activeStyle ?? ghostStyle ?? baseStyle}
      className={className}
    >
      {children}
    </Button>
  );
}

export function PrimaryButton({
  children,
  onPress,
}: {
  children: ReactNode;
  onPress?: () => void;
}) {
  return <Button onPress={onPress}>{children}</Button>;
}
