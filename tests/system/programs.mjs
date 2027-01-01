import { createServer } from "node:http";

/** A server that behaves like a program on the computer of the user. It can be closed and opened again at the same address. */
async function program(handle) {
  const requests = [];
  const open = new Set();
  let place = 0;
  let server = null;
  const start = async () => {
    server = createServer(async (request, response) => {
      const parts = [];
      for await (const part of request) parts.push(part);
      const text = Buffer.concat(parts).toString();
      const one = { method: request.method, path: request.url, headers: request.headers, body: text ? JSON.parse(text) : null, closed: false };
      requests.push(one);
      response.on("close", () => {
        one.closed = true;
      });
      const give = (content, status = 200) => response.writeHead(status, { "content-type": "application/json" }).end(JSON.stringify(content));
      await handle(one, give, response);
    });
    server.on("connection", (socket) => {
      open.add(socket);
      socket.on("close", () => open.delete(socket));
    });
    await new Promise((resolve) => server.listen(place, "127.0.0.1", resolve));
    place = server.address().port;
  };
  const end = async () => {
    for (const socket of open) socket.destroy();
    const old = server;
    server = null;
    if (old) await new Promise((resolve) => old.close(resolve));
  };
  await start();
  const to = (path) => requests.filter((one) => one.path === path);
  return { address: `http://127.0.0.1:${place}`, requests, to, start, end };
}

const abilities = { "qwen2.5vl:7b": ["completion", "vision", "tools"], "gemma3:12b": ["completion", "vision"], "llama3.2:3b": ["completion", "tools"], "nomic-embed": ["embedding"], "switch:4b": ["completion", "vision", "thinking"], "levels:20b": ["completion", "vision", "thinking"], "old:4b": ["completion", "vision", "thinking"], "never:4b": ["completion", "vision"] };
/** What Ollama tells about the thinking of a model. Older versions tell nothing of this kind. */
const thinking = { "switch:4b": { values: [true, false], default: true }, "levels:20b": { values: ["low", "medium", "high"], default: "medium" }, "never:4b": { values: [false], default: false } };
const usual = ["qwen2.5vl:7b", "gemma3:12b", "llama3.2:3b", "nomic-embed"];

/** Ollama. A model answers what the test says, or searches the web first. */
export async function ollama({ models = usual, isNew = false, signed = true, answer = async ({ text, end }) => (text("Yes."), end()) } = {}) {
  const own = { models, signed, answer, found: null };
  const signing = { error: "unauthorized", signin_url: "https://ollama.com/connect?name=test&key=test" };
  const one = await program(async (request, give, response) => {
    const { path, body } = request;
    if (path === "/api/tags") return give({ models: own.models.map((name) => ({ name, model: name, digest: name, details: {}, ...(isNew && { capabilities: abilities[name], details: { context_length: 131_072 } }) })) });
    if (path === "/api/show") return give({ capabilities: abilities[body.model], details: {}, model_info: { "test.context_length": 131_072 }, ...(thinking[body.model] && { thinking: thinking[body.model] }) });
    if (path === "/api/me") return own.signed ? give({ name: "somebody", email: "somebody@example.org" }) : give(signing, 401);
    if (path === "/api/experimental/web_search") {
      if (!own.signed) return give(signing, 401);
      return own.found ? own.found(give) : give({ results: [1, 2, 3].map((number) => ({ title: `Page ${number} about ${body.query}`, url: `https://example.org/${number}`, content: `Fact ${number}` })) });
    }
    if (path !== "/api/chat") return give({ error: "not found" }, 404);
    if (!own.models.includes(body.model)) return give({ error: `model '${body.model}' not found` }, 404);
    if (!body.messages.length) return give({ model: body.model, done: true, done_reason: "load" });
    const say = (message, more = { done: false }) => {
      if (!response.headersSent) response.writeHead(200, { "content-type": "application/x-ndjson" });
      response.write(`${JSON.stringify({ model: body.model, message: { role: "assistant", content: "", ...message }, ...more })}\n`);
    };
    const tools = {
      response,
      give,
      text: (...pieces) => pieces.forEach((content) => say({ content })),
      thinks: (thinking) => say({ thinking }),
      search: (query) => say({ tool_calls: [{ function: { name: "web_search", arguments: { query } } }] }),
      end: () => (say({}, { done: true, done_reason: "stop" }), response.end()),
    };
    await own.answer(tools, request);
  });
  const questions = () => one.to("/api/chat").filter(({ body }) => body.messages.length);
  const loads = () => one.to("/api/chat").filter(({ body }) => !body.messages.length);
  return Object.assign(own, one, { questions, loads });
}

/** LM Studio, with one model that sees and one that does not. */
export async function studio({ answer = "Yes." } = {}) {
  const own = { loaded: false };
  const model = (key, name, vision) => ({ type: "llm", key, display_name: name, max_context_length: 32_768, capabilities: { vision, trained_for_tool_use: true }, loaded_instances: own.loaded ? [{ id: key, config: { context_length: 8192 } }] : [] });
  const one = await program(async ({ path, body }, give, response) => {
    if (path === "/api/v1/models") return give({ models: [model("google/gemma-4", "Gemma 4", true), model("small", "Small", false), { type: "embedding", key: "nomic", display_name: "Nomic", loaded_instances: [] }] });
    if (path !== "/v1/chat/completions") return give({ error: "Unexpected endpoint or method." });
    own.loaded = true;
    if (!body.stream) return give({ choices: [{ message: { content: "." }, finish_reason: "length" }] });
    response.writeHead(200, { "content-type": "text/event-stream" });
    const say = (delta, finish_reason = null) => response.write(`data: ${JSON.stringify({ choices: [{ index: 0, delta, finish_reason }] })}\n\n`);
    say({ role: "assistant", reasoning_content: "Let me think." });
    say({ content: answer });
    say({}, "stop");
    response.end("data: [DONE]\n\n");
  });
  const questions = () => one.to("/v1/chat/completions").filter(({ body }) => body.stream);
  return Object.assign(own, one, { questions });
}

/** An address of this computer where nobody answers. */
export async function nobody() {
  const one = await program(() => {});
  await one.end();
  return one.address;
}
