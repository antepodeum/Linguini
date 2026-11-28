import {formatCurrency_code_CAD_display_narrowSymbol as cad, formatCurrency_code_USD_display_narrowSymbol as usd} from './currency-narrow.js';

const outputs: string[] = [cad(1), cad(1n), cad('1.03'), usd(1), usd(1n), usd('1.03')];
void outputs;
// @ts-expect-error Shared helper aliases retain their numeric input type.
usd(false);
// @ts-expect-error Shared helper aliases retain their required argument.
usd();
// @ts-expect-error Sharing preserves the canonical helper's type too.
cad({value: 1});
