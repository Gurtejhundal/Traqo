// Align old and new integer strings by place value so only changed digits roll (Section 11).
export function diffDigits(prev, next) {
    const a = String(prev)
    const b = String(next)
    const len = Math.max(a.length, b.length)
    const pa = a.padStart(len, ' ')
    const pb = b.padStart(len, ' ')
    const numA = Number(prev)
    const numB = Number(next)
    const dir = numB > numA ? 1 : numB < numA ? -1 : 0
    return Array.from({ length: len }, (_, i) => {
        const ch = pb[i]
        return {
            index: i,
            prev: pa[i] === ' ' ? '' : pa[i],
            next: ch === ' ' ? '' : ch,
            changed: pa[i] !== ch,
            dir,
        }
    })
}
