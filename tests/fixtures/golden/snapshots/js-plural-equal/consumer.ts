import {message} from './standalone.js';
const positional: string = message(21n, 'entry', 'male');
const named: string = message({value: '1.00', item: 'entry', choice: 'female'});
// @ts-expect-error number input
message(false, 'entry', 'male');
// @ts-expect-error enum input
message(0, 'entry', 'other');
// @ts-expect-error missing named argument
message({value: 1, item: 'entry'});
void [positional, named];
