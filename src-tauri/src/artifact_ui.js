// The `@/components/ui/…` pieces artifacts import (claude.ai gives them
// shadcn/ui), remade with React and Tailwind classes so a converted artifact
// keeps its look (artifacts.rs; run in the page as a blob: module, React from its
// import map). Same names and props for the common use; not every option.
import * as React from "react";

const h = React.createElement;
const { createContext, useContext, useState, useEffect, useRef, useId, forwardRef, Children, cloneElement, isValidElement } = React;

export function cn(...parts) {
  const out = [];
  const add = (p) => {
    if (!p) return;
    if (typeof p === "string" || typeof p === "number") out.push(String(p));
    else if (Array.isArray(p)) p.forEach(add);
    else if (typeof p === "object") for (const [k, v] of Object.entries(p)) if (v) out.push(k);
  };
  parts.forEach(add);
  return out.join(" ");
}

/** A plain element with base classes; `asChild` gives the props to the only child. */
const piece = (tag, base, name) => {
  const C = forwardRef(({ className, asChild, ...props }, ref) => {
    if (asChild && isValidElement(props.children)) {
      const child = Children.only(props.children);
      return cloneElement(child, { ...props, ...child.props, ref, className: cn(base, className, child.props.className) });
    }
    return h(tag, { ref, className: cn(base, className), ...props });
  });
  C.displayName = name;
  return C;
};
/** The child itself when `asChild`, else a button; `onClick` runs before the child's own. */
const trigger = (asChild, children, props) => {
  if (asChild && isValidElement(children)) {
    const own = children.props.onClick;
    return cloneElement(children, { ...props, onClick: (e) => { own?.(e); props.onClick?.(e); } });
  }
  return h("button", { type: "button", ...props }, children);
};
const controlled = (value, fallback, onChange) => {
  const [own, setOwn] = useState(fallback);
  const v = value !== undefined ? value : own;
  return [v, (next) => { if (value === undefined) setOwn(next); onChange?.(next); }];
};

// ── Button, Badge ──
const BUTTON = {
  default: "bg-primary text-primary-foreground hover:bg-primary/90",
  destructive: "bg-destructive text-destructive-foreground hover:bg-destructive/90",
  outline: "border border-input bg-background hover:bg-accent hover:text-accent-foreground",
  secondary: "bg-secondary text-secondary-foreground hover:bg-secondary/80",
  ghost: "hover:bg-accent hover:text-accent-foreground",
  link: "text-primary underline-offset-4 hover:underline",
};
const SIZE = { default: "h-10 px-4 py-2", sm: "h-9 rounded-md px-3", lg: "h-11 rounded-md px-8", icon: "h-10 w-10" };
export const buttonVariants = ({ variant = "default", size = "default", className } = {}) =>
  cn("inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium ring-offset-background transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0", BUTTON[variant] ?? BUTTON.default, SIZE[size] ?? SIZE.default, className);
export const Button = forwardRef(({ className, variant, size, asChild, ...props }, ref) => {
  const cls = buttonVariants({ variant, size, className });
  if (asChild && isValidElement(props.children)) return cloneElement(props.children, { ref, className: cn(cls, props.children.props.className) });
  return h("button", { ref, className: cls, ...props });
});
const BADGE = {
  default: "border-transparent bg-primary text-primary-foreground hover:bg-primary/80",
  secondary: "border-transparent bg-secondary text-secondary-foreground hover:bg-secondary/80",
  destructive: "border-transparent bg-destructive text-destructive-foreground hover:bg-destructive/80",
  outline: "text-foreground",
};
export const badgeVariants = ({ variant = "default", className } = {}) => cn("inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-semibold transition-colors", BADGE[variant] ?? BADGE.default, className);
export const Badge = ({ className, variant, ...props }) => h("div", { className: badgeVariants({ variant, className }), ...props });

// ── Card ──
export const Card = piece("div", "rounded-lg border bg-card text-card-foreground shadow-sm", "Card");
export const CardHeader = piece("div", "flex flex-col space-y-1.5 p-6", "CardHeader");
export const CardTitle = piece("h3", "text-2xl font-semibold leading-none tracking-tight", "CardTitle");
export const CardDescription = piece("p", "text-sm text-muted-foreground", "CardDescription");
export const CardContent = piece("div", "p-6 pt-0", "CardContent");
export const CardFooter = piece("div", "flex items-center p-6 pt-0", "CardFooter");

