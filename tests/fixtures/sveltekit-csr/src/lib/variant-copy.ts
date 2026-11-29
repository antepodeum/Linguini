import {l} from '$lib/generated/linguini/svelte';

let calls=0;
export function one() {return l.main.client_title+':'+(++calls);}
export function two() {return l.main.title+':'+(++calls);}
export function debug() {return l.main.unused;}
