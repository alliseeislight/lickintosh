import QtQuick
import qs.services
import qs.components

// lickintosh-slideshow
Item {
    id: root

    property var look: null
    property string size: "m"
    property var widgetData: null

    readonly property bool fullBleed: true
    readonly property var pool: WidgetState.imageChoices
    readonly property string fallback: root.widgetData && root.widgetData.image ? root.widgetData.image : ""
    readonly property real slideMs: 17000
    readonly property bool cycling: root.widgetData ? root.widgetData.cycle !== false : true   // lickintosh-cycle

    property bool showA: true
    property bool pending: false
    property string pendingSrc: ""
    property string shownSrc: ""
    property int curSlot: -1

    function enc(p) {
        return "file://" + encodeURI(String(p)).replace(/#/g, "%23").replace(/\?/g, "%3F")
    }

    function offset() {
        var s = String(root.widgetData && root.widgetData.id ? root.widgetData.id : "")
        var h = 0
        for (var i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) % 100000
        return h
    }

    function pathForSlot(slot) {
        if (!root.cycling || root.pool.length === 0) return root.fallback
        return root.pool[(slot + root.offset()) % root.pool.length]
    }

    function finish(img) {
        if (!root.pending) return
        if (img !== (root.showA ? imgB : imgA)) return
        root.pending = false
        root.shownSrc = root.pendingSrc
        root.showA = !root.showA
    }

    function tick(force) {
        var slot = Math.floor(Date.now() / root.slideMs)
        if (!force && slot === root.curSlot) return
        root.curSlot = slot
        var p = root.pathForSlot(slot)
        if (p === "") return
        var src = root.enc(p)
        if (src === root.shownSrc) return
        if (root.shownSrc === "") {
            imgA.source = src
            root.shownSrc = src
            root.showA = true
            return
        }
        var next = root.showA ? imgB : imgA
        root.pendingSrc = src
        root.pending = true
        next.source = src
        if (next.status === Image.Ready) root.finish(next)
    }

    onPoolChanged: { root.curSlot = -1; root.tick(false) }
    onCyclingChanged: { root.curSlot = -1; root.tick(false) }
    onFallbackChanged: { root.curSlot = -1; root.tick(false) }
    Component.onCompleted: root.tick(true)

    Timer {
        interval: 1000
        repeat: true
        running: root.visible
        triggeredOnStart: true
        onTriggered: root.tick(false)
    }

    component Slide: Image {
        id: slide
        property bool front: false
        anchors.fill: parent
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        smooth: true
        mipmap: true
        cache: false
        sourceSize.width: Math.ceil(Math.max(root.width, root.height) * 2)
        sourceSize.height: Math.ceil(Math.max(root.width, root.height) * 2)
        opacity: slide.front ? 1 : 0
        visible: slide.status === Image.Ready
        Behavior on opacity { NumberAnimation { duration: 900; easing.type: Easing.InOutQuad } }
        onStatusChanged: if (slide.status === Image.Ready) root.finish(slide)
    }

    CFClippingRect {
        anchors.fill: parent
        radius: 22
        color: "transparent"

        Slide { id: imgA; front: root.showA }
        Slide { id: imgB; front: !root.showA }
    }

    Column {
        anchors.centerIn: parent
        width: parent.width - 24
        spacing: 6
        visible: imgA.status !== Image.Ready && imgB.status !== Image.Ready

        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            text: root.shownSrc === "" && !root.pending ? I18n.tr("Aucune image") : ((imgA.status === Image.Loading || imgB.status === Image.Loading) ? "" : I18n.tr("Image introuvable"))
            color: root.look ? root.look.secondary : Qt.rgba(1, 1, 1, 0.6)
            font.pixelSize: 14
            font.family: "SF Pro Text"
            renderType: Text.NativeRendering
        }

        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            visible: root.shownSrc === "" && !root.pending
            text: "~/Pictures/Widgets"
            color: root.look ? root.look.secondary : Qt.rgba(1, 1, 1, 0.45)
            font.pixelSize: 12
            font.family: "SF Pro Text"
            renderType: Text.NativeRendering
        }
    }
}
