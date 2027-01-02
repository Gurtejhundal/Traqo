import { useEffect, useRef, useState } from 'react'
import { diffDigits } from '../utils/rollingDigits'

// Accessible rolling numeric counter (Section 11): exposes one formatted string to AT and rolls changed digits.
export default function RollingNumber({ value, suffix = '' }) {
    const prevRef = useRef(value)
    const [anim, setAnim] = useState(null)

    useEffect(() => {
        const prev = prevRef.current
        if (prev === value) return
        prevRef.current = value
        if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) {
            return
        }
        const slots = diffDigits(prev, value)
        setAnim({ slots, key: `${prev}->${value}` })
        const timer = window.setTimeout(() => setAnim(null), 200)
        return () => window.clearTimeout(timer)
    }, [value])

    const text = `${value}${suffix}`
    if (!anim) return <span className="rolling-num" aria-label={text}>{text}</span>

    return (
        <span className="rolling-num" aria-label={text}>
            <span className="sr-only">{text}</span>
            <span className="rolling-track" aria-hidden="true">
                {anim.slots.map((slot) => (
                    slot.changed && slot.dir !== 0 ? (
                        <span key={`${anim.key}-${slot.index}`} className="rolling-slot">
                            <span className={slot.dir > 0 ? 'rolling-out up' : 'rolling-out down'}>{slot.prev}</span>
                            <span className={slot.dir > 0 ? 'rolling-in up' : 'rolling-in down'}>{slot.next}</span>
                        </span>
                    ) : (
                        <span key={`${anim.key}-${slot.index}`}>{slot.next}</span>
                    )
                ))}
                {suffix}
            </span>
        </span>
    )
}
