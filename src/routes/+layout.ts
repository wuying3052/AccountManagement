// Tauri 并没有 Node.js 服务端环境来进行真正的 SSR
// 所以我们使用 adapter-static 并以 index.html 作为 fallback 来将站点设为 SPA (单页应用) 模式
// 参见: https://svelte.dev/docs/kit/single-page-apps
// 参见: https://v2.tauri.app/start/frontend/sveltekit/ 获取更多信息
export const ssr = false;
