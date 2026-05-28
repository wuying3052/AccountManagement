<script lang="ts">
  import {
    X,
    Copy,
    Check,
    Eye,
    EyeOff,
    Trash2,
    Pencil,
    Save,
    Clock,
    Key,
    Mail,
    User,
    Lock,
    FileText,
  } from 'lucide-svelte';
  import { fade, scale } from 'svelte/transition';
  import * as OTPAuth from 'otpauth';
  import { onDestroy } from 'svelte';
  import type { Account } from '$lib/types';
  import { getPlatformIcon } from '$lib/icons/platformIcons';

  let {
    account,
    isOpen = false,
    onClose,
    onSave,
    onDelete,
  } = $props<{
    account: Account | null;
    isOpen: boolean;
    onClose: () => void;
    onSave: (updatedAccount: Account) => void;
    onDelete: (id: string) => void;
  }>();

  let isEditing = $state(false);
  let formData = $state<Partial<Account>>({});
  let brandIcon = $derived(account ? getPlatformIcon(account.platform) : null);

  // 2FA
  let totpToken = $state('------');
  let totpTimeLeft = $state(30);
  let totpTimer: ReturnType<typeof setInterval> | null = null;

  $effect(() => {
    if (isOpen && account) {
      // 新账号自动进入编辑模式
      isEditing = !account.username;
      formData = { ...account };
      startTotp();
    } else {
      stopTotp();
    }
  });

  function startTotp() {
    stopTotp();
    if (!account?.two_fa_secret) {
      totpToken = '未设置';
      totpTimeLeft = 30;
      return;
    }
    const update = () => {
      try {
        const secret = account?.two_fa_secret?.replace(/\s/g, '') || '';
        if (!secret) return;
        const totp = new OTPAuth.TOTP({
          algorithm: 'SHA1',
          digits: 6,
          period: 30,
          secret: secret,
        });
        totpToken = totp.generate();
        totpTimeLeft = 30 - (Math.floor(Date.now() / 1000) % 30);
      } catch {
        totpToken = 'Error';
      }
    };
    update();
    totpTimer = setInterval(update, 1000);
  }

  function stopTotp() {
    if (totpTimer) {
      clearInterval(totpTimer);
      totpTimer = null;
    }
  }

  onDestroy(() => stopTotp());

  // 复制
  let copiedField = $state<string | null>(null);
  function handleCopy(text: string, field: string) {
    if (!text) return;
    navigator.clipboard.writeText(text).then(() => {
      copiedField = field;
      setTimeout(() => (copiedField = null), 2000);
    });
  }

  // 保存
  function handleSave() {
    if (account && formData.username) {
      const saved = {
        ...account,
        ...(formData as Account),
        updated_at: Date.now(),
      };
      if (saved.two_fa_secret) {
        saved.two_fa_secret = saved.two_fa_secret.replace(/\s/g, '');
      }
      onSave(saved);
      isEditing = false;
    }
  }

  let showPassword = $state(false);
</script>

