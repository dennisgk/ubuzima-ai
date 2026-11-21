# Native UI design system

The shared implementation is `crates/ubuzima-app/src/design.rs`. It applies to Windows and the shared iOS UI; iOS rendering still requires device verification.

Inter is the interface font. The hierarchy uses 24-point page headings, 16-point body text, 15-point button labels, and 11–13-point metadata. Navy text, muted slate, teal accents, white surfaces and a pale background form one palette.

Common actions use original Lucide SVGs: copy, speech, translation, attachments, microphone, send, stop, back, history, share, edit, delete, export and playback. Icons render at 21 logical points inside 44-point Material3 interaction targets, with DPI-aware rasterization. Each control has a tooltip and an accessible action label. Filled teal indicates the primary action; tonal controls indicate secondary additions; destructive icons use red. Disabled controls remain visible and cannot run their action.

Primary task actions retain words when the action needs a clear explanation, such as reviewing a form or running an analysis. Language choices and answer options also retain words. Icon-only controls do not replace those meaningful choices.

The layout uses eight-point side margins, compact card padding and consistent rounded corners. Navigation collections use one shared row component with an icon, left-aligned title, muted subtitle and chevron. Rows replace nested cards containing duplicate headings and buttons.

Chats have a compact context toolbar, message-level icon actions, short timestamps with full-time tooltips, attachment previews and a single-row composer. The Send control is disabled for an empty draft and becomes Stop while inference runs. Suggested tasks appear in empty chats. Root navigation, conversation history, model selectors and notifications overlay content without moving it.

Verification includes real Windows wgpu screenshots at widths 320, 393 and 430 logical points; tests cover rendering at 320/375/393/430, composer bounds, persistence and popup layout stability. This is a design implementation and Windows verification record, not a completed accessibility or iOS audit.

Conversation history uses chat bubbles, not a circular reload arrow. Copy uses overlapping documents; speech uses a speaker; translation uses language characters; image-only attachment uses a photo-plus; Send uses a directional paper-plane arrow; Stop uses a square; edit uses a pencil; deletion uses a trash bin; export uses a downward file arrow. Primary text controls use white text on teal.

Interface copy omits offline/on-device badges, welcome slogans, repeated storage/privacy captions and generic footer paragraphs. AI opens with its page title, New conversation and saved chats. Data rows show counts. Form pages show the questions and progress without introductory slogans. Operational errors, field guidance and explicit demo identification remain contextual.
