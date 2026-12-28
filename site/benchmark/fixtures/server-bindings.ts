import { createMessageContext } from "@antepodeum/linguini-react/router";

export const { MessagesProvider, useMessages } = createMessageContext<Record<string, string>>();
