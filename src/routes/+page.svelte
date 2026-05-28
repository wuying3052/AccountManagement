<script lang="ts">
  import { accountStore } from "$lib/store.svelte";
  import type { Account, Category } from "$lib/types";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import Overview from "$lib/components/Overview.svelte";
  import Dashboard from "$lib/components/Dashboard.svelte";
  import Settings from "$lib/components/Settings.svelte";
  import AccountDetail from "$lib/components/AccountDetail.svelte";
  import CommandPalette from "$lib/components/CommandPalette.svelte";
  import Toast from "$lib/components/Toast.svelte";
  import { showToast } from "$lib/toast.svelte";
  import { ask } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";

  let isSidebarCollapsed = $state(false);
  let activeCategoryId = $state("HOME");
  let searchQuery = $state("");
  let selectedAccountId = $state<string | null>(null);
  let isDetailOpen = $state(false);
  let isCommandPaletteOpen = $state(false);
  let privacyMode = $state(false);

  let accounts = $derived(accountStore.accounts);
  let categories = $derived(accountStore.categories);

  let filteredAccounts = $derived.by(() => {
    if (activeCategoryId === "HOME") return [];
    const cat = categories.find((c) => c.id === activeCategoryId);
    if (cat) {
      return accounts.filter(
        (a) => a.platform === cat.name || a.category_id === cat.id,
      );
    }
    return accounts;
  });

  let selectedAccount = $derived.by(() => {
    if (!selectedAccountId) return null;
    if (selectedAccountId === "NEW") {
      const now = Date.now();
      const cat = categories.find((c) => c.id === activeCategoryId);
      return {
        id: crypto.randomUUID(),
        platform: cat?.name || "",
        username: "",
        password: "",
        email: "",
        two_fa_secret: "",
        notes: "",
        category_id: cat?.id || undefined,
        updated_at: now,
        created_at: now,
      } as Account;
    }
    return accounts.find((a) => a.id === selectedAccountId) || null;
  });

  let dashboardTitle = $derived.by(() => {
    const category = categories.find((c) => c.id === activeCategoryId);
    return category ? `${category.name} 账号` : "全部账号";
  });

  onMount(() => {
    function handleGlobalKeydown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault();
        isCommandPaletteOpen = !isCommandPaletteOpen;
      }
      if (e.key === "Escape" && isCommandPaletteOpen) {
        isCommandPaletteOpen = false;
      }
    }
    window.addEventListener("keydown", handleGlobalKeydown);
    return () => window.removeEventListener("keydown", handleGlobalKeydown);
  });

  async function handleSaveAccount(updatedAccount: Account) {
    try {
      if (selectedAccountId === "NEW") {
        // 查找或创建分类
        let category = categories.find(
          (c) => c.name.toLowerCase() === updatedAccount.platform.trim().toLowerCase(),
        );
        if (!category && updatedAccount.platform) {
          category = { id: crypto.randomUUID(), name: updatedAccount.platform.trim() };
          await accountStore.addCategory(category);
        }
        // 关联 category_id
        if (category) {
          updatedAccount.category_id = category.id;
        }
        await accountStore.addAccount(updatedAccount);
        showToast("账号已添加", "success");
      } else {
        await accountStore.updateAccount(updatedAccount);
        showToast("账号已更新", "success");
      }
      isDetailOpen = false;
      selectedAccountId = null;
    } catch (e: any) {
      showToast(e?.message || e?.toString() || "保存账号失败", "error");
    }
  }

  async function handleDeleteAccount(id: string) {
    const confirmed = await ask("确定要删除此账号吗？此操作不可撤销。", {
      title: "确认删除",
      kind: "warning",
    });
    if (confirmed) {
      try {
        await accountStore.deleteAccount(id);
        isDetailOpen = false;
        selectedAccountId = null;
        showToast("账号已删除", "info");
      } catch (e: any) {
        showToast(e?.message || e?.toString() || "删除账号失败", "error");
      }
    }
  }

  async function handleAddCategory(name: string) {
    if (!name) return;
    if (categories.some((c) => c.name === name)) {
      showToast("平台已存在", "warning");
      return;
    }
    try {
      await accountStore.addCategory({ id: crypto.randomUUID(), name });
      showToast(`已添加「${name}」`, "success");
    } catch (e: any) {
      showToast(e?.message || e?.toString() || "添加分类失败", "error");
    }
  }

  async function handleDeleteCategory(id: string) {
    const cat = categories.find((c) => c.id === id);
    if (!cat) return;
    const relatedAccounts = accounts.filter(
      (a) => a.category_id === id || a.platform === cat.name,
    );
    if (relatedAccounts.length > 0) {
      showToast(`该分类下还有 ${relatedAccounts.length} 个账号，请先移除`, "warning");
      return;
    }
    const confirmed = await ask("确定要删除此平台分类吗？", {
      title: "确认删除",
      kind: "warning",
    });
    if (confirmed) {
      try {
        await accountStore.deleteCategory(id);
        if (activeCategoryId === id) activeCategoryId = "HOME";
        showToast("分类已删除", "info");
      } catch (e: any) {
        showToast(e?.message || e?.toString() || "删除分类失败", "error");
      }
    }
  }

  async function handleRenameCategory(id: string, name: string) {
    const cat = categories.find((c) => c.id === id);
    if (cat) {
      try {
        await accountStore.updateCategory({ ...cat, name });
        showToast("分类已重命名", "success");
      } catch (e: any) {
        showToast(e?.message || e?.toString() || "重命名分类失败", "error");
      }
    }
  }

  function openNewAccount() {
    selectedAccountId = "NEW";
    isDetailOpen = true;
  }

  function openAccountDetail(id: string) {
    selectedAccountId = id;
    isDetailOpen = true;
  }
