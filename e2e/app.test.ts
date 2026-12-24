// Test end-to-end dell'app vera con tauri-driver (WebKitWebDriver).
// L'app gira con cartelle di dati e configurazione temporanee: parte da
// un sistema pulito e non tocca quelle dell'utente.
//
//   pnpm build:e2e && pnpm test:e2e

import type { ChildProcess } from 'node:child_process';
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { env } from 'node:process';
import { join, resolve } from 'node:path';
import { after, before, describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { register, unregister, usesPortal } from './portal.ts';
import { button, Session } from './webdriver.ts';

const APP = resolve(import.meta.dirname, '../target/debug/tools-app');
const PORT = 4444;
const BASE = `http://127.0.0.1:${PORT}`;
const DIALOG = '//*[@role=\'alertdialog\']';
const VICINAE = 'Ricerca con Vicinae';

/**
 * Avviso dal titolo. Si cerca il contenitore: WebKitWebDriver considera non
 * visibile il testo del titolo, che ha `line-clamp`.
 */
const alert = (title: string): string =>
  `//*[@data-slot='alert'][.//*[@data-slot='alert-title'][normalize-space()='${title}']]`;

/** Badge dal testo; anche lui con `overflow: hidden`, va cercato nel DOM */
const ACTIVE = '//*[@data-slot=\'badge\'][normalize-space()=\'Attiva\']';

let driver: ChildProcess | undefined;
let session: Session | undefined;
let home: string | undefined;

/** La sessione aperta in `before` */
function app(): Session {
  if (!session) throw new Error('sessione non aperta');
  return session;
}

async function waitForDriver(): Promise<void> {
  const deadline = Date.now() + 10_000;
  while (Date.now() < deadline) {
    try {
      if ((await fetch(`${BASE}/status`)).ok) return;
    }
    catch {
      // non è ancora in ascolto
    }
    await new Promise(r => setTimeout(r, 200));
  }
  throw new Error('tauri-driver non risponde');
}

before(async () => {
  home = mkdtempSync(join(tmpdir(), 'tools-app-e2e-'));
  register(APP);
  driver = spawn('tauri-driver', ['--port', String(PORT)], {
    stdio: ['ignore', 'inherit', 'inherit'],
    env: {
      ...env,
      XDG_DATA_HOME: join(home, 'data'),
      XDG_CONFIG_HOME: join(home, 'config'),
    },
  });
  await waitForDriver();
  session = await Session.create(BASE, APP);
});

after(async () => {
  await session?.delete().catch(() => {
    // l'app può essersi già chiusa
  });
  driver?.kill();
  unregister();
  if (home) rmSync(home, { recursive: true, force: true });
});

describe('navigazione', () => {
  test('si apre su Generale, con avvio e sistema', async () => {
    assert.equal(await app().text('//h1'), 'Generale');
    await app().find('//*[normalize-space()=\'Avvio\']');
    await app().find('//*[normalize-space()=\'Sistema\']');
  });

  test('Vicinae ha la sua pagina e non sta nella home', async () => {
    assert.equal(await app().visible(button('Installa')), false);
    await app().click(button(VICINAE));
    assert.equal(await app().text('//h1'), VICINAE);
    await app().find('//*[normalize-space()=\'Stato\']');
    await app().find('//*[normalize-space()=\'Scorciatoie\']');
  });
});

describe('cinema mode', { skip: !usesPortal && 'solo KDE su Wayland' }, () => {
  test('si accende e si spegne dalla pagina', async () => {
    await app().click(button('Cinema mode'));
    await app().click(button('Accendi'), 30_000);
    await app().click(button('Spegni'));
    await app().find(button('Accendi'));
    assert.equal(await app().visible(alert('Errore')), false);
  });

  test('elenca gli schermi collegati', async () => {
    await app().find('//button[@data-slot=\'toggle\'][starts-with(@aria-label, \'Oscura \')]');
  });

  // i test di Vicinae partono dalla sua pagina
  test('si torna a Vicinae', async () => {
    await app().click(button(VICINAE));
    assert.equal(await app().text('//h1'), VICINAE);
  });
});

describe('installazione di Vicinae', () => {
  test('su un sistema pulito va installato e non ha scorciatoie', async () => {
    await app().find(button('Installa'));
    await app().find('//*[contains(normalize-space(), "dopo l\'installazione")]');
  });

  test('annullare la conferma non installa niente', async () => {
    await app().click(button('Installa'));
    await app().click(button('Annulla', DIALOG));
    await app().until('dialogo chiuso', async () => !(await app().visible(DIALOG)));
    await app().find(button('Installa'));
  });

  test('installa con avanzamento, poi si può rimuovere', { timeout: 300_000 }, async () => {
    await app().click(button('Installa'));
    await app().click(button('Installa', DIALOG));
    await app().find('//*[@data-slot=\'progress\']');
    await app().find(button('Rimuovi'), 240_000);
    // attiva anche se c'è già un altro server: il conflitto si segnala soltanto
    await app().until('badge Attiva', () => app().exists(ACTIVE), 30_000);
    assert.equal(await app().visible(alert('Non attiva')), false);
  });

  test('attiva, compare la scorciatoia', async () => {
    await app().find('//*[normalize-space()=\'Ricerca globale\']', 30_000);
  });

  test('su Wayland il portale le assegna i tasti', { skip: !usesPortal }, async () => {
    await app().find('//kbd[normalize-space()=\'F12\']', 30_000);
  });

  test('rimuovere torna allo stato pulito', { timeout: 60_000 }, async () => {
    await app().click(button('Rimuovi'));
    await app().click(button('Rimuovi', DIALOG));
    await app().find(button('Installa'), 30_000);
    assert.equal(await app().exists(ACTIVE), false);
  });
});
