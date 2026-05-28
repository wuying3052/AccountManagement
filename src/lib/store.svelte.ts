import { invoke } from '@tauri-apps/api/core';
import type { Account, Category } from './types';

export class AccountStore {
    accounts = $state<Account[]>([]);
    categories = $state<Category[]>([]);
    loading = $state(true);
    error = $state<string | null>(null);

    // 数据存储路径
    dataDir = $state("");

    constructor() {
        this.init().catch(() => {
            // init 方法中已经为 UI 消费端记录了错误。
        });
    }

    async init() {
        this.loading = true;
        try {
            const [accounts, categories, dataDir] = await Promise.all([
                invoke<Account[]>('get_accounts'),
                invoke<Category[]>('get_categories'),
                invoke<string>('get_current_data_dir')
            ]);
            this.accounts = accounts;
            this.categories = categories;
            this.dataDir = dataDir;
            this.error = null;
        } catch (e: any) {
            this.error = "加载数据失败: " + e.toString();
            throw e;
        } finally {
            this.loading = false;
        }
    }



    async addAccount(account: Account) {
        try {
            await invoke('add_account', { account });
            this.accounts = [...this.accounts, account];
            this.error = null;
        } catch (e: any) {
            this.error = "添加账号失败: " + e.toString();
            throw e;
        }
    }

    async updateAccount(account: Account) {
        try {
            await invoke('update_account', { account });
            this.accounts = this.accounts.map((item) =>
                item.id === account.id ? account : item,
            );
            this.error = null;
        } catch (e: any) {
            this.error = "更新账号失败: " + e.toString();
            throw e;
        }
    }

    async deleteAccount(id: string) {
        try {
            await invoke('delete_account', { id });
            this.accounts = this.accounts.filter((account) => account.id !== id);
            this.error = null;
        } catch (e: any) {
            this.error = "删除账号失败: " + e.toString();
            throw e;
        }
    }

    // 分类操作
    async addCategory(category: Category) {
        try {
            await invoke('add_category', { category });
            this.categories = [...this.categories, category];
            this.error = null;
        } catch (e: any) {
            this.error = "添加分类失败: " + e.toString();
            throw e;
        }
    }

    async updateCategory(category: Category) {
        try {
            await invoke('update_category', { category });
            this.categories = this.categories.map((item) =>
                item.id === category.id ? category : item,
            );
            this.error = null;
        } catch (e: any) {
            this.error = "更新分类失败: " + e.toString();
            throw e;
        }
    }

    async deleteCategory(id: string) {
        try {
            await invoke('delete_category', { id });
            this.categories = this.categories.filter((category) => category.id !== id);
            this.error = null;
        } catch (e: any) {
            this.error = "删除分类失败: " + e.toString();
            throw e;
        }
    }

    // 数据存储配置
    async setDataDir(path: string) {
        try {
            const dataDir = await invoke<string>('set_data_dir', { newPath: path });
            this.dataDir = dataDir;
            // 重新加载数据以确保一切正常
            await this.init();
        } catch (e: any) {
            throw new Error("设置数据目录失败: " + e.toString());
        }
    }

    async resetDataDir() {
        try {
            const dataDir = await invoke<string>('reset_data_dir');
            this.dataDir = dataDir;
            await this.init();
        } catch (e: any) {
            throw new Error("重置数据目录失败: " + e.toString());
        }
    }
}

export const accountStore = new AccountStore();
