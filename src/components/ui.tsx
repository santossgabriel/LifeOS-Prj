import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";

export function IconButton({
  label,
  icon: Icon,
  onClick,
  tone = "default",
  type = "button"
}: {
  label: string;
  icon: LucideIcon;
  onClick?: () => void;
  tone?: "default" | "danger" | "ok";
  type?: "button" | "submit";
}) {
  const toneClass =
    tone === "danger"
      ? "text-danger hover:border-danger/50"
      : tone === "ok"
        ? "text-ok hover:border-ok/50"
        : "text-text hover:border-brand/50";
  return (
    <button
      type={type}
      title={label}
      aria-label={label}
      onClick={onClick}
      className={`grid h-9 w-9 place-items-center rounded-md border border-line bg-panel2 transition ${toneClass}`}
    >
      <Icon size={16} />
    </button>
  );
}

export function Section({
  title,
  description,
  children,
  action
}: {
  title: string;
  description?: string;
  children: ReactNode;
  action?: ReactNode;
}) {
  return (
    <section className="space-y-4">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h2 className="text-xl font-semibold text-text">{title}</h2>
          {description ? <p className="mt-1 max-w-3xl text-sm text-muted">{description}</p> : null}
        </div>
        {action}
      </div>
      {children}
    </section>
  );
}

export function Panel({ children, className = "" }: { children: ReactNode; className?: string }) {
  return <div className={`rounded-lg border border-line bg-panel p-4 ${className}`}>{children}</div>;
}

export function Field({
  label,
  name,
  defaultValue,
  type = "text",
  required = false,
  min,
  max,
  step
}: {
  label: string;
  name: string;
  defaultValue?: string | number | null;
  type?: string;
  required?: boolean;
  min?: string | number;
  max?: string | number;
  step?: string | number;
}) {
  return (
    <label className="grid gap-1 text-xs font-medium uppercase tracking-wide text-muted">
      {label}
      <input
        name={name}
        type={type}
        required={required}
        defaultValue={defaultValue ?? ""}
        min={min}
        max={max}
        step={step}
        className="h-10 rounded-md border border-line bg-ink px-3 text-sm normal-case tracking-normal text-text outline-none transition focus:border-brand"
      />
    </label>
  );
}

export function TextArea({
  label,
  name,
  defaultValue,
  rows = 3
}: {
  label: string;
  name: string;
  defaultValue?: string | null;
  rows?: number;
}) {
  return (
    <label className="grid gap-1 text-xs font-medium uppercase tracking-wide text-muted">
      {label}
      <textarea
        name={name}
        defaultValue={defaultValue ?? ""}
        rows={rows}
        className="rounded-md border border-line bg-ink px-3 py-2 text-sm normal-case tracking-normal text-text outline-none transition focus:border-brand"
      />
    </label>
  );
}

export function Select({
  label,
  name,
  defaultValue,
  options
}: {
  label: string;
  name: string;
  defaultValue?: string | number | null;
  options: Array<{ label: string; value: string | number }>;
}) {
  return (
    <label className="grid gap-1 text-xs font-medium uppercase tracking-wide text-muted">
      {label}
      <select
        name={name}
        defaultValue={defaultValue ?? options[0]?.value}
        className="h-10 rounded-md border border-line bg-ink px-3 text-sm normal-case tracking-normal text-text outline-none transition focus:border-brand"
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

export function PrimaryButton({ children }: { children: ReactNode }) {
  return (
    <button
      type="submit"
      className="h-10 rounded-md bg-brand px-4 text-sm font-semibold text-ink transition hover:brightness-110"
    >
      {children}
    </button>
  );
}

export function Empty({ text }: { text: string }) {
  return <p className="rounded-md border border-dashed border-line p-4 text-sm text-muted">{text}</p>;
}

export function Progress({ value }: { value: number }) {
  return (
    <div className="h-2 overflow-hidden rounded-full bg-panel2">
      <div className="h-full rounded-full bg-brand" style={{ width: `${Math.max(0, Math.min(100, value))}%` }} />
    </div>
  );
}
