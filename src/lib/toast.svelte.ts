type ToastType = "success" | "error" | "info" | "warning";

interface Toast {
    id: number;
    message: string;
    type: ToastType;
    duration: number;
}

let toasts = $state<Toast[]>([]);
let nextId = 0;

export function showToast(message: string, type: ToastType = "info", duration = 3000) {
    const id = nextId++;
    toasts.push({ id, message, type, duration });
    setTimeout(() => {
        toasts = toasts.filter((t) => t.id !== id);
    }, duration);
}

export function getToasts() {
    return toasts;
}