// ── Fields ──
export const Input = forwardRef(({ className, type, ...props }, ref) => h("input", { ref, type, className: cn("flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50", className), ...props }));
export const Textarea = forwardRef(({ className, ...props }, ref) => h("textarea", { ref, className: cn("flex min-h-[80px] w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50", className), ...props }));
export const Label = piece("label", "text-sm font-medium leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70", "Label");
export const Separator = ({ className, orientation = "horizontal", decorative, ...props }) => h("div", { role: decorative ? "none" : "separator", className: cn("shrink-0 bg-border", orientation === "horizontal" ? "h-[1px] w-full" : "h-full w-[1px]", className), ...props });
export const Skeleton = ({ className, ...props }) => h("div", { className: cn("animate-pulse rounded-md bg-muted", className), ...props });
export const Progress = ({ className, value = 0, max = 100, ...props }) => h("div", { role: "progressbar", "aria-valuenow": value, className: cn("relative h-4 w-full overflow-hidden rounded-full bg-secondary", className), ...props },
  h("div", { className: "h-full bg-primary transition-all", style: { width: `${Math.max(0, Math.min(100, (Number(value) || 0) / (max || 100) * 100))}%` } }));
export const Switch = ({ className, checked, defaultChecked = false, onCheckedChange, disabled, id, ...props }) => {
  const [on, set] = controlled(checked, defaultChecked, onCheckedChange);
  return h("button", { type: "button", role: "switch", id, "aria-checked": on, disabled, onClick: () => set(!on), "data-state": on ? "checked" : "unchecked",
    className: cn("peer inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border-2 border-transparent transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50", on ? "bg-primary" : "bg-input", className), ...props },
    h("span", { className: cn("pointer-events-none block h-5 w-5 rounded-full bg-background shadow-lg ring-0 transition-transform", on ? "translate-x-5" : "translate-x-0") }));
};
export const Checkbox = ({ className, checked, defaultChecked = false, onCheckedChange, disabled, id, ...props }) => {
  const [on, set] = controlled(checked, defaultChecked, onCheckedChange);
  return h("button", { type: "button", role: "checkbox", id, "aria-checked": !!on, disabled, onClick: () => set(!on), "data-state": on ? "checked" : "unchecked",
    className: cn("peer inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-sm border border-primary ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50", on ? "bg-primary text-primary-foreground" : "", className), ...props },
    on ? h("svg", { viewBox: "0 0 24 24", width: 12, height: 12, fill: "none", stroke: "currentColor", strokeWidth: 3 }, h("path", { d: "M20 6 9 17l-5-5" })) : null);
};
export const Slider = ({ className, value, defaultValue = [0], onValueChange, onValueCommit, min = 0, max = 100, step = 1, disabled, ...props }) => {
  const [v, set] = controlled(value, defaultValue, onValueChange);
  const n = Array.isArray(v) ? v[0] : Number(v) || 0;
  return h("input", { type: "range", min, max, step, value: n, disabled, onChange: (e) => set([Number(e.target.value)]), onMouseUp: () => onValueCommit?.([n]),
    className: cn("w-full cursor-pointer accent-[hsl(222.2_47.4%_11.2%)]", className), ...props });
};

// ── Alert ──
export const Alert = ({ className, variant = "default", ...props }) => h("div", { role: "alert", className: cn("relative w-full rounded-lg border p-4 [&>svg~*]:pl-7 [&>svg]:absolute [&>svg]:left-4 [&>svg]:top-4", variant === "destructive" ? "border-destructive/50 text-destructive [&>svg]:text-destructive" : "bg-background text-foreground", className), ...props });
export const AlertTitle = piece("h5", "mb-1 font-medium leading-none tracking-tight", "AlertTitle");
export const AlertDescription = piece("div", "text-sm [&_p]:leading-relaxed", "AlertDescription");

// ── Tabs ──
const TabsCtx = createContext(null);
export const Tabs = ({ value, defaultValue, onValueChange, className, children, ...props }) => {
  const [v, set] = controlled(value, defaultValue, onValueChange);
  return h(TabsCtx.Provider, { value: { v, set } }, h("div", { className, ...props }, children));
};
export const TabsList = piece("div", "inline-flex h-10 items-center justify-center rounded-md bg-muted p-1 text-muted-foreground", "TabsList");
export const TabsTrigger = ({ value, className, children, disabled, ...props }) => {
  const c = useContext(TabsCtx);
  const on = c?.v === value;
  return h("button", { type: "button", role: "tab", disabled, "data-state": on ? "active" : "inactive", onClick: () => c?.set(value),
    className: cn("inline-flex items-center justify-center whitespace-nowrap rounded-sm px-3 py-1.5 text-sm font-medium ring-offset-background transition-all focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50", on && "bg-background text-foreground shadow-sm", className), ...props }, children);
};
export const TabsContent = ({ value, className, children, ...props }) => {
  const c = useContext(TabsCtx);
  return c?.v === value ? h("div", { role: "tabpanel", className: cn("mt-2 ring-offset-background focus-visible:outline-none", className), ...props }, children) : null;
};

