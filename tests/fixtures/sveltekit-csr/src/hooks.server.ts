import {createHandle,getPagePayload} from '@antepodeum/linguini-sveltekit/server';
import {web} from '$lib/web.js';
export const handle = createHandle(web,{getPagePayload});
