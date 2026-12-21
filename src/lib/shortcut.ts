// Le combinazioni viaggiano nel formato del plugin global-shortcut:
// "shift+control+alt+super+KeyC" (modificatori in quest'ordine, poi il KeyboardEvent.code).

const MODIFIERS = ['shift', 'control', 'alt', 'super'] as const;
type Modifier = typeof MODIFIERS[number];

const MODIFIER_LABELS: Record<Modifier, string> = {
  super: 'Meta',
  control: 'Ctrl',
  alt: 'Alt',
  shift: 'Shift',
};

// Ordine di visualizzazione, come in PowerToys
const DISPLAY_ORDER: Modifier[] = ['super', 'control', 'alt', 'shift'];

const KEY_LABELS: Record<string, string> = {
  ArrowUp: '↑',
  ArrowDown: '↓',
  ArrowLeft: '←',
  ArrowRight: '→',
  Space: 'Spazio',
  Escape: 'Esc',
  Enter: 'Invio',
  Backspace: '⌫',
  Delete: 'Canc',
  Insert: 'Ins',
  PageUp: 'Pag ↑',
  PageDown: 'Pag ↓',
  PrintScreen: 'Stamp',
};

// Codici dei tasti modificatori: da soli non bastano a formare una combinazione
const MODIFIER_CODES = /^(Shift|Control|Alt|Meta|OS|Super|Hyper)(Left|Right)?$/;

function keyLabel(code: string): string {
  return KEY_LABELS[code]
    ?? code.replace(/^Key/, '').replace(/^Digit/, '').replace(/^Numpad/, 'Num ');
}

/** "shift+super+KeyC" -> ["Meta", "Shift", "C"] */
export function shortcutLabels(keys: string): string[] {
  const parts = keys.split('+');
  const mods = new Set(parts.slice(0, -1).map(p => p.toLowerCase()));
  const code = parts.at(-1) ?? '';
  return [
    ...DISPLAY_ORDER.filter(m => mods.has(m)).map(m => MODIFIER_LABELS[m]),
    keyLabel(code),
  ];
}

export interface CapturedShortcut {
  labels: string[];
  /** null finché manca un modificatore o il tasto principale */
  keys: string | null;
}

/** Combinazione premuta, da un evento keydown */
export function captureShortcut(e: KeyboardEvent): CapturedShortcut {
  const pressed: Record<Modifier, boolean> = {
    shift: e.shiftKey,
    control: e.ctrlKey,
    alt: e.altKey,
    super: e.metaKey || /^(Meta|OS|Super)/.test(e.code),
  };
  const mods = MODIFIERS.filter(m => pressed[m]);
  const isModifier = MODIFIER_CODES.test(e.code);
  const labels = DISPLAY_ORDER.filter(m => pressed[m]).map(m => MODIFIER_LABELS[m]);

  if (isModifier || mods.length === 0) {
    return { labels: isModifier ? labels : [...labels, keyLabel(e.code)], keys: null };
  }
  return {
    labels: [...labels, keyLabel(e.code)],
    keys: [...mods, e.code].join('+'),
  };
}
