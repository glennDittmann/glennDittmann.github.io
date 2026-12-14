import { useState } from "react";
import { chat } from "./client";
import type { ChatRequest } from "./generated/ChatRequest";

export default function Chatbox() {
  const [draft, setDraft] = useState("");
  const [answer, setAnswer] = useState("");
  const [isRequestPending, setIsRequestPending] = useState(false);

  const sendMessage = async (question: string) => {
    if (question === "" || isRequestPending) {
      return;
    }

    setIsRequestPending(true);

    const chatRequest: ChatRequest = { messages: [{ role: "user", content: question }] };

    try {
      const response = await chat(chatRequest);
      setAnswer(response.answer);
      setDraft("");
    } catch (error: unknown) {
      setAnswer(error instanceof Error ? error.message : "Chat request failed.");
    } finally {
      setIsRequestPending(false);
    }
  };

  return (
    <details>
      <summary>Ask something about me</summary>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void sendMessage(draft.trim());
        }}
      >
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
      <label>The LLMs answer is: {isRequestPending ? "cooking the answer" : answer}</label>
    </details>
  );
}
