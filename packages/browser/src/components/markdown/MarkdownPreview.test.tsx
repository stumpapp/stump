import { renderToStaticMarkup } from 'react-dom/server'

import MarkdownPreview from './MarkdownPreview'

const render = (markdown: string) =>
	renderToStaticMarkup(<MarkdownPreview>{markdown}</MarkdownPreview>)

describe('MarkdownPreview sanitization', () => {
	it('strips a srcdoc iframe XSS payload', () => {
		const markup = render(
			`<iframe srcdoc="<script>fetch('/api/graphql',{method:'POST',credentials:'include',body:'createApiKey'})</script>"></iframe>`,
		)

		expect(markup).not.toContain('<iframe')
		expect(markup).not.toContain('srcdoc')
		expect(markup).not.toContain('<script')
	})

	it('strips event handlers and javascript', () => {
		const markup = render('<img src=x onerror=alert(1)>\n\n<a href="javascript:alert(1)">x</a>')

		expect(markup.toLowerCase()).not.toContain('onerror')
		expect(markup).not.toContain('javascript:')
	})

	it('still renders safe HTML and custom directives', () => {
		expect(render('<p>hey <b>friend</b></p>')).toContain('<b>friend</b>')
		expect(render(':spoiler[secret]')).toContain('secret')
	})

	it('only embeds YouTube videos with a valid id', () => {
		expect(render('::youtube-video{id=dQw4w9WgXcQ}')).toContain(
			'src="https://www.youtube.com/embed/dQw4w9WgXcQ"',
		)
		expect(render('::youtube-video{id="../notallowed"}')).not.toContain('<iframe')
	})
})
