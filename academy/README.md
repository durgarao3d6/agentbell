# AgentBell Academy

React, TypeScript and Vite serve the learning curriculum. From this directory, run `npm ci --ignore-scripts` followed by `npm run dev` or `npm run build`. CI uploads the generated `dist` directory.

The build publishes Markdown from `docs/code` and `docs/learning`. Review changes in those folders for public distribution. The site renders sanitized HTML and builds its search text from that HTML. Study progress and the color theme are stored in the browser.

See [the build guide](../docs/code/academy/build.md) and [the hosting configuration guide](../docs/code/academy/vercel.md).
