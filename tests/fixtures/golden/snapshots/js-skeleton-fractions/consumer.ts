import {message} from './standalone.js';
const positional: string = message(0, new Date(0), 'receipt');
const named: string = message({primary: '2024-01-02', value: 0, mode: 'receipt'});
// @ts-expect-error invalid Date input
message(false, 0, 'receipt');
// @ts-expect-error invalid enum
message(0, 0, 'other');
// @ts-expect-error missing named input
message({primary: 0, mode: 'receipt'});
void [positional, named];
