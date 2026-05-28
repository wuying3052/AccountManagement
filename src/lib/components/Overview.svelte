<script lang="ts">
    import { Eye, EyeOff, Plus } from "lucide-svelte";
    import AccountCard from "./AccountCard.svelte";
    import type { Account, Category } from "$lib/types";
    import { getPlatformIcon } from "$lib/icons/platformIcons";

    let {
        accounts = [],
        categories = [],
        onSelectPlatform,
        onSelectAccount,
        onAddNew,
        privacyMode = false,
        onTogglePrivacy,
    }: {
        accounts: Account[];
        categories: Category[];
        onSelectPlatform?: (id: string) => void;
        onSelectAccount?: (id: string) => void;
        onAddNew?: () => void;
        privacyMode?: boolean;
        onTogglePrivacy?: () => void;
    } = $props();

    let grouped = $derived.by(() => {
        const map = new Map<string, Account[]>();
        for (const a of accounts) {
            const key = a.platform || "未分类";
            if (!map.has(key)) map.set(key, []);
            map.get(key)!.push(a);
        }
        // 每组内按更新时间排序，组按账号数量排序
        const result = [...map.entries()].map(([platform, items]) => ({
            platform,
            icon: getPlatformIcon(platform),
            accounts: items.sort((a, b) => (b.updated_at || 0) - (a.updated_at || 0)),
        }));
        return result.sort((a, b) => b.accounts.length - a.accounts.length);
    });
</script>

<div class="overview-container">
    <header class="overview-header">
        <div>
            <h1 class="overview-title">全部账号</h1>
            <p class="overview-subtitle">{accounts.length} 个账号，{grouped.length} 个平台</p>
        </div>
        <div class="overview-actions">
            <button
                class="privacy-btn {privacyMode ? 'active' : ''}"
                onclick={onTogglePrivacy}
                title={privacyMode ? "显示账号信息" : "隐藏账号信息"}
                aria-label={privacyMode ? "显示账号信息" : "隐藏账号信息"}
            >
                {#if privacyMode}<EyeOff size={18} />{:else}<Eye size={18} />{/if}
            </button>
            <button class="btn btn-primary" onclick={onAddNew}>
                <Plus size={18} />
                <span>添加账号</span>
            </button>
        </div>
    </header>

    {#if grouped.length === 0}
        <div class="empty-state">
            <p class="empty-title">还没有账号</p>
            <p class="empty-hint">点击上方按钮添加你的第一个账号</p>
        </div>
    {:else}
        <div class="groups">
            {#each grouped as group (group.platform)}
                <section class="group">
                    <div class="group-header">
                        <div
                            class="group-icon"
                            style={group.icon
                                ? `background: ${group.icon.color}12; color: ${group.icon.color}`
                                : ""}
                        >
                            {#if group.icon}
                                {@html group.icon.svg}
                            {:else}
                                {group.platform.charAt(0).toUpperCase()}
                            {/if}
                        </div>
                        <h2 class="group-name">{group.platform}</h2>
                        <span class="group-count">{group.accounts.length}</span>
                    </div>
                    <div class="group-grid">
                        {#each group.accounts as account (account.id)}
                            <AccountCard
                                {account}
                                {privacyMode}
                                onEdit={() => onSelectAccount?.(account.id)}
                            />
                        {/each}
                    </div>
                </section>
            {/each}
        </div>
    {/if}
</div>

<style>
    .overview-container {
        padding: 1.5rem 2rem;
        height: 100vh;
        overflow-y: auto;
        box-sizing: border-box;
        display: flex;
        flex-direction: column;
        gap: 1.5rem;
    }

    .overview-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    .overview-actions {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .privacy-btn {
        width: 40px;
        height: 40px;
        border-radius: var(--radius-md);
        border: 1px solid var(--color-border);
        background: white;
        color: var(--color-text-light);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
    }

    .privacy-btn:hover,
    .privacy-btn.active {
        color: var(--color-primary);
        background: var(--color-primary-light);
        border-color: rgba(37, 99, 235, 0.15);
    }

    .overview-title {
        font-size: 1.5rem;
        font-weight: 700;
        color: var(--color-text-main);
        margin: 0;
        letter-spacing: -0.025em;
    }

    .overview-subtitle {
        font-size: 0.875rem;
        color: var(--color-text-light);
        margin: 0.25rem 0 0 0;
    }

    .groups {
        display: flex;
        flex-direction: column;
        gap: 2rem;
        padding-bottom: 2rem;
    }

    .group {
        display: flex;
        flex-direction: column;
        gap: 0.75rem;
    }

    .group-header {
        display: flex;
        align-items: center;
        gap: 0.625rem;
    }

    .group-icon {
        width: 28px;
        height: 28px;
        border-radius: 7px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: #e0e7ff;
        color: var(--color-primary);
        font-size: 0.8rem;
        font-weight: 700;
        overflow: hidden;
        flex-shrink: 0;
    }

    .group-icon :global(svg) {
        width: 16px;
        height: 16px;
    }

    .group-name {
        font-size: 1rem;
        font-weight: 600;
        color: var(--color-text-main);
        margin: 0;
    }

    .group-count {
        font-size: 0.75rem;
        font-weight: 600;
        color: var(--color-text-light);
        background: var(--color-bg-main);
        padding: 1px 6px;
        border-radius: 6px;
    }

    .group-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
        gap: 1rem;
    }

    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 5rem 2rem;
        gap: 0.25rem;
    }

    .empty-title {
        font-size: 1rem;
        font-weight: 600;
        color: var(--color-text-secondary);
        margin: 0;
    }

    .empty-hint {
        font-size: 0.875rem;
        color: var(--color-text-light);
        margin: 0;
    }
</style>
