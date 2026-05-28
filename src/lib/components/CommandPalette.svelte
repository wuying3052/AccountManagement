<script lang="ts">
    import { Search, X, Key, ArrowRight } from "lucide-svelte";
    import { tick } from "svelte";
    import { fade, scale } from "svelte/transition";
    import type { Account } from "$lib/types";
    import { getPlatformIcon } from "$lib/icons/platformIcons";

    let {
        accounts = [],
        isOpen = false,
        onClose,
        onSelectAccount,
        onSelectCategory,
    }: {
        accounts: Account[];
        isOpen: boolean;
        onClose: () => void;
        onSelectAccount: (id: string) => void;
        onSelectCategory?: (id: string, name: string) => void;
    } = $props();

    let query = $state("");
    let inputEl = $state<HTMLInputElement | null>(null);
    let selectedIndex = $state(0);
    let wasOpen = false;

    let results = $derived.by(() => {
        if (!query.trim()) return accounts.slice(0, 8);
        const q = query.toLowerCase();
        return accounts
            .filter(
                (a) =>
                    a.platform.toLowerCase().includes(q) ||
                    a.username.toLowerCase().includes(q) ||
                    (a.email && a.email.toLowerCase().includes(q)) ||
                    (a.notes && a.notes.toLowerCase().includes(q)),
            )
            .slice(0, 8);
    });

    $effect(() => {
        if (isOpen && !wasOpen) {
            query = "";
            selectedIndex = 0;
            tick().then(() => inputEl?.focus());
        }
        wasOpen = isOpen;
    });

    $effect(() => {
        const maxIndex = Math.max(0, results.length - 1);
        if (selectedIndex > maxIndex) selectedIndex = maxIndex;
    });

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === "Escape") {
            onClose();
        } else if (e.key === "ArrowDown") {
            e.preventDefault();
            selectedIndex = Math.min(selectedIndex + 1, results.length - 1);
        } else if (e.key === "ArrowUp") {
            e.preventDefault();
            selectedIndex = Math.max(selectedIndex - 1, 0);
        } else if (e.key === "Enter" && results[selectedIndex]) {
            onSelectAccount(results[selectedIndex].id);
            onClose();
        }
    }
</script>

