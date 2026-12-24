// Registra la versione di test al portale delle scorciatoie (Wayland).
// Il portale riconosce un'app dal suo file .desktop nelle cartelle vere
// dell'utente, non in quelle temporanee del test. L'id è diverso da quello
// dell'app normale: le scorciatoie dell'utente non si toccano.

import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { env } from 'node:process';
import { join } from 'node:path';

/** Lo stesso di `build:e2e` in package.json */
const APP_ID = 'io.github.sirvlad.tools-app-test';
const APPLICATIONS = join(env.XDG_DATA_HOME ?? join(homedir(), '.local/share'), 'applications');
const DESKTOP_FILE = join(APPLICATIONS, `${APP_ID}.desktop`);

/**
 * Azioni in KDE: id, nome da mostrare e tasti come codice di Qt.
 * Meta+Ctrl+Alt+Shift+F11 e F12: combinazioni che non usa nessuno.
 */
const ACTIONS = [
  { id: 'cinema-toggle', label: 'Accendi o spegni cinema mode', keys: '520093754' },
  { id: 'vicinae-toggle', label: 'Ricerca globale', keys: '520093755' },
];

function kglobalaccel(path: string, iface: string, ...args: string[]): void {
  execFileSync('busctl', ['--user', 'call', 'org.kde.kglobalaccel', path, iface, ...args], { stdio: 'ignore' });
}

const accel = (...args: string[]): void => kglobalaccel('/kglobalaccel', 'org.kde.KGlobalAccel', ...args);

export const usesPortal = env.XDG_SESSION_TYPE === 'wayland';

export function register(app: string): void {
  if (!usesPortal) return;
  mkdirSync(APPLICATIONS, { recursive: true });
  writeFileSync(DESKTOP_FILE, `[Desktop Entry]\nType=Application\nName=tools-app-test\nExec="${app}"\nNoDisplay=true\n`);
  try {
    // KDE chiede conferma solo per le scorciatoie che non conosce: così il
    // test non aspetta un clic
    for (const { id, label, keys } of ACTIONS) {
      const action = [APP_ID, id, 'tools-app-test', label];
      accel('doRegister', 'as', '4', ...action);
      accel('setShortcutKeys', 'asa(ai)u', '4', ...action, '1', '4', keys, '0', '0', '0', '2');
      accel('setInactive', 'as', '4', ...action);
    }
  }
  catch {
    // non è KDE: la conferma la dà chi lancia i test
  }
}

export function unregister(): void {
  if (!usesPortal) return;
  rmSync(DESKTOP_FILE, { force: true });
  try {
    for (const { id } of ACTIONS) accel('unregister', 'ss', APP_ID, id);
    kglobalaccel(`/component/${APP_ID.replace(/\W/g, '_')}`, 'org.kde.kglobalaccel.Component', 'cleanUp');
  }
  catch {
    // non è KDE, o non è rimasto niente da togliere
  }
}
