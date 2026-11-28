import {sveltekit} from '@sveltejs/kit/vite';
import linguini from '@antepodeum/linguini-sveltekit/vite';

export default {
  plugins: [linguini({command:process.env.LINGUINI_COMMAND,args:['build'],buildOnStart:true}),sveltekit()],
};