// ── Select ──
const SelectCtx = createContext(null);
export const Select = ({ value, defaultValue, onValueChange, children, disabled }) => {
  const [v, set] = controlled(value, defaultValue, onValueChange);
  const [open, setOpen] = useState(false);
  const [labels, setLabels] = useState({});
  const box = useRef(null);
  useEffect(() => {
    if (!open) return;
    const away = (e) => { if (box.current && !box.current.contains(e.target)) setOpen(false); };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open]);
  const label = (val, text) => setLabels((l) => (l[val] === text ? l : { ...l, [val]: text }));
  return h(SelectCtx.Provider, { value: { v, set: (x) => { set(x); setOpen(false); }, open, setOpen, labels, label, disabled } }, h("div", { ref: box, className: "relative" }, children));
};
export const SelectTrigger = ({ className, children, ...props }) => {
  const c = useContext(SelectCtx);
  return h("button", { type: "button", disabled: c?.disabled, onClick: () => c?.setOpen(!c.open),
    className: cn("flex h-10 w-full items-center justify-between rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50", className), ...props },
    children, h("svg", { viewBox: "0 0 24 24", width: 16, height: 16, fill: "none", stroke: "currentColor", strokeWidth: 2, className: "opacity-50" }, h("path", { d: "m6 9 6 6 6-6" })));
};
export const SelectValue = ({ placeholder }) => {
  const c = useContext(SelectCtx);
  const has = c && c.v !== undefined && c.v !== null && c.v !== "";
  return h("span", { className: cn("truncate", !has && "text-muted-foreground") }, has ? (c.labels[c.v] ?? String(c.v)) : placeholder ?? "");
};
export const SelectContent = ({ className, children, ...props }) => {
  const c = useContext(SelectCtx);
  return h("div", { className: cn("absolute z-50 mt-1 max-h-72 w-full min-w-[8rem] overflow-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md", !c?.open && "hidden", className), ...props }, children);
};
export const SelectGroup = piece("div", "", "SelectGroup");
export const SelectLabel = piece("div", "py-1.5 pl-8 pr-2 text-sm font-semibold", "SelectLabel");
export const SelectSeparator = piece("div", "-mx-1 my-1 h-px bg-muted", "SelectSeparator");
const textOf = (node) => (typeof node === "string" || typeof node === "number" ? String(node) : Array.isArray(node) ? node.map(textOf).join("") : isValidElement(node) ? textOf(node.props.children) : "");
export const SelectItem = ({ value, className, children, disabled, ...props }) => {
  const c = useContext(SelectCtx);
  const text = textOf(children);
  useEffect(() => { c?.label(value, text); }, [value, text]);
  const on = c?.v === value;
  return h("div", { role: "option", "aria-selected": on, "aria-disabled": disabled, onClick: () => !disabled && c?.set(value),
    className: cn("relative flex w-full cursor-default select-none items-center rounded-sm py-1.5 pl-8 pr-2 text-sm outline-none hover:bg-accent hover:text-accent-foreground", disabled && "pointer-events-none opacity-50", className), ...props },
    on ? h("span", { className: "absolute left-2 flex h-3.5 w-3.5 items-center justify-center" }, "✓") : null, children);
};

