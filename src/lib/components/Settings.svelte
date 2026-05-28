<script lang="ts">
    import {
        Settings,
        Database,
        Info,
        FolderOpen,
        ExternalLink,
        Github,
        RotateCcw,
    } from "lucide-svelte";
    import { accountStore } from "$lib/store.svelte";
    import { open, ask } from "@tauri-apps/plugin-dialog";
    import { revealItemInDir, openUrl } from "@tauri-apps/plugin-opener";
    import { getVersion } from "@tauri-apps/api/app";
    import { onMount } from "svelte";
    import { showToast } from "$lib/toast.svelte";

    let appVersion = $state("正在加载...");

    onMount(async () => {
        try {
            appVersion = await getVersion();
        } catch (e) {
            console.error("Failed to get version:", e);
            appVersion = "未知";
        }
    });

    async function handleOpenGithub() {
        try {
            await openUrl("https://github.com/wuying3052");
        } catch (e: any) {
            console.error(e);
        }
    }

    async function handleChangeDataDir() {
        try {
            const selected = await open({
                directory: true,
                multiple: false,
                title: "选择数据存储位置",
            });

            if (selected) {
                const confirmed = await ask(
                    `确定要将数据迁移到 "${selected}" 吗？\n当前数据文件将被移动到新位置。`,
                    { title: "确认迁移", kind: "warning" },
                );
                if (confirmed) {
                    await accountStore.setDataDir(selected as string);
                    showToast("数据迁移成功", "success");
                }
            }
        } catch (e: any) {
            showToast(e.message, "error");
        }
    }

    async function handleResetDataDir() {
        try {
            const confirmed = await ask(
                "确定要将数据存储位置重置为默认目录吗？\n当前数据文件将被迁移回默认位置。",
                { title: "确认重置", kind: "warning" },
            );
            if (confirmed) {
                await accountStore.resetDataDir();
                showToast("已重置为默认存储位置", "success");
            }
        } catch (e: any) {
            showToast(e.message, "error");
        }
    }

    async function handleOpenFolder() {
        if (accountStore.dataDir) {
            try {
                await revealItemInDir(accountStore.dataDir);
            } catch (e: any) {
                showToast("无法打开文件夹: " + e.message, "error");
            }
        }
    }
</script>

<div class="settings-container">
    <header class="settings-header">
        <div class="header-icon">
            <Settings size={24} />
        </div>
        <div>
            <h1>设置</h1>
            <p class="text-muted">管理应用偏好与数据存储</p>
        </div>
    </header>

    <div class="settings-content">
        <!-- 常规设置 -->
        <section class="settings-section">
            <div class="section-header">
                <Settings size={20} />
                <h2>常规</h2>
            </div>
            <div class="section-body">
                <div class="setting-item">
                    <div class="setting-info">
                        <h3>主题</h3>
                        <p>选择应用的外观主题</p>
                    </div>
                    <div class="setting-control">
                        <select class="select-input" disabled title="即将推出">
                            <option>跟随系统</option>
                            <option>浅色</option>
                            <option>深色</option>
                        </select>
                    </div>
                </div>
                <div class="setting-item">
                    <div class="setting-info">
                        <h3>语言</h3>
                        <p>选择应用的显示语言</p>
                    </div>
                    <div class="setting-control">
                        <select class="select-input" disabled title="即将推出">
                            <option>简体中文</option>
                            <option>English</option>
                        </select>
                    </div>
                </div>
            </div>
        </section>

        <!-- 数据存储 -->
        <section class="settings-section">
            <div class="section-header">
                <Database size={20} />
                <h2>数据存储</h2>
            </div>
            <div class="section-body">
                <div class="setting-item vertical">
                    <div class="setting-info">
                        <h3>存储位置</h3>
                        <p>所有加密数据和分类信息都存储在此文件夹中</p>
                    </div>
                    <div class="path-container">
                        <code class="path-display">
                            {accountStore.dataDir || "正在加载路径..."}
                        </code>
                        <div class="path-actions">
                            <button
                                class="btn-action"
                                onclick={handleOpenFolder}
                                title="在文件管理器中打开"
                            >
                                <ExternalLink size={16} />
                                <span>打开文件夹</span>
                            </button>
                            <button
                                class="btn-action primary"
                                onclick={handleChangeDataDir}
                                title="迁移数据到新位置"
                            >
                                <FolderOpen size={16} />
                                <span>更改位置</span>
                            </button>
                            <button
                                class="btn-action"
                                onclick={handleResetDataDir}
                                title="迁移数据回默认位置"
                            >
                                <RotateCcw size={16} />
                                <span>重置为默认</span>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- 关于 -->
        <section class="settings-section">
            <div class="section-header">
                <Info size={20} />
                <h2>关于</h2>
            </div>
            <div class="section-body">
                <div class="setting-item">
                    <div class="setting-info">
                        <h3>当前版本</h3>
                        <p>v{appVersion}</p>
                    </div>
                </div>
                <div class="setting-item">
                    <div class="setting-info">
                        <h3>开发者</h3>
                        <p>wuying3052</p>
                    </div>
                    <div class="setting-control">
                        <button class="btn-action" onclick={handleOpenGithub}>
                            <Github size={16} />
                            <span>GitHub</span>
                        </button>
                    </div>
                </div>
            </div>
        </section>
    </div>
