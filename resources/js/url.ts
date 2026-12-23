import { usePage } from '@inertiajs/react';

/** The path every URL of the planner starts with: Home Assistant's ingress path behind its ingress, else `''`. */
export function useBasePath(): string {
    return usePage<{ base_path: string }>().props.base_path;
}
