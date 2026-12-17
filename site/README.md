# fastfind website

Marketing and documentation site for [fastfind](https://github.com/vinit-s-shinde/fastfind), built with [Astro](https://astro.build) and [Starlight](https://starlight.astro.build).

## Development

```sh
npm install
npm run dev
```

Create a production build with:

```sh
npm run build
```

The site is configured for static output and deployed to Netlify with `netlify.toml` at the repository root (`base = "site"`, `command = "npm run build"`, `publish = "dist"`).

## Content

- Landing page: `src/pages/index.astro` and `src/pages/_components/landing-page/`
- Benchmarks: `src/pages/benchmarks/index.astro`
- Documentation (Starlight): `src/content/docs/docs/`
- Brand assets: `src/assets/` and `public/`
