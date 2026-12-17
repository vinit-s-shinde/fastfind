export type SocialLink = {
	/** Longer descriptive label, e.g. `"Go to fastfind's GitHub repo"` */
	text: string;
	/** Short label with the name of the platform, e.g. `"GitHub"` */
	label: string;
	/** Icon name for use with `astro-icon`, e.g. `"social/github"`. */
	icon: string;
	/** URL for our profile on the external platform. */
	href: string;
	/** Platform ID, e.g. `"github"`. */
	platform: string;
	/** Whether this platform should be linked in the site header */
	showInHeader?: boolean;
};

type SiteInfo = {
	name: string;
	title: string;
	description: string;
	keywords: string[];
	image: {
		src: string;
		alt: string;
	};
	socialLinks: SocialLink[];
};

const siteInfo: SiteInfo = {
	name: 'fastfind',
	title: 'Fast Code Search & AI Agent Toolkit',
	description:
		'fastfind is a multi-core Rust CLI for instant code search, AST mapping, batch reading, atomic editing, and error condensing — built for developers and AI coding agents.',
	keywords: [
		'fastfind',
		'fastfind CLI',
		'Rust code search',
		'code search for AI agents',
		'multi-core code search',
		'agent-first CLI',
		'tree-sitter code map',
		'batch file reader',
		'atomic code edit',
		'error condenser',
		'AI coding agent tools',
		'ripgrep alternative',
		'Vinit Shinde',
	],
	image: {
		src: '/og/social.png',
		alt: 'fastfind - Sub-second code search for AI & devs',
	},
	socialLinks: [
		{
			platform: 'github',
			icon: 'social/github',
			label: 'GitHub',
			text: "Go to fastfind's GitHub repo",
			href: 'https://github.com/vinit-s-shinde/fastfind',
			showInHeader: true,
		},
	],
};

export default siteInfo;
