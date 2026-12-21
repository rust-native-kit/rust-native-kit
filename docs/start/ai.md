# Work with an AI assistant

Let Claude Code, Cursor or another assistant write your app, see it and check its own work.

A new app is ready for this. For an app that you already have, run this in its folder:

```sh
rnkit ai
```

It adds a guide and a connection, and keeps the lines that you wrote in those files.

| File | What it is for |
| --- | --- |
| `AGENTS.md` | The guide: how to write a screen, the common mistakes and how to check the work |
| `CLAUDE.md` | Points Claude Code to the guide |
| `.mcp.json` | Connects Claude Code to the running app |
| `.cursor/mcp.json` | Connects Cursor to the running app |

## Try it

1. Run `rnkit dev web`, or another platform, and leave it open.
2. Start your assistant in the folder of the app. It can ask whether to use the `rnkit` tools.
3. Ask for something that you can see: "Make the button on the home screen green and show me the screen."

The assistant edits the code, the open app reloads, and the assistant looks at the result.

## Ask for a network feature

The generated project instructions describe the five optional
[networking packages](../guide/networking.md). A useful task for a coding
assistant is specific about the server contract and what to verify.

> Use the existing title endpoint. Put the request in `src/api.rs` and the
> cache in a model shared by the two book screens. Include the account in
> the key. Keep the scroll container mounted during refresh. Verify that
> two simultaneous reads send one GET, an offline retry works, and logout
> clears data. Show the result of `rnkit_network` with no credentials.

Look up `rnkit api QueryCache::query --common --json` before writing code.
The result includes the required feature, signature, source location,
example and guide link. Check the app's enabled targets. A browser
gRPC call requires a gRPC-Web endpoint. A background stream needs an
owner and a cancellation policy. Avoid inventing endpoints, success
responses and platform glue.

## What the assistant can do

| Tool | In a shell | What it does |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | Shows the screen: a picture, and each view with its text, place, colors, state and line of code |
| `rnkit_press` | `rnkit press "Save"` | Presses a button and tells what changed |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Puts text in a field |
| `rnkit_set` | `rnkit set "Volume" 40` | Moves a switch, slider or picker |
| `rnkit_network` | `rnkit inspect --target web network --json` | Shows recent HTTP, WebSocket and gRPC metadata from the debug host. Select the running target |
| `rnkit_logs` | `rnkit logs` | Reads prints, panics and the result of the last reload |
| `rnkit_notes` | `rnkit notes` | Reads the notes that you left in DevTools |
| `rnkit_api` | `rnkit api button --common` | Finds the real signature of a function |
| `rnkit_context` | `rnkit context` | Lists the platforms and source files of the app |

An assistant without MCP can use the shell commands. Windows gives no picture yet, so the assistant reads the list there.

## Point at what you mean

Press `d` in the terminal of `rnkit dev` to open [DevTools](../devtools.md). Pick a view, write "less space here", and tell the assistant: "see my notes". It gets the view, its line of code and the current values.

## Another assistant

Any MCP client can start `rnkit mcp` in the folder of the app. It talks over standard input and output.

```json
{ "mcpServers": { "rnkit": { "command": "rnkit", "args": ["mcp"] } } }
```

With several apps running at once, add `"--target", "web"` to the arguments. For a chat without tools, paste [llms.txt](https://rnkit.dev/llms.txt) or the longer [llms-full.txt](https://rnkit.dev/llms-full.txt).

## Privacy

The tools work only while `rnkit dev` runs, and only on your computer. The assistant sees the texts and pictures of the app, so use test accounts and test data. A release build has none of these tools.
