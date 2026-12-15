import { useState } from "react";
import { chat } from "./client";
import type { ChatRequest } from "./generated/ChatRequest";
import type { ChatMessage } from "./generated/ChatMessage";

export default function Chatbox() {
  const [draft, setDraft] = useState("");
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [isRequestPending, setIsRequestPending] = useState(false);
  const [errorMessage, setErrorMessage] = useState("");

  const sendMessage = async (question: string) => {
    if (question === "" || isRequestPending) {
      return;
    }

    setErrorMessage("");
    setIsRequestPending(true);

    const outgoingMessages: ChatMessage[] = [...messages, { role: "user", content: question }];
    const chatRequest: ChatRequest = { messages: outgoingMessages };

    try {
      const response = await chat(chatRequest);
      setMessages([...outgoingMessages, { role: "assistant", content: response.answer }]);
      setDraft("");
    } catch (error: unknown) {
      setErrorMessage(error instanceof Error ? error.message : "Chat request failed.");
    } finally {
      setIsRequestPending(false);
    }
  };

  const messagesDomElements = messages.map((message, idx) => {
    const messageAuthorDisplayname = message.role === "assistant" ? "Joji" : "You";

    return (
      <div key={idx}>
        {messageAuthorDisplayname}: {message.content}
      </div>
    );
  });

  return (
    <details>
      <summary>Ask something about me</summary>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void sendMessage(draft.trim());
        }}
      >
        {errorMessage && <div role="alert">Something went wrong: {errorMessage}</div>}
        <label>
          Your question about Glenn.
          <input
            value={draft}
            onChange={(event) => setDraft(event.currentTarget.value)}
            disabled={isRequestPending}
          ></input>
        </label>
        <button disabled={isRequestPending}>Ask</button>
      </form>
      <p role="status">{isRequestPending ? "Joji is thinking" : ""}</p>
      {messagesDomElements}
    </details>
  );
}