// ── Dialog, AlertDialog, Popover ──
const OpenCtx = createContext(null);
const openable = (name) => {
  const Root = ({ open, defaultOpen = false, onOpenChange, children }) => {
    const [o, set] = controlled(open, defaultOpen, onOpenChange);
    return h(OpenCtx.Provider, { value: { open: o, set } }, children);
  };
  Root.displayName = name;
  return Root;
};
const Trigger = ({ asChild, children, ...props }) => {
  const c = useContext(OpenCtx);
  return trigger(asChild, children, { ...props, onClick: () => c?.set(!c.open) });
};
const Close = ({ asChild, children, ...props }) => {
  const c = useContext(OpenCtx);
  return trigger(asChild, children, { ...props, onClick: () => c?.set(false) });
};
const Modal = ({ className, children, closable, ...props }) => {
  const c = useContext(OpenCtx);
  useEffect(() => {
    if (!c?.open) return;
    const esc = (e) => { if (e.key === "Escape") c.set(false); };
    addEventListener("keydown", esc);
    return () => removeEventListener("keydown", esc);
  }, [c?.open]);
  if (!c?.open) return null;
  return h("div", { className: "fixed inset-0 z-50 flex items-center justify-center p-4" },
    h("div", { className: "fixed inset-0 bg-black/80", onClick: closable ? () => c.set(false) : undefined }),
    h("div", { role: "dialog", className: cn("relative z-50 grid w-full max-w-lg gap-4 border bg-background p-6 shadow-lg sm:rounded-lg", className), ...props },
      children,
      closable ? h("button", { type: "button", onClick: () => c.set(false), className: "absolute right-4 top-4 rounded-sm opacity-70 hover:opacity-100", "aria-label": "Chiudi" }, "✕") : null));
};
export const Dialog = openable("Dialog");
export const DialogTrigger = Trigger;
export const DialogClose = Close;
export const DialogPortal = ({ children }) => children;
export const DialogOverlay = () => null;
export const DialogContent = (props) => h(Modal, { closable: true, ...props });
export const DialogHeader = piece("div", "flex flex-col space-y-1.5 text-center sm:text-left", "DialogHeader");
export const DialogFooter = piece("div", "flex flex-col-reverse sm:flex-row sm:justify-end sm:space-x-2", "DialogFooter");
export const DialogTitle = piece("h2", "text-lg font-semibold leading-none tracking-tight", "DialogTitle");
export const DialogDescription = piece("p", "text-sm text-muted-foreground", "DialogDescription");
export const AlertDialog = openable("AlertDialog");
export const AlertDialogTrigger = Trigger;
export const AlertDialogContent = (props) => h(Modal, { closable: false, ...props });
export const AlertDialogHeader = DialogHeader;
export const AlertDialogFooter = DialogFooter;
export const AlertDialogTitle = DialogTitle;
export const AlertDialogDescription = DialogDescription;
export const AlertDialogAction = ({ className, onClick, ...props }) => {
  const c = useContext(OpenCtx);
  return h("button", { type: "button", className: buttonVariants({ className }), onClick: (e) => { onClick?.(e); c?.set(false); }, ...props });
};
export const AlertDialogCancel = ({ className, onClick, ...props }) => {
  const c = useContext(OpenCtx);
  return h("button", { type: "button", className: buttonVariants({ variant: "outline", className: cn("mt-2 sm:mt-0", className) }), onClick: (e) => { onClick?.(e); c?.set(false); }, ...props });
};
export const Popover = openable("Popover");
export const PopoverTrigger = Trigger;
export const PopoverContent = ({ className, children, ...props }) => {
  const c = useContext(OpenCtx);
  return c?.open ? h("div", { className: cn("absolute z-50 mt-2 w-72 rounded-md border bg-popover p-4 text-popover-foreground shadow-md", className), ...props }, children) : null;
};
export const Sheet = Dialog;
export const SheetTrigger = Trigger;
export const SheetClose = Close;
export const SheetContent = (props) => h(Modal, { closable: true, ...props });
export const SheetHeader = DialogHeader;
export const SheetFooter = DialogFooter;
export const SheetTitle = DialogTitle;
export const SheetDescription = DialogDescription;

// ── Tooltip, HoverCard: the content as the trigger's title ──
const TipCtx = createContext(null);
export const TooltipProvider = ({ children }) => children;
export const Tooltip = ({ children }) => {
  const [tip, setTip] = useState("");
  return h(TipCtx.Provider, { value: { tip, setTip } }, children);
};
export const TooltipTrigger = ({ asChild, children, ...props }) => {
  const c = useContext(TipCtx);
  return trigger(asChild, children, { ...props, title: c?.tip || undefined });
};
export const TooltipContent = ({ children }) => {
  const c = useContext(TipCtx);
  const text = textOf(children);
  useEffect(() => { c?.setTip(text); }, [text]);
  return null;
};

