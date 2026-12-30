const assert = require('node:assert/strict');
const test = require('node:test');
const { getHtmlMinifier } = require('@docusaurus/bundler/lib/minifyHtml.js');
const HtmlWebpackPlugin = require('html-webpack-plugin');

const html = '<p>Hello<!-- --> world</p>';

test('Docusaurus preserves React hydration markers', async () => {
  const minifier = await getHtmlMinifier({ type: 'terser' });
  assert.equal((await minifier.minify(html)).code, html);
});

test('webpack minifies the rendered HTML in production', async () => {
  const plugin = new HtmlWebpackPlugin();
  plugin.options = { inject: false, minify: true };
  const output = await plugin.postProcessHtml({ options: { mode: 'production' } }, html, {}, {});
  assert.equal(output, '<p>Hello world</p>');
});
