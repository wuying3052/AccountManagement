export interface Category {
    id: string;
    name: string;
}

export interface Account {
    id: string;
    platform: string;
    username: string;
    password?: string;
    email?: string;
    two_fa_secret?: string;
    notes?: string;
    category_id?: string;
    updated_at: number;
    created_at: number;
}
