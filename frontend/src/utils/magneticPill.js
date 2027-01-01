// Pure dual-edge spring physics for the Apple-style magnetic, elastic pill.
export function createPillState(left = 0, right = 0) {
    return { left, right, vLeft: 0, vRight: 0, targetLeft: left, targetRight: right }
}

export function stepPill(state, dtSeconds) {
    const dt = Math.min(0.032, Math.max(0.001, dtSeconds))
    const movingRight = state.targetRight + state.targetLeft >= state.right + state.left

    // Leading edge responds faster than trailing edge so the pill elongates in the travel direction.
    const kLead = 360
    const dLead = 29
    const kTrail = 205
    const dTrail = 24

    const kL = movingRight ? kTrail : kLead
    const dL = movingRight ? dTrail : dLead
    const kR = movingRight ? kLead : kTrail
    const dR = movingRight ? dLead : dTrail

    const aL = (state.targetLeft - state.left) * kL - state.vLeft * dL
    const aR = (state.targetRight - state.right) * kR - state.vRight * dR

    const vLeft = state.vLeft + aL * dt
    const vRight = state.vRight + aR * dt
    let left = state.left + vLeft * dt
    let right = state.right + vRight * dt

    // Prevent inversion during rapid reversal.
    if (right - left < 12) {
        const mid = (left + right) / 2
        left = mid - 6
        right = mid + 6
    }

    const settled =
        Math.abs(state.targetLeft - left) < 0.2 &&
        Math.abs(state.targetRight - right) < 0.2 &&
        Math.abs(vLeft) < 0.5 &&
        Math.abs(vRight) < 0.5

    if (settled) {
        return {
            next: { ...state, left: state.targetLeft, right: state.targetRight, vLeft: 0, vRight: 0 },
            settled: true,
        }
    }

    return { next: { ...state, left, right, vLeft, vRight }, settled: false }
}

export function nearestItemIndex(pointerX, centers) {
    if (!centers.length) return -1
    let best = 0
    let bestDist = Infinity
    for (let i = 0; i < centers.length; i++) {
        const dist = Math.abs(pointerX - centers[i])
        if (dist < bestDist) {
            bestDist = dist
            best = i
        }
    }
    return best
}
