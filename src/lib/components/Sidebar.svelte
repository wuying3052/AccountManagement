<script lang="ts">
    import {
        Home,
        Settings,
        Plus,
        EllipsisVertical,
        Pencil,
        Trash2,
        Menu,
        LayoutGrid,
    } from "lucide-svelte";
    import { fade } from "svelte/transition";
    import type { Category } from "$lib/types";
    import { getPlatformIcon } from "$lib/icons/platformIcons";
    import { onMount } from "svelte";

    // 属性
    let {
        isCollapsed = false,
        activeCategoryId = "ALL",
        categories = [],
        onSelectCategory,
        onToggleCollapse,
        onAddCategory,
        onDeleteCategory,
        onRenameCategory,
    } = $props<{
        isCollapsed?: boolean;
        activeCategoryId?: string;
        categories?: Category[];
        onSelectCategory?: (id: string) => void;
        onToggleCollapse?: () => void;
        onAddCategory?: (name: string) => void;
        onDeleteCategory?: (id: string) => void;
        onRenameCategory?: (id: string, name: string) => void;
    }>();

    // 本地状态
    let isAdding = $state(false);
    let newCategoryName = $state("");
    let menuOpenId = $state<string | null>(null);
    let editingId = $state<string | null>(null);
    let editName = $state("");

    // 事件处理
    function handleSelect(id: string) {
        onSelectCategory?.(id);
    }

    function handleCollapse() {
        onToggleCollapse?.();
    }

    function startAdd() {
        isAdding = true;
        newCategoryName = "";
    }

    function confirmAdd() {
        if (!isAdding) return;
        isAdding = false;
        if (newCategoryName.trim()) {
            onAddCategory?.(newCategoryName.trim());
        }
    }

    function handleKeydownAdd(e: KeyboardEvent) {
        if (e.key === "Enter") {
            e.preventDefault();
            confirmAdd();
        }
        if (e.key === "Escape") isAdding = false;
    }

    // 重命名逻辑
    function startRename(cat: Category, e: Event) {
        e.stopPropagation();
        editingId = cat.id;
        editName = cat.name;
        menuOpenId = null;
    }

    function confirmRename() {
        if (!editingId) return;
        const id = editingId;
        const name = editName.trim();
        editingId = null;
        if (id && name) {
            onRenameCategory?.(id, name);
        }
    }

    function handleKeydownRename(e: KeyboardEvent) {
        if (e.key === "Enter") {
            e.preventDefault();
            confirmRename();
        }
        if (e.key === "Escape") editingId = null;
    }

    // 静态导航项
    const navItems = [{ id: "HOME", label: "首页", icon: Home }];

    /* 聚焦指令 */
    function focusOnMount(node: HTMLInputElement) {
        node.focus();
    }

    /* 点击外部关闭菜单 */
    onMount(() => {
        function handleClickOutside(e: MouseEvent) {
            if (menuOpenId !== null) {
                const target = e.target as HTMLElement;
                if (!target.closest(".item-actions")) {
                    menuOpenId = null;
                }
            }
        }
        document.addEventListener("click", handleClickOutside);
        return () => document.removeEventListener("click", handleClickOutside);
    });
</script>

