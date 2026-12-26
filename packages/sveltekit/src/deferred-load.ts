import {browser} from '$app/environment';
import {loadPageMessages, prepareNavigation} from './message-payload.js';
import type {PageMessages} from './message-payload.js';
import type {SerializedLinguiniContext} from './types.js';

export {registerPagePreparation} from './message-payload.js';

export function createClientLoad<Locale extends string = string>() {
  return async <Data extends {linguini?: SerializedLinguiniContext<Locale>}>(event:{data:Data;route?:{id:string|null}}): Promise<Data & {linguiniMessages?:PageMessages}> => {
    const {data} = event;
    const context = data.linguini;
    if (!browser || !context) return data;
    const incoming = prepareNavigation?.(context,event.route?.id);
    if (!context.payload) return incoming ? {...data,linguini:await incoming} : data;
    const loading = loadPageMessages(context.payload.url);
    if (!incoming) return {...data,linguiniMessages:await loading};
    const [messages,prepared] = await Promise.all([loading,incoming]);
    return {...data,linguini:prepared,linguiniMessages:messages};
  };
}
