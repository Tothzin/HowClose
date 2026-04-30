import { writable } from 'svelte/store';

import type { DigitsPayload } from '$lib/types';

export const digitsCache = writable<DigitsPayload | null>(null);
