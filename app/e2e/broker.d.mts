export interface TestBroker {
  /** ws://127.0.0.1:<port> */
  url: string;
  port: number;
  /** PUBLISH packets received so far. */
  readonly published: number;
  close(): Promise<void>;
}

export function startBroker(port?: number, options?: { keeps?: boolean }): Promise<TestBroker>;