{#if isOpen && account}
  <div
    class="modal-overlay"
    transition:fade={{ duration: 200 }}
    onclick={onClose}
    onkeydown={(e) => e.key === 'Escape' && onClose()}
    role="presentation"
    tabindex="-1"
  >
    <div
      class="modal"
      transition:scale={{ start: 0.96, duration: 200 }}
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
      role="dialog"
      aria-modal="true"
      tabindex="-1"
    >
      <!-- 头部 -->
      <header class="modal-header">
        <div class="header-left">
          <div
            class="header-icon"
            style={brandIcon
              ? `background: ${brandIcon.color}12; color: ${brandIcon.color}`
              : ''}
          >
            {#if brandIcon}
              {@html brandIcon.svg}
            {:else}
              {account.platform.charAt(0).toUpperCase()}
            {/if}
          </div>
          <div class="header-info">
            <h2 class="header-title">{account.platform}</h2>
          </div>
        </div>
        <div class="header-actions">
          {#if isEditing}
            <button
              class="btn btn-secondary btn-sm"
              onclick={() => (isEditing = false)}>取消</button
            >
            <button class="btn btn-primary btn-sm" onclick={handleSave}>
              <Save size={14} /> 保存
            </button>
          {:else}
            <button
              class="icon-btn"
              onclick={() => (isEditing = true)}
              title="编辑"
            >
              <Pencil size={18} />
            </button>
            <button
              class="icon-btn danger"
              onclick={() => onDelete(account.id)}
              title="删除"
            >
              <Trash2 size={18} />
            </button>
          {/if}
          <button class="icon-btn" onclick={onClose} title="关闭">
            <X size={18} />
          </button>
        </div>
      </header>

      <!-- 内容 -->
      <div class="modal-body">
        <!-- 账号 -->
        <div class="field">
          <div class="field-label"><User size={14} /> 账号</div>
          {#if isEditing}
            <input class="input" bind:value={formData.username} />
          {:else}
            <div class="field-value">
              <span>{account.username}</span>
              <button
                class="copy-btn {copiedField === 'username' ? 'copied' : ''}"
                onclick={() => handleCopy(account.username, 'username')}
              >
                {#if copiedField === 'username'}<Check size={14} />{:else}<Copy
                    size={14}
                  />{/if}
              </button>
            </div>
          {/if}
        </div>

        <!-- 密码 -->
        <div class="field">
          <div class="field-label"><Lock size={14} /> 密码</div>
          {#if isEditing}
            <div class="input-with-eye">
              <input
                class="input"
                type={showPassword ? 'text' : 'password'}
                bind:value={formData.password}
              />
              <button
                class="eye-btn"
                onclick={() => (showPassword = !showPassword)}
              >
                {#if showPassword}<EyeOff size={16} />{:else}<Eye
                    size={16}
                  />{/if}
              </button>
            </div>
          {:else}
            <div class="field-value">
              <span class="password-mask">••••••••••</span>
              <button
                class="copy-btn {copiedField === 'password' ? 'copied' : ''}"
                onclick={() => handleCopy(account.password || '', 'password')}
              >
                {#if copiedField === 'password'}<Check size={14} />{:else}<Copy
                    size={14}
                  />{/if}
              </button>
            </div>
          {/if}
        </div>

        <!-- 邮箱 -->
        <div class="field">
          <div class="field-label"><Mail size={14} /> 辅助邮箱</div>
          {#if isEditing}
            <input
              class="input"
              bind:value={formData.email}
              placeholder="可选"
            />
          {:else}
            <div class="field-value">
              <span class="muted">{account.email || '未设置'}</span>
              {#if account.email}
                <button
                  class="copy-btn {copiedField === 'email' ? 'copied' : ''}"
                  onclick={() => handleCopy(account.email || '', 'email')}
                >
                  {#if copiedField === 'email'}<Check size={14} />{:else}<Copy
                      size={14}
                    />{/if}
                </button>
              {/if}
            </div>
          {/if}
        </div>

        <!-- 2FA -->
        <div class="field">
          <div class="field-label"><Key size={14} /> 两步验证</div>
          {#if isEditing}
            <input
              class="input"
              bind:value={formData.two_fa_secret}
              placeholder="Base32 密钥"
            />
          {:else if account.two_fa_secret}
            <div class="totp-row">
              <div class="totp-code">{totpToken}</div>
              <div class="totp-meta">
                <div class="totp-timer">
                  <Clock size={12} />
                  <span>{totpTimeLeft}s</span>
                  <div class="totp-bar">
                    <div
                      class="totp-bar-fill"
                      style="width: {(totpTimeLeft / 30) * 100}%"
                    ></div>
                  </div>
                </div>
                <button
                  class="copy-btn {copiedField === 'totp' ? 'copied' : ''}"
                  onclick={() => handleCopy(totpToken, 'totp')}
                >
                  {#if copiedField === 'totp'}<Check size={14} />{:else}<Copy
                      size={14}
                    />{/if}
                </button>
              </div>
            </div>
          {:else}
            <div class="field-value">
              <span class="muted">未设置</span>
            </div>
          {/if}
        </div>

        <!-- 备注 -->
        <div class="field">
          <div class="field-label"><FileText size={14} /> 备注</div>
          {#if isEditing}
            <textarea
              class="textarea"
              bind:value={formData.notes}
              rows="2"
              placeholder="可选"
            ></textarea>
          {:else}
            <div class="field-value">
              <span class="muted">{account.notes || '无'}</span>
            </div>
          {/if}
        </div>

        <!-- 时间信息 -->
        <div class="meta-row">
          <span
            ><Clock size={12} /> 创建: {new Date(
              account.created_at || account.updated_at,
            ).toLocaleDateString()}</span
          >
          <span>更新: {new Date(account.updated_at).toLocaleDateString()}</span>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.35);
    backdrop-filter: blur(6px);
    z-index: 100;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2rem;
  }

  .modal {
    background: white;
    width: 520px;
    max-width: 100%;
    height: 560px;
    max-height: 85vh;
    border-radius: 16px;
    box-shadow:
      0 24px 48px -12px rgba(0, 0, 0, 0.15),
      0 0 0 1px rgba(0, 0, 0, 0.04);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: modal-in 0.25s cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes modal-in {
    from {
      opacity: 0;
      transform: scale(0.96) translateY(8px);
    }
    to {
      opacity: 1;
      transform: scale(1) translateY(0);
    }
  }

  /* Header */
  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1.25rem 1.5rem;
    border-bottom: 1px solid #f1f5f9;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .header-icon {
    width: 40px;
    height: 40px;
    border-radius: 10px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #f1f5f9;
    color: var(--color-primary);
    font-size: 1.1rem;
    font-weight: 700;
    overflow: hidden;
    flex-shrink: 0;
  }

  .header-icon :global(svg) {
    width: 22px;
    height: 22px;
  }

  .header-info {
    display: flex;
    flex-direction: column;
  }

  .header-title {
    font-size: 1.1rem;
    font-weight: 700;
    color: #1e293b;
    margin: 0;
    line-height: 1.2;
  }

  .header-actions {
    display: flex;
    gap: 0.375rem;
    align-items: center;
  }

  .icon-btn {
    width: 36px;
    height: 36px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: #64748b;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.15s;
  }

  .icon-btn:hover {
    background: #f1f5f9;
    color: #1e293b;
  }

  .icon-btn.danger:hover {
    background: #fef2f2;
    color: #ef4444;
  }

  /* Body */
  .modal-body {
    padding: 1.25rem 1.5rem;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    flex: 1;
    min-height: 0;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }

  .field-label {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: #94a3b8;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .field-label :global(svg) {
    color: #cbd5e1;
  }

  .field-value {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem 0.75rem;
    background: #f8fafc;
    border: 1px solid #f1f5f9;
    border-radius: 8px;
    font-size: 0.9rem;
    color: #1e293b;
    transition: border-color 0.15s;
  }

  .field-value:hover {
    border-color: #e2e8f0;
  }

  .password-mask {
    letter-spacing: 0.25em;
    color: #94a3b8;
  }

  .muted {
    color: #94a3b8;
  }

  .copy-btn {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    border: 1px solid #e2e8f0;
    background: white;
    color: #94a3b8;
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

  .copy-btn.copied {
    border-color: #10b981;
    color: #10b981;
    background: #ecfdf5;
  }

  .input-with-eye {
    position: relative;
  }

  .input-with-eye .input {
    padding-right: 2.5rem;
  }

  .eye-btn {
    position: absolute;
    right: 8px;
    top: 50%;
    transform: translateY(-50%);
    background: transparent;
    border: none;
    cursor: pointer;
    color: #94a3b8;
    padding: 4px;
    border-radius: 4px;
    transition: color 0.15s;
  }

  .eye-btn:hover {
    color: var(--color-primary);
  }

  /* TOTP */
  .totp-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem;
    background: linear-gradient(135deg, #eff6ff 0%, #f0f9ff 100%);
    border: 1px solid #dbeafe;
    border-radius: 10px;
  }

  .totp-code {
    font-size: 1.5rem;
    font-family: 'JetBrains Mono', 'SF Mono', monospace;
    font-weight: 700;
    color: var(--color-primary);
    letter-spacing: 0.12em;
  }

  .totp-meta {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .totp-timer {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.8rem;
    color: #60a5fa;
    font-weight: 600;
  }

  .totp-bar {
    width: 40px;
    height: 4px;
    background: #dbeafe;
    border-radius: 2px;
    overflow: hidden;
  }

  .totp-bar-fill {
    height: 100%;
    background: var(--color-primary);
    border-radius: 2px;
    transition: width 1s linear;
  }

  .textarea {
    resize: none;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    font-size: 0.9rem;
    font-family: inherit;
    line-height: 1.5;
    background: #f8fafc;
    transition: all 0.15s;
    color: #1e293b;
  }

  .textarea:focus {
    outline: none;
    border-color: var(--color-primary);
    background: white;
    box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.08);
  }

  .meta-row {
    display: flex;
    gap: 1.5rem;
    padding-top: 0.75rem;
    border-top: 1px solid #f1f5f9;
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .meta-row span {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  .btn {
    height: 32px;
    padding: 0 0.75rem;
    border-radius: 7px;
    font-weight: 600;
    font-size: 0.8rem;
    display: flex;
    align-items: center;
    gap: 5px;
    transition: all 0.15s;
    cursor: pointer;
    border: none;
    white-space: nowrap;
  }

  .btn-primary {
    background: var(--color-primary);
    color: white;
  }

  .btn-primary:hover {
    background: #2563eb;
  }

  .btn-secondary {
    background: white;
    color: #475569;
    border: 1px solid #e2e8f0;
  }

  .btn-secondary:hover {
    background: #f8fafc;
  }
</style>
