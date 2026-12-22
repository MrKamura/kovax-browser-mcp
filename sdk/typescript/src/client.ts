import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

export interface KovaxClientOptions {
  /** Path to kovax-mcp binary. Default: "kovax-mcp" (must be in PATH) */
  binaryPath?: string;
  /** Backend (only "servo" is supported). Default: "servo" */
  backend?: "servo";
  /** Additional environment variables */
  env?: Record<string, string>;
}

export interface NavigateResult {
  tab_id: string;
  url: string;
  title: string;
  status: number;
}

export interface TabInfo {
  id: string;
  url: string;
  title: string;
  active: boolean;
}

interface ToolResultContent {
  type: string;
  text?: string;
  data?: string;
  mimeType?: string;
}

interface ToolResult {
  content: ToolResultContent[];
  isError?: boolean;
}

/**
 * TypeScript client for Kovax MCP browser runtime (Servo, single-agent).
 *
 * Spawns a kovax-mcp process and communicates via MCP stdio transport.
 *
 * @example
 * ```typescript
 * const kovax = new KovaxClient({ backend: "servo" });
 * await kovax.start();
 *
 * await kovax.goto("https://example.com");
 * const snapshot = await kovax.snapshot();
 * console.log(snapshot);
 *
 * await kovax.stop();
 * ```
 */
export class KovaxClient {
  private client: Client | null = null;
  private transport: StdioClientTransport | null = null;
  private options: Required<KovaxClientOptions>;

  constructor(options: KovaxClientOptions = {}) {
    this.options = {
      binaryPath: options.binaryPath ?? "kovax-mcp",
      backend: options.backend ?? "servo",
      env: options.env ?? {},
    };
  }

  /**
   * Start the kovax-mcp process and connect via MCP.
   */
  async start(): Promise<void> {
    const env: Record<string, string> = {
      ...(process.env as Record<string, string>),
      KOVAX_BACKEND: this.options.backend,
      ...this.options.env,
    };

    this.transport = new StdioClientTransport({
      command: this.options.binaryPath,
      env,
    });

    this.client = new Client(
      {
        name: "kovax-sdk",
        version: "0.1.0",
      },
      {
        capabilities: {},
      }
    );

    await this.client.connect(this.transport);
  }

  /**
   * Stop the kovax-mcp process.
   */
  async stop(): Promise<void> {
    if (this.client) {
      await this.client.close();
      this.client = null;
    }
    if (this.transport) {
      await this.transport.close();
      this.transport = null;
    }
  }

  /**
   * Navigate to a URL.
   */
  async goto(url: string): Promise<NavigateResult> {
    const result = await this.callTool("goto", { url });
    return JSON.parse(this.text(result));
  }

  /**
   * Get accessibility snapshot.
   */
  async snapshot(params?: {
    format?: "a11y" | "markdown" | "both";
  }): Promise<string> {
    const args: Record<string, unknown> = {};
    if (params?.format) {
      args.format = params.format;
    }
    const result = await this.callTool("snapshot", args);
    return this.text(result);
  }

  /**
   * Extract page as markdown.
   */
  async markdown(): Promise<string> {
    const result = await this.callTool("markdown", {});
    return this.text(result);
  }

  /**
   * Click an element by ref.
   */
  async click(refId: string): Promise<string> {
    const result = await this.callTool("click", { ref_id: refId });
    return this.text(result);
  }

  /**
   * Fill a textbox by ref.
   */
  async fill(refId: string, text: string): Promise<string> {
    const result = await this.callTool("fill", { ref_id: refId, text });
    return this.text(result);
  }

  /**
   * List tabs in this process.
   */
  async tabs(): Promise<{ tabs: TabInfo[] }> {
    const result = await this.callTool("tabs", {});
    return JSON.parse(this.text(result));
  }

  /**
   * Focus a tab.
   */
  async tabFocus(tabId: string): Promise<TabInfo> {
    const result = await this.callTool("tab_focus", { tab_id: tabId });
    return JSON.parse(this.text(result));
  }

  /**
   * Capture a screenshot. Returns PNG bytes.
   */
  async screenshot(): Promise<Buffer> {
    const result = await this.callTool("screenshot", {});
    const imageContent = result.content.find((c) => c.type === "image");
    if (!imageContent || !imageContent.data) {
      throw new Error("No image in screenshot response");
    }
    return Buffer.from(imageContent.data, "base64");
  }

  /**
   * Go back in the active tab's history. Returns the landed url and title.
   */
  async back(): Promise<NavigateResult> {
    const result = await this.callTool("back", {});
    return JSON.parse(this.text(result));
  }

  /**
   * Go forward in the active tab's history. Returns the landed url and title.
   */
  async forward(): Promise<NavigateResult> {
    const result = await this.callTool("forward", {});
    return JSON.parse(this.text(result));
  }

  /**
   * Reload the active tab's current page. Returns the reloaded url and title.
   */
  async reload(): Promise<NavigateResult> {
    const result = await this.callTool("reload", {});
    return JSON.parse(this.text(result));
  }

  /**
   * Scroll the active page. Omit amount to scroll by one viewport.
   */
  async scroll(
    direction: "up" | "down" | "left" | "right" | "top" | "bottom",
    amount?: number,
  ): Promise<string> {
    const args: Record<string, unknown> = { direction };
    if (amount !== undefined) {
      args.amount = amount;
    }
    const result = await this.callTool("scroll", args);
    return this.text(result);
  }

  /**
   * Hover over an element by ref from the last snapshot.
   */
  async hover(refId: string): Promise<string> {
    const result = await this.callTool("hover", { ref_id: refId });
    return this.text(result);
  }

  /**
   * Select an option in a select element by ref. Value matches the option's
   * value attribute or visible text.
   */
  async selectOption(refId: string, value: string): Promise<string> {
    const result = await this.callTool("select_option", { ref_id: refId, value });
    return this.text(result);
  }

  /**
   * Press a key (Enter, Tab, Escape, ArrowDown, etc.) on the focused element
   * or a given ref.
   */
  async pressKey(key: string, refId?: string): Promise<string> {
    const args: Record<string, unknown> = { key };
    if (refId !== undefined) {
      args.ref_id = refId;
    }
    const result = await this.callTool("press_key", args);
    return this.text(result);
  }

  /**
   * Open a new tab, optionally at a policy-checked URL. The new tab becomes active.
   */
  async newTab(url?: string): Promise<TabInfo> {
    const args: Record<string, unknown> = {};
    if (url !== undefined) {
      args.url = url;
    }
    const result = await this.callTool("new_tab", args);
    return JSON.parse(this.text(result));
  }

  /**
   * Close a tab by id from tabs().
   */
  async closeTab(tabId: string): Promise<string> {
    const result = await this.callTool("close_tab", { tab_id: tabId });
    return this.text(result);
  }

  /**
   * Get server status.
   */
  async status(): Promise<Record<string, unknown>> {
    const result = await this.callTool("status", {});
    return JSON.parse(this.text(result));
  }

  private async callTool(name: string, args: Record<string, unknown>): Promise<ToolResult> {
    if (!this.client) {
      throw new Error("Not connected. Call start() first.");
    }
    const result = await this.client.callTool({ name, arguments: args });
    return result as unknown as ToolResult;
  }

  private text(result: ToolResult): string {
    const block = result.content.find((c) => c.type === "text");
    if (!block?.text) {
      throw new Error("No text content in response");
    }
    return block.text;
  }
}
