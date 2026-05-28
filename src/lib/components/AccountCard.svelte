<script lang="ts">
    import { Copy, Check, Key, ShieldAlert, ShieldCheck } from "lucide-svelte";
    import type { Account } from "$lib/types";
    import { getPlatformIcon } from "$lib/icons/platformIcons";

    let { account, privacyMode = false, onEdit, onDelete, onCopy } = $props<{
        account: Account;
        privacyMode?: boolean;
        onEdit?: (id: string) => void;
        onDelete?: (id: string) => void;
        onCopy?: (text: string, field: string) => void;
    }>();

    let copiedField = $state<string | null>(null);
    let brandIcon = $derived(getPlatformIcon(account.platform));

    function handleCopy(text: string, field: string) {
        if (!text) return;
        navigator.clipboard.writeText(text).then(() => {
            copiedField = field;
            setTimeout(() => (copiedField = null), 2000);
            onCopy?.(text, field);
        });
    }

    function getStrength(pwd: string) {
        if (!pwd) return "none";
        if (pwd.length < 8) return "weak";
        if (pwd.length > 12 && /[A-Z]/.test(pwd) && /[0-9]/.test(pwd))
            return "strong";
        return "medium";
    }

    function maskAccountName(value: string) {
        if (!value) return "未设置";
        const [local, domain] = value.split("@");
        if (domain) {
            const visibleLocal = local.slice(0, Math.min(2, local.length));
            const domainParts = domain.split(".");
            const domainName = domainParts[0] || "";
            const suffix = domainParts.length > 1 ? `.${domainParts.slice(1).join(".")}` : "";
            const visibleDomain = domainName.slice(0, 1);
            return `${visibleLocal}${"*".repeat(Math.max(3, local.length - visibleLocal.length))}@${visibleDomain}***${suffix}`;
        }

        if (value.length <= 2) return "**";
        return `${value.slice(0, 2)}${"*".repeat(Math.max(3, value.length - 4))}${value.slice(-2)}`;
    }

    let strength = $derived(getStrength(account.password || ""));
    let displayUsername = $derived(privacyMode ? maskAccountName(account.username) : account.username);
</script>

<div
    class="card account-card"
    role="button"
    tabindex="0"
    onclick={() => onEdit?.(account.id)}
    onkeydown={(e) => e.key === "Enter" && onEdit?.(account.id)}
>
    <div class="card-header">
        <div class="account-info">
            <h3 class="account-name" title={privacyMode ? "已隐藏账号信息" : account.username}>{displayUsername}</h3>
            <span class="platform-tag">
                {#if brandIcon}
                    <span class="tag-icon" style="color: {brandIcon.color}">{@html brandIcon.svg}</span>
                {/if}
                {account.platform}
            </span>
        </div>
        <button
            class="copy-btn {copiedField === 'password' ? 'success' : ''}"
            onclick={(e) => {
                e.stopPropagation();
                handleCopy(account.password || "", "password");
            }}
            title="复制密码"
        >
            {#if copiedField === "password"}<Check size={14} />{:else}<Copy size={14} />{/if}
        </button>
    </div>

    <div class="card-footer">
        <div class="badges">
            {#if account.two_fa_secret}
                <span class="badge badge-blue"><Key size={11} /> 2FA</span>
            {/if}
            {#if strength === "weak"}
                <span class="badge badge-red"><ShieldAlert size={11} /> 弱密码</span>
            {:else if strength === "strong"}
                <span class="badge badge-green"><ShieldCheck size={11} /> 安全</span>
            {/if}
        </div>
    </div>
</div>

<style>
    .account-card {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        padding: 0.875rem 1rem;
        cursor: pointer;
        transition: transform 0.15s, box-shadow 0.15s;
    }

    .account-card:hover {
        transform: translateY(-1px);
        box-shadow: var(--shadow-md);
    }

    .card-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
    }

    .account-info {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        gap: 0.125rem;
    }

    .account-name {
        font-size: 0.9rem;
        font-weight: 600;
        color: var(--color-text-main);
        margin: 0;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .platform-tag {
        display: inline-flex;
        align-items: center;
        gap: 0.25rem;
        font-size: 0.75rem;
        color: var(--color-text-light);
        font-weight: 400;
    }

    .tag-icon {
        display: inline-flex;
        width: 12px;
        height: 12px;
    }

    .tag-icon :global(svg) {
        width: 12px;
        height: 12px;
    }

    .copy-btn {
        width: 30px;
        height: 30px;
        border-radius: 6px;
        border: 1px solid var(--color-border);
        background: white;
        color: var(--color-text-light);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
        flex-shrink: 0;
    }

    .copy-btn:hover {
        border-color: var(--color-primary);
        color: var(--color-primary);
    }

    .copy-btn.success {
        border-color: var(--color-success);
        color: var(--color-success);
    }

    .card-footer {
        display: flex;
    }

    .badges {
        display: flex;
        gap: 0.375rem;
    }

    .badge {
        display: inline-flex;
        align-items: center;
        gap: 3px;
        padding: 2px 6px;
        border-radius: 4px;
        font-size: 0.65rem;
        font-weight: 600;
    }

    .badge-blue {
        background: var(--color-primary-light);
        color: var(--color-primary);
    }

    .badge-green {
        background: #ecfdf5;
        color: var(--color-success);
    }

    .badge-red {
        background: #fef2f2;
        color: var(--color-danger);
    }
</style>