</div>

<style>
    .settings-container {
        padding: 2.5rem 2rem;
        max-width: 800px;
        margin: 0 auto;
        color: var(--color-text-main);
    }

    .settings-header {
        display: flex;
        align-items: center;
        gap: 1.25rem;
        margin-bottom: 3rem;
    }

    .settings-header p {
        margin: 0.25rem 0 0 0;
        font-size: 0.95rem;
    }

    .header-icon {
        width: 56px;
        height: 56px;
        border-radius: 14px;
        background: white;
        border: 1px solid var(--color-border);
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--color-primary);
        box-shadow: var(--shadow-sm);
    }

    h1 {
        font-size: 1.75rem;
        font-weight: 700;
        margin: 0;
        letter-spacing: -0.025em;
    }

    .settings-section {
        background: white;
        border-radius: var(--radius-lg);
        border: 1px solid var(--color-border);
        overflow: hidden;
        margin-bottom: 2rem;
        box-shadow: var(--shadow-sm);
    }

    .section-header {
        padding: 1.25rem 1.75rem;
        border-bottom: 1px solid var(--color-divider);
        display: flex;
        align-items: center;
        gap: 0.875rem;
        background: #fcfdfe;
    }

    .section-header h2 {
        font-size: 1.1rem;
        font-weight: 600;
        margin: 0;
        color: var(--color-text-main);
    }

    .setting-item {
        padding: 1.5rem 1.75rem;
        display: flex;
        align-items: center;
        justify-content: space-between;
        border-bottom: 1px solid var(--color-divider);
    }

    .setting-item.vertical {
        flex-direction: column;
        align-items: flex-start;
        gap: 1.25rem;
    }

    .setting-item:last-child {
        border-bottom: none;
    }

    .setting-info h3 {
        font-size: 1rem;
        font-weight: 600;
        margin: 0 0 0.375rem 0;
        color: var(--color-text-main);
    }

    .setting-info p {
        font-size: 0.875rem;
        color: var(--color-text-secondary);
        margin: 0;
        line-height: 1.5;
    }

    .select-input {
        padding: 0.625rem 1rem;
        border: 1px solid var(--color-border);
        border-radius: var(--radius-md);
        background: #f8fafc;
        color: var(--color-text-main);
        font-size: 0.9rem;
        min-width: 140px;
        cursor: not-allowed;
        opacity: 0.6;
        transition: all 0.2s;
    }

    .path-container {
        width: 100%;
        display: flex;
        flex-direction: column;
        gap: 1rem;
    }

    .path-display {
        font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas,
            monospace;
        background: #f1f5f9;
        padding: 1rem 1.25rem;
        border-radius: var(--radius-md);
        font-size: 0.875rem;
        color: var(--color-primary);
        word-break: break-all;
        border: 1px solid #e2e8f0;
        line-height: 1.6;
        display: block;
    }

    .path-actions {
        display: flex;
        gap: 0.75rem;
        justify-content: flex-end;
    }

    .btn-action {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.625rem 1.25rem;
        background: white;
        border: 1px solid var(--color-border);
        border-radius: var(--radius-md);
        color: var(--color-text-main);
        font-size: 0.875rem;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
    }

    .btn-action:hover {
        background: #f8fafc;
        border-color: #cbd5e1;
        transform: translateY(-1px);
        box-shadow: var(--shadow-sm);
    }

    .btn-action.primary {
        background: var(--color-primary-light);
        border-color: rgba(37, 99, 235, 0.1);
        color: var(--color-primary);
    }

    .btn-action.primary:hover {
        background: #dbeafe;
        border-color: rgba(37, 99, 235, 0.2);
    }
</style>
