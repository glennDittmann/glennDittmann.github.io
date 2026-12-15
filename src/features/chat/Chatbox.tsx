import { useState } from "react";
import { chat } from "./client";
import type { ChatRequest } from "./generated/ChatRequest";
import type { ChatMessage } from "./generated/ChatMessage";
import "./Chatbox.css";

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
      <li key={idx}>
        <strong>{messageAuthorDisplayname}</strong>:{" "}
        <span className="chatbox__message-text">{message.content}</span>
      </li>
    );
  });

  return (
    <details>
      <summary>Ask something about me</summary>

      <ol className="chatbox__history" aria-label="Conversation">
        {messagesDomElements}
      </ol>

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
            readOnly={isRequestPending}
          ></input>
        </label>
        <button disabled={isRequestPending}>Ask</button>
      </form>
      <p role="status">{isRequestPending ? "Joji is thinking" : ""}</p>
    </details>
  );
}
