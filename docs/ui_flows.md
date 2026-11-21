# UI flows

The persistent UbuzimaAI header opens AI, Messages, Data and Profile. Each root keeps its route-specific scroll container. Nested chat, form, image and diagnostic pages have a slim icon-only Back row with the title aligned right. Side margins are eight logical points. Buttons use compact styles with visible outlines/fills and at least 44-point touch targets. The root menu, chat history and model selectors float above content and close on outside click or Escape.

AI creates, opens, renames and deletes locally saved conversations. Initial names use the first message until model title generation succeeds. Title provenance is stored internally; legacy (fallback) suffixes are removed when saved chats load. Manually renamed titles are preserved. The history list inside a conversation switches routes. Material action chips open a form, image manager, demo CHW list and saved data. Chats use local Qwen when its artifacts and the llama feature are installed; unavailable inference produces an explicit error rather than a scripted AI response.

Messages opens Aline Mukamana, a conspicuously simulated CHW. Only deterministic local replies exist. Sharing saves an actual local form reference after confirmation; nothing is delivered to a person. Image sharing is currently a count/appendix summary, not a durable snapshot of selected attachments.

Data has forms and images. Eight form sections contain eleven optional answers; severity zero is a valid answer and blank remains unanswered. Edits autosave. Review, finish, delete and JSON export are available. Images import from Windows file picker, normalize to PNG, select a real model and save real output. Automatic image routing, crop/rotate tools, camera and side-by-side comparison remain incomplete.

Profile persists Test User and the language choice. Diagnostic simulator switches test safe areas and keyboard space. Kinyarwanda Speak synthesizes actual MMS-TTS output, with local WAV playback, replay and stop. Recording and native English/French speech remain incomplete.
