// Explicit feed routes keep messages, individual posts and regular videos outside the scroll guard.
function pipRoute(url) {
  if (!url) return null
  const { hostname, pathname, protocol } = new URL(url)
  if (protocol !== 'https:') return null
  const host = hostname.replace(/^www[.]/, '')
  const first = pathname.split('/')[1]
  if (host === 'youtube.com' || host === 'm.youtube.com') {
    if (first === 'watch') return 'lecture'
    if (first === 'shorts') return 'Shorts'
    if (!first || first === 'feed') return 'Feed'
  }
  if (host === 'instagram.com') {
    if (first === 'reel' || first === 'reels') return 'Reels'
    if (!first || first === 'explore') return 'Feed'
  }
  if (host === 'web.whatsapp.com') return 'WhatsApp'
  const feeds = {
    'x.com': ['', 'home', 'explore'],
    'reddit.com': ['', 'best', 'hot', 'new', 'popular'],
    'facebook.com': ['', 'reel', 'reels', 'watch'],
    'tiktok.com': ['', 'foryou', 'following', 'explore'],
    'linkedin.com': ['feed'],
  }
  return feeds[host]?.includes(first) ? 'Feed' : null
}
