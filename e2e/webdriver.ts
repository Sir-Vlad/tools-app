// Client WebDriver minimo (protocollo W3C su HTTP), senza dipendenze:
// basta per i test end-to-end con tauri-driver.

const DEFAULT_TIMEOUT = 10_000;

type Method = 'GET' | 'POST' | 'DELETE';

/** Risposta del protocollo: il dato utile sta in `value` */
interface Reply<T> {
  value: T & { message?: string };
}

async function request<T>(base: string, method: Method, path: string, body?: unknown): Promise<T> {
  const res = await fetch(`${base}${path}`, {
    method,
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const json = await res.json() as Reply<T>;
  if (!res.ok) throw new Error(`${method} ${path}: ${json.value?.message ?? res.status}`);
  return json.value;
}

/** Riferimento a un elemento: un oggetto con una sola chiave, l'identificatore W3C */
type ElementRef = Record<string, string>;

const elementId = (ref: ElementRef): string => {
  const [id] = Object.values(ref);
  if (!id) throw new Error(`riferimento a elemento non valido: ${JSON.stringify(ref)}`);
  return id;
};

export class Session {
  static async create(base: string, application: string): Promise<Session> {
    const value = await request<{ sessionId: string }>(base, 'POST', '/session', {
      capabilities: { alwaysMatch: { 'tauri:options': { application } } },
    });
    return new Session(base, value.sessionId);
  }

  readonly base: string;
  readonly id: string;

  constructor(base: string, id: string) {
    this.base = base;
    this.id = id;
  }

  cmd<T = unknown>(method: Method, path: string, body?: unknown): Promise<T> {
    return request<T>(this.base, method, `/session/${this.id}${path}`, body);
  }

  async delete(): Promise<void> {
    await this.cmd('DELETE', '');
  }

  private displayed(el: string): Promise<boolean> {
    return this.cmd<boolean>('GET', `/element/${el}/displayed`);
  }

  /** Elementi che corrispondono all'XPath, subito */
  async findAll(xpath: string): Promise<string[]> {
    const found = await this.cmd<ElementRef[]>('POST', '/elements', { using: 'xpath', value: xpath });
    return found.map(elementId);
  }

  /** Aspetta che `check` restituisca un valore vero e lo restituisce */
  async until<T>(what: string, check: () => Promise<T>, timeout = DEFAULT_TIMEOUT): Promise<NonNullable<T>> {
    const deadline = Date.now() + timeout;
    let last: Error | undefined;
    while (Date.now() < deadline) {
      try {
        const value = await check();
        if (value) return value;
      }
      catch (e) {
        last = e instanceof Error ? e : new Error(String(e));
      }
      await new Promise(r => setTimeout(r, 200));
    }
    throw new Error(`timeout: ${what}${last ? ` (${last.message})` : ''}`);
  }

  /** Aspetta un elemento visibile */
  async find(xpath: string, timeout?: number): Promise<string> {
    return this.until(xpath, async () => {
      for (const el of await this.findAll(xpath)) {
        if (await this.displayed(el)) return el;
      }
      return null;
    }, timeout);
  }

  async click(xpath: string, timeout?: number): Promise<void> {
    const el = await this.find(xpath, timeout);
    await this.cmd('POST', `/element/${el}/click`, {});
  }

  async text(xpath: string, timeout?: number): Promise<string> {
    const el = await this.find(xpath, timeout);
    return this.cmd<string>('GET', `/element/${el}/text`);
  }

  /**
   * Esiste un elemento nel DOM, visibile o no, senza aspettare. Serve per gli
   * elementi con `overflow: hidden` o `line-clamp`: WebKitWebDriver li dà per
   * non visibili anche quando si vedono.
   */
  async exists(xpath: string): Promise<boolean> {
    return (await this.findAll(xpath)).length > 0;
  }

  /** Esiste un elemento visibile, senza aspettare */
  async visible(xpath: string): Promise<boolean> {
    for (const el of await this.findAll(xpath)) {
      if (await this.displayed(el)) return true;
    }
    return false;
  }
}

/** XPath di un pulsante dal suo testo */
export const button = (text: string, within = ''): string => `${within}//button[normalize-space()='${text}']`;
