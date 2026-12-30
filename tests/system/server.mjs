import { createServer } from "node:http";

/** A server on this computer only. Each path has one answer: a text, a file, or a function. */
export async function server(answers) {
  const asked = [];
  const own = createServer((request, response) => {
    asked.push({ path: request.url, time: Date.now(), agent: request.headers["user-agent"] });
    const answer = answers[request.url];
    if (typeof answer === "function") return answer(response);
    if (answer === undefined) return response.writeHead(404).end();
    response.writeHead(200, { "content-length": Buffer.byteLength(answer) }).end(answer);
  });
  await new Promise((resolve) => own.listen(0, "127.0.0.1", resolve));
  return {
    address: `http://127.0.0.1:${own.address().port}`,
    asked,
    answers,
    end: () => {
      own.closeAllConnections();
      return new Promise((resolve) => own.close(resolve));
    },
  };
}
