import QtQuick
import Quickshell
import qs.services

Item {
    id: root

    property Item backdrop: null
    property size screenSize: Qt.size(1920, 1080)
    property string style: "calme"

    readonly property var presets: ({
        calme: { swell: 0.45, caustic: 1.0, tint: 0, streak: 0, fall: 0, vortex: 0, spin: 0, gain: 1.0, flow: 0, rain: 0, cascade: 0 },
        pluie: { swell: 0.45, caustic: 1.0, tint: 0, streak: 0, fall: 0, vortex: 0, spin: 0, gain: 1.0, flow: 0, rain: 14, cascade: 0 },
        cascade: { swell: 0.5, caustic: 1.0, tint: 0, streak: 1.0, fall: 1.4, vortex: 0, spin: 0, gain: 1.0, flow: 0.5, rain: 0, cascade: 1 },
        tourbillon: { swell: 0.4, caustic: 1.2, tint: 0, streak: 0, fall: 0, vortex: 1.0, spin: 0.9, gain: 1.0, flow: 0, rain: 1.5, cascade: 0 },
        lagon: { swell: 1.2, caustic: 3.0, tint: 2, streak: 0, fall: 0, vortex: 0, spin: 0, gain: 1.0, flow: 0, rain: 0.8, cascade: 0 }
    })
    readonly property var preset: root.presets[root.style] || root.presets.calme

    readonly property int simWidth: 384
    readonly property int simHeight: Math.max(64, Math.round(root.simWidth * root.screenSize.height / Math.max(1, root.screenSize.width)))
    readonly property Item heightMap: simSource
    property real time: 0
    readonly property bool running: root.backdrop !== null && root.backdrop.glassRegion.width > 0 && root.backdrop.ready

    property var queue: []
    property real accumulator: 0
    property real stepCounter: 0
    property real lastX: -1
    property real lastY: -1

    readonly property real stepSeconds: 1 / 60

    function enqueue(x, y, radius, strength) {
        if (root.queue.length > 96)
            return
        root.queue.push(Qt.vector4d(x, y, radius, strength))
    }

    function splash(nx, ny, radius, strength) {
        root.enqueue(nx, ny, radius, strength)
    }

    function wake(nx, ny) {
        if (root.lastX >= 0) {
            var dx = nx - root.lastX
            var dy = ny - root.lastY
            var n = Math.min(6, Math.ceil(Math.hypot(dx * 1.6, dy) * 60))
            for (var i = 1; i <= n; i++)
                root.enqueue(root.lastX + dx * i / n, root.lastY + dy * i / n, 0.012, 0.018)
        }
        root.lastX = nx
        root.lastY = ny
        wakeReset.restart()
    }

    function rects() {
        var out = []
        if (!root.backdrop)
            return out
        var qs = root.backdrop.quads
        for (var i = 0; i < qs.length; i++) {
            var q = qs[i]
            if (!q.visible || q.effectiveWidth <= 0 || q.effectiveHeight <= 0)
                continue
            out.push({
                x: q.screenPosition.x / root.screenSize.width,
                y: q.screenPosition.y / root.screenSize.height,
                w: q.effectiveWidth / root.screenSize.width,
                h: q.effectiveHeight / root.screenSize.height
            })
        }
        return out
    }

    function emit(dt) {
        var p = root.preset
        if (p.rain <= 0 && p.cascade <= 0)
            return
        var rs = root.rects()
        if (rs.length === 0)
            return
        var area = 0
        for (var i = 0; i < rs.length; i++)
            area += rs[i].w * rs[i].h
        function pick() {
            var t = Math.random() * area
            for (var k = 0; k < rs.length; k++) {
                t -= rs[k].w * rs[k].h
                if (t <= 0)
                    return rs[k]
            }
            return rs[rs.length - 1]
        }
        var density = Math.max(area, 0.06)
        if (p.rain > 0 && Math.random() < p.rain * density * dt) {
            var r = pick()
            root.enqueue(r.x + Math.random() * r.w, r.y + Math.random() * r.h, 0.008 + Math.random() * 0.008, 0.12 + Math.random() * 0.15)
        }
        if (p.cascade > 0) {
            if (Math.random() < 28 * density * dt) {
                var a = pick()
                root.enqueue(a.x + Math.random() * a.w, a.y + 0.004, 0.008, 0.13)
            }
            if (Math.random() < 10 * density * dt) {
                var b = pick()
                root.enqueue(b.x + Math.random() * b.w, b.y + b.h - 0.004, 0.014, 0.16)
            }
        }
    }

    function advanceStep() {
        root.emit(root.stepSeconds)
        var d = []
        for (var i = 0; i < 4; i++)
            d.push(root.queue.length > 0 ? root.queue.shift() : Qt.vector4d(0, 0, 0.01, 0))
        sim.drop0 = d[0]
        sim.drop1 = d[1]
        sim.drop2 = d[2]
        sim.drop3 = d[3]
        root.stepCounter = root.stepCounter >= 1000000 ? 1 : root.stepCounter + 1
        sim.advance = root.stepCounter
    }

    Timer {
        id: wakeReset
        interval: 120
        onTriggered: {
            root.lastX = -1
            root.lastY = -1
        }
    }

    FrameAnimation {
        running: root.running
        onTriggered: {
            var dt = Math.min(frameTime, 0.1)
            root.time += dt
            root.accumulator += dt
            if (root.accumulator < root.stepSeconds)
                return
            root.accumulator -= root.stepSeconds
            if (root.accumulator > root.stepSeconds)
                root.accumulator = 0
            root.advanceStep()
        }
    }

    ShaderEffect {
        id: sim
        visible: false
        blending: false
        width: root.simWidth
        height: root.simHeight

        property variant prevState: simSource
        property vector4d drop0: Qt.vector4d(0, 0, 0.01, 0)
        property vector4d drop1: Qt.vector4d(0, 0, 0.01, 0)
        property vector4d drop2: Qt.vector4d(0, 0, 0.01, 0)
        property vector4d drop3: Qt.vector4d(0, 0, 0.01, 0)
        property vector2d texel: Qt.vector2d(1 / root.simWidth, 1 / root.simHeight)
        property vector2d flow: Qt.vector2d(0, root.preset.flow)
        property real aspect: root.screenSize.width / Math.max(1, root.screenSize.height)
        property real damping: 0.9935
        property real advance: 0

        vertexShader: Qt.resolvedUrl(Quickshell.shellDir + "/assets/shaders/watergl/WaterSim.vert.qsb")
        fragmentShader: Qt.resolvedUrl(Quickshell.shellDir + "/assets/shaders/watergl/WaterSim.frag.qsb")
    }

    ShaderEffectSource {
        id: simSource
        visible: false
        live: root.running
        recursive: true
        hideSource: true
        smooth: true
        format: ShaderEffectSource.RGBA16F
        sourceItem: sim
        textureSize: Qt.size(root.simWidth, root.simHeight)
    }
}
