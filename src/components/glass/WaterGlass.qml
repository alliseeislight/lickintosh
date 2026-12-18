import QtQuick
import Quickshell
import qs.services

Item {
    id: root

    property Item backdrop: null

    property real cornerRadius: 20.0
    property bool autoDarken: true
    readonly property string element: backdrop ? backdrop.element : ""
    readonly property Item water: backdrop && backdrop.water ? backdrop.water : null
    property real highlightWidth: Theme.glassValue(root.element, "highlightWidth")
    property real highlightStrength: Theme.glassValue(root.element, "highlightStrength")
    property real materialOpacity: Theme.glassValue(root.element, "materialOpacity")

    property point screenPosition: Qt.point(0, 0)
    property size screenExtent: Qt.size(0, 0)
    readonly property real effectiveWidth: screenExtent.width > 0 ? screenExtent.width : width
    readonly property real effectiveHeight: screenExtent.height > 0 ? screenExtent.height : height
    readonly property real extentScale: width > 0 ? effectiveWidth / width : 1

    readonly property bool active: backdrop !== null && backdrop.ready && backdrop.captureSettled && water !== null
    property real level: active ? 1 : 0

    Behavior on level {
        NumberAnimation {
            duration: root.backdrop && root.backdrop.instantReveal ? 0 : 120
            easing.type: Easing.InOutSine
        }
    }

    property Item registeredBackdrop: null

    readonly property string shaderDir: Quickshell.shellDir + "/assets/shaders/watergl/"
    readonly property size screenSize: backdrop ? backdrop.screenSize : Qt.size(1, 1)
    readonly property real clampedRadius: Math.max(0, Math.min(cornerRadius, Math.min(width, height) / 2))
    readonly property real screenRadius: clampedRadius * extentScale

    function updatePosition() {
        if (!root.backdrop)
            return
        var p = root.mapToItem(null, 0, 0)
        var q = root.mapToItem(null, root.width, root.height)
        var wp = root.backdrop.windowPosition
        var nx = wp.x + p.x
        var ny = wp.y + p.y
        var ew = q.x - p.x
        var eh = q.y - p.y
        if (nx !== root.screenPosition.x || ny !== root.screenPosition.y)
            root.screenPosition = Qt.point(nx, ny)
        if (ew !== root.screenExtent.width || eh !== root.screenExtent.height)
            root.screenExtent = Qt.size(ew, eh)
    }

    function syncRegistration() {
        if (root.registeredBackdrop === root.backdrop)
            return
        if (root.registeredBackdrop)
            root.registeredBackdrop.unregisterQuad(root)
        root.registeredBackdrop = root.backdrop
        if (root.backdrop)
            root.backdrop.registerQuad(root)
    }

    function invalidate() {
        if (root.backdrop)
            root.backdrop.invalidateRegion()
    }

    onBackdropChanged: {
        syncRegistration()
        updatePosition()
    }
    onXChanged: updatePosition()
    onYChanged: updatePosition()
    onWidthChanged: {
        updatePosition()
        invalidate()
    }
    onHeightChanged: {
        updatePosition()
        invalidate()
    }
    onParentChanged: updatePosition()
    onVisibleChanged: invalidate()
    onScreenPositionChanged: invalidate()
    Component.onCompleted: {
        syncRegistration()
        updatePosition()
    }
    Component.onDestruction: {
        if (root.registeredBackdrop)
            root.registeredBackdrop.unregisterQuad(root)
    }

    Connections {
        target: root.Window.window
        ignoreUnknownSignals: true

        function onAfterAnimating() {
            root.updatePosition()
        }
    }

    HoverHandler {
        id: hover
        onPointChanged: {
            if (!hover.hovered || !root.water)
                return
            var gx = root.screenPosition.x + hover.point.position.x * root.extentScale
            var gy = root.screenPosition.y + hover.point.position.y * root.extentScale
            var md = Math.min(root.effectiveWidth, root.effectiveHeight)
            root.water.wake(gx / root.screenSize.width, gy / root.screenSize.height, Math.max(0.003, Math.min(0.016, md * 0.16 / root.screenSize.width)), 0.01 + 0.012 * Math.max(0, Math.min(1, (md - 40) / 120)))
        }
    }

    ShaderEffect {
        id: fx
        anchors.fill: parent
        blending: true
        visible: root.backdrop !== null && root.water !== null && !!sceneTex && !!blurTex && !!heightTex && root.level > 0 && root.width > 0 && root.height > 0
        opacity: root.level

        property variant sceneTex: root.backdrop ? root.backdrop.sceneSource : null
        property variant blurTex: root.backdrop ? root.backdrop.blurSource : null
        property variant heightTex: root.water ? root.water.heightMap : null
        property vector4d cornerRadius: Qt.vector4d(root.screenRadius, root.screenRadius, root.screenRadius, root.screenRadius)
        property vector2d blurSize: Qt.vector2d(root.effectiveWidth, root.effectiveHeight)
        property vector2d backgroundSize: Qt.vector2d(root.screenSize.width, root.screenSize.height)
        property vector2d screenOrigin: Qt.vector2d(root.screenPosition.x, root.screenPosition.y)
        property vector2d simTexel: root.water ? Qt.vector2d(1 / root.water.simWidth, 1 / root.water.simHeight) : Qt.vector2d(0.01, 0.01)
        property real time: root.water ? root.water.time : 0
        property real swell: root.water ? root.water.preset.swell : 0
        property real causticGain: root.water ? root.water.preset.caustic : 1
        property real tintMode: root.water ? root.water.preset.tint : 0
        property real streak: root.water ? root.water.preset.streak : 0
        property real fallSpeed: root.water ? root.water.preset.fall : 0
        property real vortexAmount: root.water ? root.water.preset.vortex : 0
        property real spin: root.water ? root.water.preset.spin : 0
        property real waveGain: root.water ? root.water.preset.gain : 1
        property real sharpness: 0.72
        property real materialOpacity: root.materialOpacity
        property real highlightWidth: root.highlightWidth
        property real highlightStrength: root.highlightStrength
        property real darkThreshold: root.autoDarken && ShellConfig.options.appearance.glassAutoDarken ? ShellConfig.options.appearance.glassDarkenThreshold : 1.0
        property vector4d vortex: root.water ? root.water.vortexInfo : Qt.vector4d(0, 0, 0, 0)
        property real shapeMode: 0
        property vector4d bar: Qt.vector4d(0, 0, 0, 0)
        property real barRadius: 0
        property vector4d bud0: Qt.vector4d(0, 0, 0, 0)
        property vector4d bud1: Qt.vector4d(0, 0, 0, 0)
        property vector4d bud2: Qt.vector4d(0, 0, 0, 0)
        property vector4d bud3: Qt.vector4d(0, 0, 0, 0)
        property real darkStrength: root.autoDarken && ShellConfig.options.appearance.glassAutoDarken ? ShellConfig.options.appearance.glassDarkenStrength : 0.0

        vertexShader: Qt.resolvedUrl(root.shaderDir + "WaterGlass.vert.qsb")
        fragmentShader: Qt.resolvedUrl(root.shaderDir + "WaterGlass.frag.qsb")
    }
}
