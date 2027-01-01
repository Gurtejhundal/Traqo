import { BrowserRouter as Router, Routes, Route, useLocation } from 'react-router-dom'
import { useEffect, useRef } from 'react'
import Navbar from './components/Navbar'
import RoadmapView from './pages/RoadmapView'
import Home from './pages/Home'
import Import from './pages/Import'
import Edit from './pages/Edit'
import './index.css'
import { FloatingPip } from './components/Study'

function AppRoutes() {
    const location = useLocation()
    const pageRef = useRef(null)
    const initial = useRef(true)

    useEffect(() => {
        // Never animate the very first render; transition only user-triggered route changes.
        if (initial.current) {
            initial.current = false
            return
        }
        const el = pageRef.current
        if (!el) return
        el.classList.remove('route-enter')
        void el.offsetWidth
        el.classList.add('route-enter')
    }, [location.pathname])

    return (
        <div className="page-content" ref={pageRef}>
            <Routes>
                <Route path="/" element={<Home />} />
                <Route path="/import" element={<Import />} />
                <Route path="/roadmap/:id" element={<RoadmapView />} />
                <Route path="/edit/:id" element={<Edit />} />
                <Route path="*" element={<Home />} />
            </Routes>
        </div>
    )
}

function App() {
    if (window.traqoStudy && window.location.hash === '#pip') return <FloatingPip />
    return (
        <Router>
            <div className="app-container">
                <Navbar />
                <div className="content-container">
                    <AppRoutes />
                </div>
            </div>
        </Router>
    )
}

export default App