{#if isOpen}
    <div
        class="overlay"
        transition:fade={{ duration: 150 }}
        onclick={onClose}
        onkeydown={(e) => e.key === "Escape" && onClose()}
        role="presentation"
        tabindex="-1"
    >
        <div
            class="palette"
            transition:scale={{ start: 0.97, duration: 200 }}
            onclick={(e) => e.stopPropagation()}
            onkeydown={handleKeydown}
            role="dialog"
            aria-modal="true"
            tabindex="-1"
        >
            <div class="search-bar">
                <Search size={20} class="search-icon" />
                <input
                    bind:this={inputEl}
                    bind:value={query}
                    placeholder="搜索账号、平台、邮箱..."
                    class="search-input"
                    onkeydown={handleKeydown}
                />
                <kbd class="kbd">ESC</kbd>
            </div>

            <div class="results">
                {#if results.length === 0}
                    <div class="empty">
                        <span>未找到匹配结果</span>
                    </div>
                {:else}
                    {#each results as account, i (account.id)}
                        {@const icon = getPlatformIcon(account.platform)}
                        <button
                            class="result-item {i === selectedIndex
                                ? 'selected'
                                : ''}"
                            onclick={() => {
                                onSelectAccount(account.id);
                                onClose();
                            }}
                            onmouseenter={() => (selectedIndex = i)}
                        >
                            <div
                                class="result-icon"
                                style={icon
                                    ? `background: ${icon.color}12; color: ${icon.color}`
                                    : ""}
                            >
                                {#if icon}
                                    {@html icon.svg}
                                {:else}
                                    {account.platform.charAt(0).toUpperCase()}
                                {/if}
                            </div>
                            <div class="result-info">
                                <span class="result-platform"
                                    >{account.platform}</span
                                >
                                <span class="result-username"
                                    >{account.username}</span
                                >
                            </div>
                            <div class="result-meta">
                                {#if account.two_fa_secret}
                                    <Key size={14} class="icon-2fa" />
                                {/if}
                                <ArrowRight size={14} class="icon-arrow" />
                            </div>
                        </button>
                    {/each}
                {/if}
            </div>

            <div class="footer">
                <span class="footer-hint"
                    ><kbd>↑↓</kbd> 导航 <kbd>Enter</kbd> 打开 <kbd>Esc</kbd> 关闭</span
                >
                <span class="footer-count">{results.length} 个结果</span>
            </div>
        </div>
    </div>
{/if}

<style>
    .overlay {
        position: fixed;
        inset: 0;
        background: rgba(15, 23, 42, 0.3);
        backdrop-filter: blur(6px);
        z-index: 1000;
        display: flex;
        align-items: flex-start;
        justify-content: center;
        padding-top: 15vh;
    }

    .palette {
        width: 560px;
        max-width: 90vw;
        background: white;
        border-radius: 16px;
        box-shadow:
            0 24px 48px -12px rgba(0, 0, 0, 0.18),
            0 0 0 1px rgba(0, 0, 0, 0.05);
        overflow: hidden;
        display: flex;
        flex-direction: column;
    }

    .search-bar {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem 1.25rem;
        border-bottom: 1px solid #f1f5f9;
    }

    .search-bar :global(.search-icon) {
        color: #94a3b8;
        flex-shrink: 0;
    }

    .search-input {
        flex: 1;
        border: none;
        outline: none;
        font-size: 1rem;
        color: #1e293b;
        background: transparent;
    }

    .search-input::placeholder {
        color: #94a3b8;
    }

    .kbd {
        padding: 2px 6px;
        border-radius: 4px;
        background: #f1f5f9;
        border: 1px solid #e2e8f0;
        font-size: 0.7rem;
        font-family: monospace;
        color: #64748b;
        flex-shrink: 0;
    }

    .results {
        max-height: 360px;
        overflow-y: auto;
        padding: 0.5rem;
    }

    .empty {
        padding: 2rem;
        text-align: center;
        color: #94a3b8;
        font-size: 0.875rem;
    }

    .result-item {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 0.625rem 0.75rem;
        border-radius: 10px;
        border: none;
        background: transparent;
        width: 100%;
        cursor: pointer;
        transition: background 0.1s;
        text-align: left;
    }

    .result-item:hover,
    .result-item.selected {
        background: #f8fafc;
    }

    .result-item.selected {
        background: #eff6ff;
    }

    .result-icon {
        width: 36px;
        height: 36px;
        border-radius: 8px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: #f1f5f9;
        color: #3b82f6;
        font-size: 0.875rem;
        font-weight: 700;
        flex-shrink: 0;
        overflow: hidden;
    }

    .result-icon :global(svg) {
        width: 20px;
        height: 20px;
    }

    .result-info {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        gap: 1px;
    }

    .result-platform {
        font-size: 0.875rem;
        font-weight: 600;
        color: #1e293b;
    }

    .result-username {
        font-size: 0.8rem;
        color: #64748b;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .result-meta {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        color: #94a3b8;
        flex-shrink: 0;
    }

    .result-meta :global(.icon-2fa) {
        color: #3b82f6;
    }

    .result-meta :global(.icon-arrow) {
        opacity: 0;
        transition: opacity 0.15s;
    }

    .result-item.selected .result-meta :global(.icon-arrow),
    .result-item:hover .result-meta :global(.icon-arrow) {
        opacity: 1;
    }

    .footer {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0.625rem 1.25rem;
        border-top: 1px solid #f1f5f9;
        background: #fafbfc;
    }

    .footer-hint {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.75rem;
        color: #94a3b8;
    }

    .footer-hint kbd {
        padding: 1px 4px;
        border-radius: 3px;
        background: #e2e8f0;
        border: 1px solid #d1d5db;
        font-size: 0.65rem;
        font-family: monospace;
        color: #64748b;
    }

    .footer-count {
        font-size: 0.75rem;
        color: #94a3b8;
    }
</style>