<aside class="sidebar {isCollapsed ? 'collapsed' : ''}">
    <!-- 1. 品牌 / Logo -->
    <div class="sidebar-header">
        {#if !isCollapsed}
            <div class="brand" transition:fade={{ duration: 150 }}>
                <div class="logo-icon">
                    <img
                        src="/icons/32x32.png"
                        alt="账号管理"
                        class="w-full h-full object-contain"
                    />
                </div>
                <span class="brand-text">账号管理</span>
            </div>
        {/if}
        <button
            class="collapse-btn"
            onclick={handleCollapse}
            title={isCollapsed ? "展开" : "收起"}
        >
            <Menu size={20} />
        </button>
    </div>

    <div class="sidebar-content">
        <!-- 2. 主导航 -->
        <div class="nav-section">
            <nav>
                {#each navItems as item}
                    <button
                        class="nav-item {activeCategoryId === item.id
                            ? 'active'
                            : ''}"
                        onclick={() => handleSelect(item.id)}
                        title={isCollapsed ? item.label : ""}
                    >
                        <item.icon size={20} />
                        {#if !isCollapsed}
                            <span>{item.label}</span>
                        {/if}
                    </button>
                {/each}

                <!-- 平台列表分隔 -->
                {#if isCollapsed}
                    <div class="collapsed-separator"></div>
                {:else}
                    <div class="platform-header">
                        <LayoutGrid size={16} />
                        <span class="platform-title">平台列表</span>
                        <button
                            class="add-icon-btn"
                            onclick={startAdd}
                            title="添加平台"
                        >
                            <Plus size={14} />
                        </button>
                    </div>
                {/if}

                <!-- 添加输入框 -->
                {#if isAdding && !isCollapsed}
                    <div class="edit-box">
                        <input
                            class="sidebar-input"
                            bind:value={newCategoryName}
                            placeholder="输入名称，回车确认"
                            use:focusOnMount
                            onkeydown={handleKeydownAdd}
                        />
                    </div>
                {/if}

                {#each categories as cat (cat.id)}
                    {@const platformIcon = getPlatformIcon(cat.name)}
                    <div
                        class="nav-item-wrapper {activeCategoryId === cat.id
                            ? 'active'
                            : ''} {menuOpenId === cat.id ? 'menu-open' : ''}"
                    >
                        <button
                            class="nav-item"
                            onclick={() => handleSelect(cat.id)}
                            title={isCollapsed ? cat.name : ""}
                        >
                            {#if isCollapsed}
                                <div
                                    class="nav-icon-circle"
                                    style={platformIcon
                                        ? `background: ${platformIcon.color}15; color: ${platformIcon.color}`
                                        : ""}
                                >
                                    {#if platformIcon}
                                        {@html platformIcon.svg}
                                    {:else}
                                        {cat.name.charAt(0).toUpperCase()}
                                    {/if}
                                </div>
                            {:else}
                                <div
                                    class="nav-icon-placeholder"
                                    style={platformIcon
                                        ? `background: ${platformIcon.color}15; color: ${platformIcon.color}`
                                        : ""}
                                >
                                    {#if platformIcon}
                                        {@html platformIcon.svg}
                                    {:else}
                                        {cat.name.charAt(0).toUpperCase()}
                                    {/if}
                                </div>
                            {/if}
                            {#if !isCollapsed}
                                {#if editingId === cat.id}
                                    <input
                                        class="sidebar-input-rename"
                                        bind:value={editName}
                                        use:focusOnMount
                                        onclick={(e) => e.stopPropagation()}
                                        onkeydown={handleKeydownRename}
                                    />
                                {:else}
                                    <span class="truncate">{cat.name}</span>
                                {/if}
                            {/if}
                        </button>

                        <!-- 更多操作 (仅在悬停/激活且展开时显示) -->
                        {#if !isCollapsed && !editingId}
                            <div class="item-actions">
                                <button
                                    class="action-btn"
                                    onclick={(e) => {
                                        e.stopPropagation();
                                        menuOpenId =
                                            menuOpenId === cat.id
                                                ? null
                                                : cat.id;
                                    }}
                                >
                                    <EllipsisVertical size={14} />
                                </button>

                                {#if menuOpenId === cat.id}
                                    <div
                                        class="dropdown-menu"
                                        role="menu"
                                        tabindex="-1"
                                        onclick={(e) => e.stopPropagation()}
                                        onkeydown={(e) => e.stopPropagation()}
                                    >
                                        <button
                                            class="menu-item"
                                            onclick={(e) => startRename(cat, e)}
                                        >
                                            <Pencil size={12} /> 重命名
                                        </button>
                                        <button
                                            class="menu-item danger"
                                            onclick={() => {
                                                if (onDeleteCategory)
                                                    onDeleteCategory(cat.id);
                                                menuOpenId = null;
                                            }}
                                        >
                                            <Trash2 size={12} /> 删除
                                        </button>
                                    </div>
                                {/if}
                            </div>
                        {/if}
                    </div>
                {/each}
            </nav>
        </div>
    </div>

    <!-- 5. 底部操作 -->
    <div class="sidebar-footer">
        <button
            class="nav-item {activeCategoryId === 'SETTINGS' ? 'active' : ''}"
            title={isCollapsed ? "设置" : ""}
            onclick={() => handleSelect("SETTINGS")}
        >
            <Settings size={20} />
            {#if !isCollapsed}<span>设置</span>{/if}
        </button>
    </div>
</aside>

<style>
    /* 侧边栏容器 */
    .sidebar {
        width: 250px;
        height: 100vh;
        background-color: var(--color-bg-sidebar);
        border-right: 1px solid var(--color-border);
        display: flex;
        flex-direction: column;
        transition: width 0.3s ease;
        flex-shrink: 0;
    }

    .sidebar.collapsed {
        width: 80px;
        align-items: center;
    }

    /* 头部 */
    .sidebar-header {
        height: 64px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 1.5rem;
        border-bottom: 1px solid transparent; /* 可选分隔线 */
    }

    .sidebar.collapsed .sidebar-header {
        justify-content: center;
        padding: 0;
    }

    .brand {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .logo-icon {
        width: 32px;
        height: 32px;
        background: var(--color-primary);
        border-radius: 8px;
        display: flex;
        align-items: center;
        justify-content: center;
        color: white;
    }

    .brand-text {
        font-size: 1.125rem;
        font-weight: 700;
        color: var(--color-text-main);
    }

    .collapse-btn {
        background: transparent;
        border: none;
        color: var(--color-text-light);
        cursor: pointer;
        padding: 4px;
        border-radius: 4px;
    }
    .collapse-btn:hover {
        color: var(--color-primary);
        background: var(--color-primary-light);
    }

    /* 内容区域 */
    .sidebar-content {
        flex: 1;
        overflow-y: auto;
        padding: 1.5rem 0;
        display: flex;
        flex-direction: column;
        gap: 2rem;
    }

    .sidebar.collapsed .sidebar-content {
        padding: 1.5rem 0;
    }

    /* 平台列表标题 */
    .platform-header {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.75rem 1.5rem 0.5rem 1.5rem;
        margin-top: 0.5rem;
        color: var(--color-text-light);
    }

    .platform-title {
        font-size: 0.75rem;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.05em;
        flex: 1;
    }

    .add-icon-btn {
        background: transparent;
        border: none;
        cursor: pointer;
        color: var(--color-text-light);
        padding: 4px;
        border-radius: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.2s;
    }
    .add-icon-btn:hover {
        color: var(--color-primary);
        background-color: var(--color-primary-light);
    }

    /* 导航项 */
    .nav-item,
    .nav-item-wrapper {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 0.625rem 1.5rem;
        color: var(--color-text-secondary);
        font-weight: 500;
        font-size: 0.925rem;
        text-decoration: none;
        border: none;
        background: transparent;
        width: 100%;
        cursor: pointer;
        transition: all 0.2s;
        position: relative;
        box-sizing: border-box;
    }

    .nav-item-wrapper {
        padding: 0; /* Wrapper 通过按钮处理内边距 */
        flex-direction: row;
    }

    .nav-item-wrapper.menu-open {
        z-index: 10;
    }

    .nav-item-wrapper .nav-item {
        flex: 1; /* 按钮占据剩余空间 */
    }

    .sidebar.collapsed .nav-item {
        justify-content: center;
        padding: 0;
        width: 44px;
        height: 44px;
        margin: 4px auto;
        border-radius: 12px;
    }

    .nav-item:hover {
        color: var(--color-primary);
        background-color: var(--color-primary-light);
    }

    /* 收起状态下hover样式 */
    .sidebar.collapsed .nav-item:hover {
        background-color: var(--color-primary-light);
    }

    /* 激活状态 */
    .nav-item.active,
    .nav-item-wrapper.active .nav-item {
        color: var(--color-primary);
        background-color: var(--color-primary-light);
        border-right: 3px solid var(--color-primary);
    }

    /* 收起状态下的激活样式 */
    .sidebar.collapsed .nav-item.active,
    .sidebar.collapsed .nav-item-wrapper.active .nav-item {
        border-right: none;
        background-color: var(--color-primary);
        color: white;
        border-left: none;
        padding-left: 0;
        box-shadow: 0 4px 12px rgba(37, 99, 235, 0.25);
    }

    /* 收起状态下激活的圆形图标高亮 */
    .sidebar.collapsed .nav-item-wrapper.active .nav-item .nav-icon-circle {
        background: transparent;
        color: white;
    }

    /* 图标占位符 */
    .nav-icon-placeholder {
        width: 20px;
        height: 20px;
        background: #e0e7ff;
        color: var(--color-primary);
        border-radius: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 0.75rem;
        font-weight: bold;
        flex-shrink: 0;
        overflow: hidden;
    }

    .nav-icon-placeholder :global(svg) {
        width: 14px;
        height: 14px;
    }

    .nav-icon-circle {
        width: 36px;
        height: 36px;
        background: var(--color-primary-light);
        color: var(--color-primary);
        border-radius: 50%;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 0.875rem;
        font-weight: 700;
        flex-shrink: 0;
        overflow: hidden;
    }

    .nav-icon-circle :global(svg) {
        width: 18px;
        height: 18px;
    }

    /* 收起状态分隔线 */
    .collapsed-separator {
        width: 40px;
        height: 1px;
        background: var(--color-border);
        margin: 0.75rem auto;
    }

    /* 底部 */
    .sidebar-footer {
        padding: 1.5rem 0;
        border-top: 1px solid var(--color-border);
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }

    /* 输入框 */
    .edit-box {
        padding: 0 1rem;
        margin-bottom: 0.5rem;
    }
    .sidebar-input {
        width: 100%;
        padding: 4px 8px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        font-size: 0.875rem;
        box-sizing: border-box;
    }
    .sidebar-input-rename {
        width: 100%;
        padding: 2px 4px;
        border: 1px solid var(--color-border);
        font-size: 0.875rem;
        box-sizing: border-box;
    }

    /* 下拉菜单 */
    .item-actions {
        display: none;
        position: absolute;
        right: 4px;
        top: 50%;
        transform: translateY(-50%);
    }
    .nav-item-wrapper:hover .item-actions,
    .nav-item-wrapper.menu-open .item-actions {
        display: block;
    }
    .action-btn {
        background: transparent;
        border: none;
        cursor: pointer;
        color: var(--color-text-light);
        padding: 4px;
    }
    .action-btn:hover {
        color: var(--color-primary);
    }

    .dropdown-menu {
        position: absolute;
        right: 0;
        top: 100%;
        background: white;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        box-shadow: var(--shadow-md);
        z-index: 10;
        min-width: 100px;
        overflow: hidden;
    }
    .menu-item {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        width: 100%;
        padding: 6px 10px;
        text-align: left;
        border: none;
        background: transparent;
        font-size: 0.8rem;
        cursor: pointer;
    }
    .menu-item:hover {
        background: var(--color-bg-main);
    }
    .menu-item.danger {
        color: var(--color-danger);
    }
    .menu-item.danger:hover {
        background: #fef2f2;
    }
</style>