</script>

<div class="app-layout">
  <Sidebar
    isCollapsed={isSidebarCollapsed}
    {activeCategoryId}
    {categories}
    onSelectCategory={(id) => (activeCategoryId = id)}
    onToggleCollapse={() => (isSidebarCollapsed = !isSidebarCollapsed)}
    onAddCategory={handleAddCategory}
    onDeleteCategory={handleDeleteCategory}
    onRenameCategory={handleRenameCategory}
  />

  <main class="main-content">
    {#if activeCategoryId === "HOME"}
      <div class="page-container">
        <Overview
          {accounts}
          {categories}
          onSelectPlatform={(id) => (activeCategoryId = id)}
          onSelectAccount={openAccountDetail}
          onAddNew={openNewAccount}
          {privacyMode}
          onTogglePrivacy={() => (privacyMode = !privacyMode)}
        />
      </div>
    {:else if activeCategoryId === "SETTINGS"}
      <div class="page-container" style="overflow-y: auto;">
        <Settings />
      </div>
    {:else}
      <div class="page-container">
        <Dashboard
          accounts={filteredAccounts}
          {searchQuery}
          title={dashboardTitle}
          onAddNew={openNewAccount}
          onSelectAccount={openAccountDetail}
          {privacyMode}
          onTogglePrivacy={() => (privacyMode = !privacyMode)}
        />
      </div>
    {/if}
  </main>

  <AccountDetail
    account={selectedAccount}
    isOpen={isDetailOpen}
    onClose={() => (isDetailOpen = false)}
    onSave={handleSaveAccount}
    onDelete={handleDeleteAccount}
  />

  <CommandPalette
    {accounts}
    isOpen={isCommandPaletteOpen}
    onClose={() => (isCommandPaletteOpen = false)}
    onSelectAccount={(id) => {
      openAccountDetail(id);
      isCommandPaletteOpen = false;
    }}
  />

  <Toast />
</div>

<style>
  .app-layout {
    display: flex;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background-color: var(--color-bg-main);
  }

  .main-content {
    flex: 1;
    overflow: hidden;
    position: relative;
  }

  .page-container {
    width: 100%;
    height: 100%;
  }
</style>
