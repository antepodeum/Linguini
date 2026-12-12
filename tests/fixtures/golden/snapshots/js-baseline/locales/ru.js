import { email_input } from "./ru/email_input.js";
import { namedMessageArgs } from "../shared.js";
import { formatCurrency_code_RUB, formatDate_style_short, formatNumber, pluralRu } from "./ru/_runtime.js";
import { cart_label, __lgl_form_Fruit, Delivered, SizeAdj } from "./ru/_globals.js";

/** @typedef {import("../shared.js").Fruit} Fruit */
/** @typedef {import("../shared.js").Size} Size */
/** @typedef {import("../shared.js").Money} Money */
/** @typedef {import("../shared.js").ShortDate} ShortDate */

export { email_input };

const __lgl_keys_delivery = ["fruit", "size", "count"];
const __lgl_keys_counted = ["count", "fruit"];
const __lgl_keys_price = ["amount", "date"];
/**
 * Displayed on the product delivery confirmation card.
 *
 * @overload
 * @param {Fruit} fruit
 * @param {Size} size
 * @param {number | bigint | string} count
 * @returns {string}
 */
/**
 * Displayed on the product delivery confirmation card.
 *
 * @overload
 * @param {{ fruit: Fruit; size: Size; count: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
export function delivery() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_delivery);
  const fruit = /** @type {Fruit} */ (__lgl_named_args ? __lgl_named_args.fruit : arguments[0]);
  const size = /** @type {Size} */ (__lgl_named_args ? __lgl_named_args.size : arguments[1]);
  const count = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.count : arguments[2]);
  const fruitGender = __lgl_form_Fruit[fruit].Gender;
  const countSelector = typeof count === "object" || typeof count === "function" ? count : pluralRu(count);
  return Delivered(countSelector, fruitGender) + " " + SizeAdj(size, countSelector, __lgl_form_Fruit[fruit].Gender) + " " + __lgl_form_Fruit[fruit].nom(countSelector);
}

/**
 * Shown near cart item count.
 *
 * @overload
 * @param {number | bigint | string} count
 * @param {Fruit} fruit
 * @returns {string}
 */
/**
 * Shown near cart item count.
 *
 * @overload
 * @param {{ count: number | bigint | string; fruit: Fruit }} args
 * @returns {string}
 */
/** @returns {string} */
export function counted() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_counted);
  const count = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.count : arguments[0]);
  const fruit = /** @type {Fruit} */ (__lgl_named_args ? __lgl_named_args.fruit : arguments[1]);
  return cart_label + " " + formatNumber(count) + " " + __lgl_form_Fruit[fruit].nom(count);
}

/**
 * @overload
 * @param {Money} amount
 * @param {ShortDate} date
 * @returns {string}
 */
/**
 * @overload
 * @param {{ amount: Money; date: ShortDate }} args
 * @returns {string}
 */
/** @returns {string} */
export function price() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_price);
  const amount = /** @type {Money} */ (__lgl_named_args ? __lgl_named_args.amount : arguments[0]);
  const date = /** @type {ShortDate} */ (__lgl_named_args ? __lgl_named_args.date : arguments[1]);
  return "Цена " + formatCurrency_code_RUB(amount) + " на " + formatDate_style_short(date);
}

const lgl = {
  delivery,
  counted,
  price,
  email_input,
};

export default lgl;
