pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import qs.components.glass
import qs.services

Singleton {
    id: root

    readonly property string _path: GlassWallpaper.videoActive
        ? (ShellConfig.options.wallpaper.videoPath || "")
        : GlassWallpaper.stillPath
    readonly property bool _isVideo: GlassWallpaper.videoActive

    property real luminance: 0
    property bool light: luminance > 0.5
    property bool ready: false

    readonly property color barInk: light ? Qt.rgba(0, 0, 0, 0.86) : "#FFFFFF"
    readonly property color barInkMuted: light ? Qt.rgba(0, 0, 0, 0.55) : "#AAAAAA"

    property string _cachedPath: ""
    property real _cachedLuma: 0

    function _update() {
        var p = _path
        if (!p || p === "") {
            root.luminance = 0
            root.ready = true
            return
        }
        if (p === _cachedPath) {
            root.luminance = _cachedLuma
            root.ready = true
            return
        }
        if (_isVideo) {
            // video wallpaper: fallback to white text
            root._cachedPath = p
            root._cachedLuma = 0
            root.luminance = 0
            root.ready = true
            return
        }
        sampler.request(p)
    }

    on_PathChanged: _update()
    on_IsVideoChanged: _update()
    Component.onCompleted: _update()

    QtObject {
        id: sampler
        property string pending: ""
        property bool busy: false

        function request(path) {
            pending = path
            if (!busy) runNext()
        }

        function runNext() {
            if (pending === "" || pending === root._cachedPath) return
            busy = true
            proc.target = pending
            pending = ""
            proc.command = ["sh", "-c",
                "magick \"$1\"[0] -gravity North -crop 100%x40+0+0 +repage -resize 1x1! -format '%[fx:mean]' info: 2>/dev/null || echo 0",
                "sh", proc.target]
            proc.running = true
        }
    }

    Process {
        id: proc
        property string target: ""
        stdout: StdioCollector {
            onStreamFinished: {
                var v = parseFloat(String(text).trim())
                if (isNaN(v)) v = 0
                root._cachedPath = proc.target
                root._cachedLuma = Math.max(0, Math.min(1, v))
                root.luminance = root._cachedLuma
                root.ready = true
                sampler.busy = false
                sampler.runNext()
            }
        }
        onExited: function(code) {
            if (code !== 0 && sampler.busy) {
                // stdout collector may still fire; guard handled there
            }
        }
    }
}
