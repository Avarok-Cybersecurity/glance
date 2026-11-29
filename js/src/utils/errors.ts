// axe.utils.serializeError and RuleError (api-utils.md).

export interface SerializedError {
  message: string;
  stack: string | undefined;
  name: string;
  cause?: unknown;
}

export function serializeError(err: unknown): SerializedError {
  if (!(err instanceof Error)) return { message: String(err), stack: undefined, name: 'Error' };
  const out: SerializedError = { message: err.message, stack: err.stack, name: err.name };
  const cause = (err as { cause?: unknown }).cause;
  if (cause !== undefined) out.cause = cause instanceof Error ? serializeError(cause) : cause;
  return out;
}

export interface RuleErrorInit {
  error: unknown;
  ruleId?: string;
  method?: string;
  errorNode?: unknown;
}

/** An error inside a rule: `<original message> Skipping <ruleId> rule.` */
export class RuleError {
  name: string;
  message: string;
  ruleId: string | undefined;
  method: string | undefined;

  constructor(init: RuleErrorInit) {
    const e = init.error instanceof Error ? init.error : new Error(String(init.error));
    this.name = e.name;
    this.message = `${e.message} Skipping ${String(init.ruleId)} rule.`;
    this.ruleId = init.ruleId;
    this.method = init.method;
    const hidden = (key: string, value: unknown): void => {
      Object.defineProperty(this, key, { value, enumerable: false, writable: true, configurable: true });
    };
    hidden('stack', e.stack);
    const cause = (e as { cause?: unknown }).cause;
    if (cause !== undefined) hidden('cause', serializeError(cause));
    if (init.errorNode !== undefined) hidden('errorNode', init.errorNode);
  }
}
