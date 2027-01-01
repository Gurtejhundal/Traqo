// Pure math for the iOS lock-screen-inspired notification stack in Overview.
export function stackCardStyle(index, progress, count) {
    const p = Math.max(-0.04, Math.min(1.06, progress))
    const clamped = Math.max(0, Math.min(1, p))
    const depth = Math.min(index, 4)
    // Collapsed cards tuck gently beneath the leading card with reduced scale & subtle depth fade.
    const collapsedY = -depth * 42 + (depth === 0 ? 0 : Math.min(depth, 3) * 10)
    const collapsedScale = 1 - depth * 0.038
    const collapsedOpacity = depth <= 2 ? 1 - depth * 0.14 : depth === 3 ? 0.42 : 0

    const inv = 1 - p
    const y = collapsedY * inv
    const scale = 1 - (1 - collapsedScale) * inv
    const opacity = clamped >= 0.99 ? 1 : collapsedOpacity + (1 - collapsedOpacity) * clamped

    return {
        y: Math.round(y * 100) / 100 || 0,
        scale: Math.round(scale * 1000) / 1000,
        opacity: Math.round(Math.max(0, Math.min(1, opacity)) * 1000) / 1000,
        zIndex: Math.max(1, count - index),
    }
}

export function computeStackTarget(scrollY, startY = 0, range = 240) {
    return Math.max(0, Math.min(1, (scrollY - startY) / range))
}
