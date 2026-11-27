import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
  // Required so PostCSS/Tailwind runs over <style> blocks in .svelte files.
  // Without it, PostCSS tries to parse whole .svelte files as CSS ("Unknown word <script").
  // See ~/repos/DayLight/TAILWIND4-SVELTEKIT2-LESSONS.md.
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({
      fallback: 'index.html'
    })
  }
};

export default config;
