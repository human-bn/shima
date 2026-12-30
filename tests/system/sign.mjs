import { createHash, generateKeyPairSync, randomBytes, sign } from "node:crypto";

/** Signs as minisign does, with a key that exists only during a test. */
export function signer() {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const id = randomBytes(8);
  const raw = publicKey.export({ format: "der", type: "spki" }).subarray(-32);
  const own = (data) => sign(null, data, privateKey);
  return {
    key: Buffer.concat([Buffer.from("Ed"), id, raw]).toString("base64"),
    sign(data) {
      const first = own(createHash("blake2b512").update(data).digest());
      const comment = "timestamp:0";
      const both = own(Buffer.concat([first, Buffer.from(comment)]));
      return [
        "untrusted comment: signature",
        Buffer.concat([Buffer.from("ED"), id, first]).toString("base64"),
        `trusted comment: ${comment}`,
        both.toString("base64"),
        "",
      ].join("\n");
    },
  };
}
