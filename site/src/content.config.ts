import { defineCollection } from 'astro:content';
import { file } from 'astro/loaders';
import { z } from 'astro/zod';
import { docsLoader, i18nLoader } from '@astrojs/starlight/loaders';
import { docsSchema, i18nSchema } from '@astrojs/starlight/schema';

export const collections = {
	docs: defineCollection({
		loader: docsLoader(),
		schema: docsSchema(),
	}),
	i18n: defineCollection({
		loader: i18nLoader(),
		schema: i18nSchema(),
	}),
	authors: defineCollection({
		loader: file('src/data/authors/authors.json'),
		schema: ({ image }) =>
			z.strictObject({
				image: image().optional(),
				name: z.string(),
				github: z.url().optional(),
			}),
	}),
};
