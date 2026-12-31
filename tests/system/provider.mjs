import { createServer } from "node:http";
import { setTimeout as pause } from "node:timers/promises";

const event = (content) => `event: ${content.type}\ndata: ${JSON.stringify(content)}\n\n`;

/** A provider that answers as the test says. It keeps every request that it gets. */
export async function provider(answer) {
  const requests = [];
  const open = new Set();
  const server = createServer(async (request, response) => {
    const parts = [];
    for await (const part of request) parts.push(part);
    const body = Buffer.concat(parts).toString();
    const one = { method: request.method, path: request.url, headers: request.headers, text: body, body: request.method === "POST" ? JSON.parse(body) : null, closed: false };
    requests.push(one);
    response.on("close", () => {
      one.closed = true;
    });
    if (request.method !== "POST") return response.writeHead(404).end();
    await answer(tools(response), one, requests.filter(({ method }) => method === "POST").length);
  });
  server.on("connection", (socket) => {
    open.add(socket);
    socket.on("close", () => open.delete(socket));
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const address = `http://127.0.0.1:${server.address().port}`;
  return {
    address: `${address}/v1/messages`,
    requests,
    asked: () => requests.filter(({ method }) => method === "POST"),
    connections: () => open.size,
    end: () => {
      for (const socket of open) socket.destroy();
      server.close();
    },
  };
}

function tools(response) {
  let index = 0;
  const begin = () => {
    if (!response.headersSent) response.writeHead(200, { "content-type": "text/event-stream" }).write(event({ type: "message_start", message: {} }));
  };
  const send = (content) => {
    begin();
    response.write(event(content));
  };
  return {
    response,
    send,
    pause,
    /** One part of text in as many pieces as given. */
    text(...pieces) {
      send({ type: "content_block_start", index, content_block: { type: "text", text: "" } });
      for (const text of pieces) send({ type: "content_block_delta", index, delta: { type: "text_delta", text } });
      send({ type: "content_block_stop", index });
      index += 1;
    },
    searches() {
      send({ type: "content_block_start", index: index++, content_block: { type: "server_tool_use", id: "s", name: "web_search", input: {} } });
    },
    found() {
      send({ type: "content_block_start", index: index++, content_block: { type: "web_search_tool_result", tool_use_id: "s", content: [] } });
    },
    source(title, url) {
      send({ type: "content_block_delta", index: index - 1, delta: { type: "citations_delta", citation: { type: "web_search_result_location", url, title } } });
    },
    end(reason = "end_turn") {
      send({ type: "message_delta", delta: { stop_reason: reason } });
      send({ type: "message_stop" });
      response.end();
    },
    fail(status, kind, headers = {}) {
      response.writeHead(status, { "content-type": "application/json", ...headers }).end(JSON.stringify({ type: "error", error: { type: kind, message: "" } }));
    },
  };
}
