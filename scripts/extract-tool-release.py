#!/usr/bin/env python3
"""Extract release versions from canonical release and installer sources."""
import argparse
from html.parser import HTMLParser
import re
import json
import sys
import xml.etree.ElementTree as ET
from urllib.parse import urlsplit


class KiroReleases(HTMLParser):
    def __init__(self):
        super().__init__()
        self.versions = set()
        self.span = None
        self.version_badge = False
        self.pending_version = None

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == 'span':
            self.span = []
            self.version_badge = 'bg-surface-raised' in (attrs.get('class') or '').split()
            return
        self.pending_version = None
        self.span = None
        if tag != 'a':
            return
        href = attrs.get('href') or ''
        url = urlsplit(href)
        if url.netloc and url.netloc != 'kiro.dev':
            return
        release = re.fullmatch(r'/changelog/cli/(\d+)-(\d+)(?:-(\d+))?/?', url.path)
        if not release:
            return
        version = tuple(int(part or '0') for part in release.groups())
        self.versions.add(version)
        patch = re.fullmatch(r'patch-(\d+)-(\d+)-(\d+)', url.fragment)
        if patch:
            patched = tuple(map(int, patch.groups()))
            if patched[:2] == version[:2]:
                self.versions.add(patched)

    def handle_data(self, data):
        if self.span is not None:
            self.span.append(data)
        elif data.strip():
            self.pending_version = None

    def handle_endtag(self, tag):
        if tag == 'span' and self.span is not None:
            label = ''.join(self.span).strip()
            # Named release URLs carry no version. The release card puts its
            # stable version badge directly beside the product label.
            if label == 'CLI' and self.pending_version:
                self.versions.add(self.pending_version)
            version = re.fullmatch(r'(\d+)\.(\d+)\.(\d+)', label) if self.version_badge else None
            self.pending_version = tuple(map(int, version.groups())) if version else None
        else:
            self.pending_version = None
        self.span = None


# The Grok Build changelog feed moved from x.ai to grok.com, and its items
# link https://grok.com/product/build/changelog#v<version>. The old
# x.ai/changelog/build/rss.xml URL either redirects to the grok.com feed or
# refuses the request (403), depending on where it is fetched from.
GROK_BUILD_CHANGELOGS = {
    ('x.ai', '/changelog/build'),
    ('grok.com', '/product/build/changelog'),
}


def extract(kind, content):
    if kind == 'antigravity-manifest':
        manifest = json.loads(content)
        version = manifest.get('version') if isinstance(manifest, dict) else None
        if not isinstance(version, str) or not re.fullmatch(r'\d+\.\d+\.\d+', version):
            raise ValueError('No stable Antigravity version in installer manifest')
        return version
    elif kind == 'grok-build-rss':
        channel = ET.fromstring(content).find('channel')
        if channel is None or channel.findtext('title') != 'Grok Build Changelog':
            raise ValueError('Not the Grok Build release feed')
        versions = set()
        for item in channel.findall('item'):
            match = re.fullmatch(r'Grok Build (\d+)\.(\d+)\.(\d+)', item.findtext('title', ''))
            link = urlsplit(item.findtext('link', ''))
            if match and (link.hostname, link.path) in GROK_BUILD_CHANGELOGS:
                version = tuple(map(int, match.groups()))
                anchor = 'v' + '.'.join(map(str, version))
                # x.ai anchors carried a date (#v1.0.70-2026-10-23). The
                # grok.com feed links the bare version (#v2.0.9).
                if link.fragment == anchor or link.fragment.startswith(anchor + '-'):
                    versions.add(version)
        prefix = ''
    elif kind == 'kiro-cli':
        parser = KiroReleases()
        parser.feed(content)
        versions = parser.versions
        prefix = ''
    elif kind == 'devin-desktop':
        # Ignore marketing waves, example versions and numbers in prose.
        matches = re.findall(r'^\*\*v(\d+)\.(\d+)\.(\d+)\*\*\s*$', content, re.MULTILINE)
        versions = {tuple(map(int, match)) for match in matches}
        prefix = 'v'
    else:
        raise ValueError('Unknown release extractor: ' + kind)
    if not versions:
        raise ValueError('No release versions found by ' + kind)
    return prefix + '.'.join(map(str, max(versions)))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('kind', choices=['kiro-cli', 'devin-desktop', 'antigravity-manifest', 'grok-build-rss'])
    args = parser.parse_args()
    try:
        print(extract(args.kind, sys.stdin.read()))
    except (ValueError, ET.ParseError) as error:
        parser.exit(1, str(error) + '\n')
