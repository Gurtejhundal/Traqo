import { useEffect, useRef } from 'react'

// Pip is a wine-colored cat with a cream bib and a sprouting leaf.
export default function Pip({ mood, leap }) {
    const face = useRef(null)
    useEffect(() => {
        const follow = (x, y) => {
            const rect = face.current?.getBoundingClientRect()
            if (!rect?.width) return
            const dx = x - rect.x - rect.width / 2
            const dy = y - rect.y - rect.height * .48
            const distance = Math.max(50, Math.hypot(dx, dy))
            face.current.style.setProperty('--look-x', 4 * dx / distance + 'px')
            face.current.style.setProperty('--look-y', 3 * dy / distance + 'px')
        }
        if (location.hash === '#pip' && window.traqoStudy) return window.traqoStudy.gaze(follow)
        const move = e => follow(e.clientX, e.clientY)
        window.addEventListener('pointermove', move)
        return () => window.removeEventListener('pointermove', move)
    }, [])
    const asleep = mood === 'sleep'
    const happy = mood === 'happy'
    const angry = mood === 'angry'
    const bored = mood === 'bored'
    const phase = leap?.phase && leap.phase !== 'idle' ? leap.phase : ''
    const className = ['pip', 'pip-' + mood, phase && 'pip-leap-' + phase].filter(Boolean).join(' ')
    const style = phase ? {
        transform: `rotate(${leap.rot || 0}deg) scale(${leap.sx || 1}, ${leap.sy || 1})`,
    } : undefined
    return <svg ref={face} className={className} style={style} viewBox="0 0 128 126" aria-hidden="true">
        <g className="pip-body">
            <path className="pip-tail" d="M89 102Q121 106 114 80" stroke="#350611" strokeWidth="12" strokeLinecap="round" fill="none"/>
            <path fill="#430918" d="M38 66Q17 111 39 114H90Q107 109 89 66Z"/>
            <ellipse cx="64" cy="94" rx="20" ry="18" fill="#ffdfc4"/>
            <g className="pip-head">
                <path d="M62 34Q59 15 46 14Q55 3 63 20Q68 3 83 10Q81 24 66 24L66 34" fill="#bc8756"/>
                <path d="M21 50Q13 8 27 16L46 29Q63 23 82 29L101 16Q114 9 107 51Q120 88 64 89Q9 88 21 50Z" fill="#590e20"/>
                <path d="M27 38L25 24L39 34M90 34L103 24L101 38" fill="#c17666"/>
                <path d="M29 64C29 43 47 36 64 48C81 36 99 43 99 64C99 90 29 90 29 64" fill="#fff0dd"/>
                <g fill="#e59290"><ellipse cx="39" cy="69" rx="6" ry="3"/><ellipse cx="89" cy="69" rx="6" ry="3"/></g>
                <g fill="none" stroke="#320810" strokeWidth="3.4" strokeLinecap="round">
                    {mood === 'dizzy' ? <g className="pip-spirals" strokeWidth="2">
                        {[47, 81].map(x => (
                            <g key={x} transform={`translate(${x} 60)`}>
                                <path d="M0 0c2-3 5 1 2 3C-3 6-7-1-3-5C2-10 10-4 7 4"/>
                            </g>
                        ))}
                    </g> : asleep || happy ? <path d={happy ? 'M40 61q6-10 12 0M76 61q6-10 12 0' : 'M40 60q6 5 12 0M76 60q6 5 12 0'}/> :
                        <g className="pip-gaze"><g className="pip-eyes" fill="#320810"><ellipse cx="47" cy="60" rx="2" ry="4"/><ellipse cx="81" cy="60" rx="2" ry="4"/></g></g>}
                    {angry && <path d="M39 50l15 6M89 50l-15 6"/>}
                    <path d={angry || bored ? 'M58 73q6-7 12 0' : 'M56 68q4 7 8 0q4 7 8 0'}/>
                </g>
            </g>
            <g fill="#741d2e"><ellipse cx="42" cy="109" rx="14" ry="7"/><ellipse cx="86" cy="109" rx="14" ry="7"/></g>
        </g>
        {phase === 'slap' && <g className="pip-impact">
            <circle cx="96" cy="24" r="18" fill="none" stroke="#c23247" strokeWidth="4"/>
            <path d="M96 4v8M116 24h-8M110 10l-6 6M82 10l6 6" stroke="#c23247" strokeWidth="3.5" strokeLinecap="round"/>
            <ellipse cx="94" cy="28" rx="13" ry="10" fill="#741d2e"/>
            <g fill="#ffdfc4"><circle cx="88" cy="24" r="2.6"/><circle cx="94" cy="21" r="2.6"/><circle cx="100" cy="24" r="2.6"/><ellipse cx="94" cy="30" rx="4.5" ry="3.2"/></g>
        </g>}
        {asleep && <path className="pip-sign" stroke="#590e20" fill="none" strokeWidth="3" d="M99 41h8l-8 8h9M106 24h12l-12 12h13"/>}
        {angry && <path className="pip-sign" stroke="#c23247" strokeWidth="4" strokeLinecap="round" d="M112 6v12m0 7v1"/>}
        {happy && <path className="pip-sign" fill="#c28b51" d="M104 31l-10-11c-6-9 6-15 10-7 5-8 16-2 10 7Z"/>}
    </svg>
}
