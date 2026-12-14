import type { ChatRequest } from "./generated/ChatRequest";
import type { ChatResponse } from "./generated/ChatResponse";

export async function chat(request: ChatRequest): Promise<ChatResponse> {
  const chat_route = "/api/chat";
  const response = await fetch(chat_route, {
    method: "POST",
    body: JSON.stringify(request),
    headers: {
      "Content-Type": "application/json",
    },
  });

  if (!response.ok) {
    let message = `Chat Request failed (HTTP ${response.status})`;
    try {
      const body: unknown = await response.json();

      if (
        typeof body === "object" &&
        body !== null &&
        "error" in body &&
        typeof body.error === "string"
      ) {
        message = body.error;
      }
    } catch {
      // The error body was not readable as json so we keep the default error message.
    }
    throw new Error(message);
  }

  const body: unknown = await response.json();

  if (
    typeof body !== "object" ||
    body === null ||
    !("answer" in body) ||
    typeof body.answer !== "string"
  ) {
    throw new Error("Expected /api/chat to return an object with a string answer.");
  }

  return { answer: body.answer };
}
