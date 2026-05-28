<script lang="ts">
    import { fly, fade } from "svelte/transition";
    import { CheckCircle, XCircle, Info, AlertTriangle } from "lucide-svelte";
    import { getToasts } from "$lib/toast.svelte";

    let toasts = $derived(getToasts());

    const iconMap: Record<string, typeof CheckCircle> = {
        success: CheckCircle,
        error: XCircle,
        info: Info,
        warning: AlertTriangle,
    };
</script>

{#if toasts.length > 0}
    <div class="toast-container">
        {#each toasts as toast (toast.id)}
            {@const Icon = iconMap[toast.type]}
            <div
                class="toast toast-{toast.type}"
                in:fly={{ y: -20, duration: 300 }}
                out:fade={{ duration: 200 }}
            >
                <Icon size={18} />
                <span>{toast.message}</span>
            </div>
        {/each}
    </div>
{/if}

<style>
    .toast-container {
        position: fixed;
        top: 1rem;
        right: 1rem;
        z-index: 9999;
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        pointer-events: none;
    }

    .toast {
        display: flex;
        align-items: center;
        gap: 0.625rem;
        padding: 0.75rem 1rem;
        border-radius: 10px;
        font-size: 0.875rem;
        font-weight: 500;
        background: white;
        box-shadow:
            0 4px 12px rgba(0, 0, 0, 0.08),
            0 1px 3px rgba(0, 0, 0, 0.06);
        border: 1px solid var(--color-border);
        pointer-events: auto;
        max-width: 360px;
        animation: slide-in 0.3s cubic-bezier(0.16, 1, 0.3, 1);
    }

    @keyframes slide-in {
        from {
            opacity: 0;
            transform: translateX(20px) scale(0.96);
        }
        to {
            opacity: 1;
            transform: translateX(0) scale(1);
        }
    }

    .toast-success {
        border-left: 3px solid #10b981;
        color: #065f46;
    }
    .toast-success :global(svg) {
        color: #10b981;
        flex-shrink: 0;
    }

    .toast-error {
        border-left: 3px solid #ef4444;
        color: #991b1b;
    }
    .toast-error :global(svg) {
        color: #ef4444;
        flex-shrink: 0;
    }

    .toast-info {
        border-left: 3px solid #3b82f6;
        color: #1e40af;
    }
    .toast-info :global(svg) {
        color: #3b82f6;
        flex-shrink: 0;
    }

    .toast-warning {
        border-left: 3px solid #f59e0b;
        color: #92400e;
    }
    .toast-warning :global(svg) {
        color: #f59e0b;
        flex-shrink: 0;
    }
</style>