// ── Accordion, Collapsible ──
const AccCtx = createContext(null);
const ItemCtx = createContext(null);
export const Accordion = ({ type = "single", collapsible, value, defaultValue, onValueChange, className, children, ...props }) => {
  const [v, set] = controlled(value, defaultValue ?? (type === "multiple" ? [] : ""), onValueChange);
  const isOpen = (item) => (type === "multiple" ? (v || []).includes(item) : v === item);
  const toggle = (item) => set(type === "multiple" ? (isOpen(item) ? v.filter((x) => x !== item) : [...(v || []), item]) : isOpen(item) ? (collapsible === false ? item : "") : item);
  return h(AccCtx.Provider, { value: { isOpen, toggle } }, h("div", { className, ...props }, children));
};
export const AccordionItem = ({ value, className, children, ...props }) => h(ItemCtx.Provider, { value }, h("div", { className: cn("border-b", className), ...props }, children));
export const AccordionTrigger = ({ className, children, ...props }) => {
  const a = useContext(AccCtx);
  const item = useContext(ItemCtx);
  const on = a?.isOpen(item);
  return h("h3", { className: "flex" }, h("button", { type: "button", "aria-expanded": on, onClick: () => a?.toggle(item),
    className: cn("flex flex-1 items-center justify-between py-4 font-medium transition-all hover:underline", className), ...props },
    children, h("span", { className: cn("transition-transform", on && "rotate-180") }, "⌄")));
};
export const AccordionContent = ({ className, children, ...props }) => {
  const a = useContext(AccCtx);
  const item = useContext(ItemCtx);
  return a?.isOpen(item) ? h("div", { className: cn("overflow-hidden pb-4 pt-0 text-sm", className), ...props }, children) : null;
};
export const Collapsible = ({ open, defaultOpen = false, onOpenChange, className, children, ...props }) => {
  const [o, set] = controlled(open, defaultOpen, onOpenChange);
  return h(OpenCtx.Provider, { value: { open: o, set } }, h("div", { className, ...props }, children));
};
export const CollapsibleTrigger = Trigger;
export const CollapsibleContent = ({ children, ...props }) => {
  const c = useContext(OpenCtx);
  return c?.open ? h("div", props, children) : null;
};

// ── RadioGroup, Toggle ──
const RadioCtx = createContext(null);
export const RadioGroup = ({ value, defaultValue, onValueChange, className, children, ...props }) => {
  const [v, set] = controlled(value, defaultValue, onValueChange);
  return h(RadioCtx.Provider, { value: { v, set } }, h("div", { role: "radiogroup", className: cn("grid gap-2", className), ...props }, children));
};
export const RadioGroupItem = ({ value, className, id, disabled, ...props }) => {
  const c = useContext(RadioCtx);
  const on = c?.v === value;
  return h("button", { type: "button", role: "radio", id, disabled, "aria-checked": on, onClick: () => c?.set(value),
    className: cn("aspect-square h-4 w-4 rounded-full border border-primary text-primary ring-offset-background focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 inline-flex items-center justify-center", className), ...props },
    on ? h("span", { className: "h-2.5 w-2.5 rounded-full bg-current" }) : null);
};
export const Toggle = ({ pressed, defaultPressed = false, onPressedChange, className, variant, size, ...props }) => {
  const [on, set] = controlled(pressed, defaultPressed, onPressedChange);
  return h("button", { type: "button", "aria-pressed": on, "data-state": on ? "on" : "off", onClick: () => set(!on),
    className: cn("inline-flex h-10 items-center justify-center rounded-md px-3 text-sm font-medium transition-colors hover:bg-muted hover:text-muted-foreground", on && "bg-accent text-accent-foreground", variant === "outline" && "border border-input", className), ...props });
};

// ── Avatar, ScrollArea, Table ──
export const Avatar = piece("span", "relative flex h-10 w-10 shrink-0 overflow-hidden rounded-full", "Avatar");
export const AvatarImage = ({ className, ...props }) => h("img", { className: cn("aspect-square h-full w-full", className), ...props });
export const AvatarFallback = piece("span", "flex h-full w-full items-center justify-center rounded-full bg-muted", "AvatarFallback");
export const ScrollArea = piece("div", "relative overflow-auto", "ScrollArea");
export const ScrollBar = () => null;
export const Table = ({ className, ...props }) => h("div", { className: "relative w-full overflow-auto" }, h("table", { className: cn("w-full caption-bottom text-sm", className), ...props }));
export const TableHeader = piece("thead", "[&_tr]:border-b", "TableHeader");
export const TableBody = piece("tbody", "[&_tr:last-child]:border-0", "TableBody");
export const TableFooter = piece("tfoot", "border-t bg-muted/50 font-medium [&>tr]:last:border-b-0", "TableFooter");
export const TableRow = piece("tr", "border-b transition-colors hover:bg-muted/50", "TableRow");
export const TableHead = piece("th", "h-12 px-4 text-left align-middle font-medium text-muted-foreground", "TableHead");
export const TableCell = piece("td", "p-4 align-middle", "TableCell");
export const TableCaption = piece("caption", "mt-4 text-sm text-muted-foreground", "TableCaption");

// For the few that read it.
export const useToast = () => ({ toast: ({ title, description } = {}) => window.easyisland?.notice([title, description].filter(Boolean).join(" — ")), dismiss: () => {} });
export const toast = (x) => useToast().toast(typeof x === "string" ? { title: x } : x);
export const Toaster = () => null;
export { useId };
