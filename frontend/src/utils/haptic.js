// Capability-checked haptic feedback (Section 13). Silent no-op when unsupported or reduced motion is active.
export function haptic(kind = 'selection') {
    if (typeof window === 'undefined' || typeof navigator === 'undefined') return
    if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return
    if (typeof navigator.vibrate !== 'function') return
    const patterns = { selection: 8, success: [10, 32, 16], error: [18, 28, 18] }
    try { navigator.vibrate(patterns[kind] ?? 8) } catch { /* ignore unsupported */ }
}
