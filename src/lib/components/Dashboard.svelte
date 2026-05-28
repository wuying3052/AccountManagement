<script lang="ts">
    import { Search, Plus, Clock, SortAsc, Eye, EyeOff } from "lucide-svelte";
    import AccountCard from "./AccountCard.svelte";
    import type { Account } from "$lib/types";

    let {
        accounts = [],
        searchQuery = $bindable(""),
        title = "账号",
        onAddNew,
        onSelectAccount,
        privacyMode = false,
        onTogglePrivacy,
    } = $props<{
        accounts: Account[];
        searchQuery?: string;
        title?: string;
        onAddNew?: () => void;
        onSelectAccount?: (id: string) => void;
        privacyMode?: boolean;
        onTogglePrivacy?: () => void;
    }>();

    let sortOrder = $state<"date" | "name">("date");

    let filteredAccounts = $derived.by(() => {
        let result = accounts;
        if (searchQuery) {
            const lower = searchQuery.toLowerCase();
            result = result.filter(
                (a: Account) =>
                    a.platform.toLowerCase().includes(lower) ||
                    a.username.toLowerCase().includes(lower),
            );
        }
        return [...result].sort((a: Account, b: Account) => {
            if (sortOrder === "name") {
                return a.platform.localeCompare(b.platform);
            }
            return (b.updated_at || 0) - (a.updated_at || 0);
        });
    });
</script>

<div class="dashboard-container">
    <header class="db-header">
        <div class="search-wrapper">
            <Search size={18} class="search-icon" />
            <input
                type="text"
                class="search-input"
                placeholder="搜索当前分类..."
                bind:value={searchQuery}
            />
            <kbd class="search-kbd">Ctrl K</kbd>
        </div>

        <div class="header-actions">
            <div class="sort-toggle">
                <button
                    class="sort-btn {sortOrder === 'date' ? 'active' : ''}"
                    onclick={() => (sortOrder = "date")}
                    title="按时间排序"
                >
                    <Clock size={16} />
                </button>
                <button
                    class="sort-btn {sortOrder === 'name' ? 'active' : ''}"
                    onclick={() => (sortOrder = "name")}
                    title="按名称排序"
                >
                    <SortAsc size={16} />
                </button>
            </div>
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

    <section class="content-area">
        <div class="section-title">
            <h3>{title}</h3>
            <span class="badge-count">{filteredAccounts.length}</span>
        </div>

        <div class="accounts-grid">
            {#each filteredAccounts as account (account.id)}
                <AccountCard
                    {account}
                    {privacyMode}
                    onEdit={() => onSelectAccount?.(account.id)}
                />
            {/each}

            {#if filteredAccounts.length === 0}
                <div class="empty-state">
                    {#if searchQuery}
                        <p class="empty-title">未找到匹配结果</p>
                        <p class="empty-hint">换个关键词试试</p>
                    {:else}
                        <p class="empty-title">还没有账号</p>
                        <p class="empty-hint">点击上方按钮添加你的第一个账号</p>
                    {/if}
                </div>
            {/if}
        </div>
    </section>
</div>

<style>
    .dashboard-container {
        padding: 1.5rem 2rem;
        height: 100vh;
        overflow-y: auto;
        box-sizing: border-box;
        display: flex;
        flex-direction: column;
        gap: 2rem;
    }

    .db-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        gap: 1rem;
    }

    .search-wrapper {
        position: relative;
        width: 320px;
        display: flex;
        align-items: center;
    }

    .search-wrapper :global(.search-icon) {
        position: absolute;
        left: 12px;
        color: var(--color-text-light);
        pointer-events: none;
    }

    .search-input {
        width: 100%;
        padding: 10px 70px 10px 40px;
        background: white;
        border: 1px solid var(--color-border);
        border-radius: var(--radius-md);
        font-size: 0.875rem;
        transition: all 0.2s;
        color: var(--color-text-main);
    }
    .search-input:focus {
        outline: none;
        border-color: var(--color-primary);
        box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.1);
    }
    .search-input::placeholder {
        color: #94a3b8;
    }

    .search-kbd {
        position: absolute;
        right: 10px;
        padding: 2px 6px;
        border-radius: 4px;
        background: #f1f5f9;
        border: 1px solid #e2e8f0;
        font-size: 0.65rem;
        font-family: monospace;
        color: #94a3b8;
        pointer-events: none;
    }

    .header-actions {
        display: flex;
        gap: 0.75rem;
        align-items: center;
    }

    .sort-toggle {
        display: flex;
        background: white;
        border: 1px solid var(--color-border);
        border-radius: var(--radius-md);
        overflow: hidden;
    }

    .sort-btn {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 36px;
        height: 36px;
        border: none;
        background: transparent;
        cursor: pointer;
        color: var(--color-text-light);
        transition: all 0.15s;
    }

    .sort-btn:hover {
        color: var(--color-text-main);
        background: var(--color-bg-main);
    }

    .sort-btn.active {
        color: var(--color-primary);
        background: var(--color-primary-light);
    }

    .privacy-btn {
        width: 38px;
        height: 38px;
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

    .content-area {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 1.25rem;
    }

    .section-title {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }
    .section-title h3 {
        font-size: 1.125rem;
        margin: 0;
        color: var(--color-text-secondary);
        font-weight: 600;
    }
    .badge-count {
        background: var(--color-border);
        color: var(--color-text-secondary);
        padding: 2px 8px;
        border-radius: 10px;
        font-size: 0.75rem;
        font-weight: 600;
    }

    .accounts-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
        gap: 1.5rem;
        padding-bottom: 2rem;
    }

    /* 空状态 */
    .empty-state {
        grid-column: 1 / -1;
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 4rem 2rem;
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
