const path = (process.env.BASE_PATH ?? '').trim().replace(/^\/+|\/+$/g, '');
export const basePath = path ? `/${path}` : '';
