import { createServer } from "node:http";
import { setTimeout as pause } from "node:timers/promises";

const event = (content) => `event: ${content.type ?? content.event_type}\ndata: ${JSON.stringify(content)}\n\n`;

/** How each provider writes an answer. Every function gives the events of one step. */
const forms = {
  claude: () => {
    let index = -1;
    const start = (block) => ({ type: "content_block_start", index: ++index, content_block: block });
    const delta = (content) => ({ type: "content_block_delta", index, delta: content });
    return {
      begin: () => [{ type: "message_start", message: {} }],
      text: (pieces) => [start({ type: "text", text: "" }), ...pieces.map((text) => delta({ type: "text_delta", text }))],
      searches: () => [start({ type: "server_tool_use", id: "s", name: "web_search", input: {} })],
      found: () => [start({ type: "web_search_tool_result", tool_use_id: "s", content: [] })],
      source: (title, url) => [delta({ type: "citations_delta", citation: { type: "web_search_result_location", url, title } })],
      end: (reason = "end_turn") => [{ type: "message_delta", delta: { stop_reason: reason } }, { type: "message_stop" }],
      error: (kind, message) => ({ type: "error", error: { type: kind, message } }),
    };
  },
  chatgpt: () => ({
    begin: () => [{ type: "response.created", response: {} }],
    text: (pieces) => pieces.map((delta) => ({ type: "response.output_text.delta", delta })),
    searches: () => [{ type: "response.web_search_call.in_progress", item_id: "ws_1" }],
    found: () => [{ type: "response.web_search_call.completed", item_id: "ws_1" }],
    source: (title, url) => [{ type: "response.output_text.annotation.added", annotation: { type: "url_citation", url, title } }],
    end: () => [{ type: "response.completed", response: { status: "completed" } }],
    error: (code, message) => ({ error: { code, message } }),
  }),
  gemini: () => ({
    begin: () => [{ event_type: "interaction.created", interaction: {} }],
    text: (pieces) => [{ event_type: "step.start", step: { type: "model_output" } }, ...pieces.map((text) => ({ event_type: "step.delta", delta: { type: "text", text } }))],
    searches: () => [{ event_type: "step.start", step: { type: "google_search_call" } }],
    found: (drawn) => [{ event_type: "step.start", step: { type: "google_search_result" } }, { event_type: "step.delta", delta: { type: "google_search_result", result: [{ search_suggestions: drawn }] } }],
    source: (title, url) => [{ event_type: "step.delta", delta: { type: "text_annotation_delta", annotations: [{ type: "url_citation", url, title }] } }],
    end: () => [{ event_type: "interaction.completed", interaction: { status: "completed" } }],
    error: (code, message) => ({ error: { code, message } }),
  }),
  mistral: () => ({
    begin: () => [{ type: "conversation.response.started" }],
    text: (pieces) => pieces.map((content) => ({ type: "message.output.delta", content })),
    searches: () => [{ type: "tool.execution.started", name: "web_search" }],
    found: () => [{ type: "tool.execution.done", name: "web_search" }],
    source: (title, url) => [{ type: "message.output.delta", content: { type: "tool_reference", title, url } }],
    end: () => [{ type: "conversation.response.done" }],
    error: (code, message) => ({ code, message }),
  }),
};

const can = (yes) => ({ supported: yes });
const claude = (id, name, day, efforts = true) => ({
  id,
  display_name: name,
  created_at: `${day}T00:00:00Z`,
  max_input_tokens: 1_000_000,
  capabilities: { effort: can(efforts), image_input: can(true), code_execution: can(true), server_tools: { web_search: can(true) } },
});
const gemini = (id, name) => ({ name: `models/${id}`, displayName: name, inputTokenLimit: 1_048_576, supportedGenerationMethods: ["generateContent"], thinking: true });
const mistral = (id, created) => ({ id, aliases: [], created, max_context_length: 1_000_000, capabilities: { completion_chat: true, vision: true, reasoning: true, function_calling: true } });

/** The models that each provider offers. */
export const lists = {
  claude: {
    data: [
      claude("claude-opus-5-6", "Claude Opus 5.6", "2026-12-03"),
      claude("claude-sonnet-5-6", "Claude Sonnet 5.6", "2026-12-02"),
      claude("claude-haiku-5-5", "Claude Haiku 5.5", "2026-11-01", false),
      claude("claude-fable-5-2", "Claude Fable 5.2", "2026-10-01"),
      claude("claude-sonnet-5-5", "Claude Sonnet 5.5", "2026-09-01"),
    ],
  },
  chatgpt: { data: [{ id: "gpt-6.3-astra", created: 40 }, { id: "gpt-6.2-sol", created: 30 }, { id: "gpt-6-luna", created: 20 }] },
  gemini: { models: [gemini("gemini-3.8-flash", "Gemini 3.8 Flash"), gemini("gemini-4-carbon", "Gemini Carbon")] },
  mistral: { data: [mistral("mistral-5-flash", 30), mistral("mistral-large-4", 20)] },
};

/** All four providers in one server. It answers as the test says, and keeps every request that it gets. */
export async function provider(answer = async ({ text, end }) => (text("Yes."), end())) {
  const requests = [];
  const open = new Set();
  const own = { lists: structuredClone(lists), refused: new Set(), list: null };
  const asked = () => requests.filter(({ method }) => method === "POST");
  const server = createServer(async (request, response) => {
    const parts = [];
    for await (const part of request) parts.push(part);
    const text = Buffer.concat(parts).toString();
    const [, name, path] = /^\/(\w+)(\/.*)$/.exec(request.url) ?? [];
    const { method, headers } = request;
    const one = { method, provider: name, path, headers, text, body: method === "POST" ? JSON.parse(text) : null, closed: false };
    requests.push(one);
    response.on("close", () => {
      one.closed = true;
    });
    const tools = toolsOf(response, name);
    if (method === "GET") {
      const key = headers["x-api-key"] ?? headers["x-goog-api-key"] ?? headers.authorization?.replace("Bearer ", "");
      if (own.refused.has(key)) return tools.fail(401, "authentication_error");
      if (own.list) return own.list(tools, one);
      return response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(own.lists[name]));
    }
    if (method !== "POST") return response.writeHead(404).end();
    await answer(tools, one, asked().length);
  });
  server.on("connection", (socket) => {
    open.add(socket);
    socket.on("close", () => open.delete(socket));
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  return Object.assign(own, {
    address: `http://127.0.0.1:${server.address().port}`,
    requests,
    asked,
    listed: () => requests.filter(({ method }) => method === "GET"),
    connections: () => open.size,
    end: () => {
      for (const socket of open) socket.destroy();
      server.close();
    },
  });
}

function toolsOf(response, name) {
  const form = (forms[name] ?? forms.claude)();
  const send = (...events) => {
    const all = response.headersSent ? events : [...form.begin(), ...events];
    if (!response.headersSent) response.writeHead(200, { "content-type": "text/event-stream" });
    for (const one of all) response.write(event(one));
  };
  return {
    response,
    send,
    pause,
    /** One part of text in as many pieces as given. */
    text: (...pieces) => send(...form.text(pieces)),
    searches: () => send(...form.searches()),
    found: (drawn = "") => send(...form.found(drawn)),
    source: (title, url) => send(...form.source(title, url)),
    end(reason) {
      send(...form.end(reason));
      response.end();
    },
    fail(status, code = "", headers = {}, message = "") {
      response.writeHead(status, { "content-type": "application/json", ...headers }).end(JSON.stringify(form.error(code, message)));
    },
  };
}
