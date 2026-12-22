pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    property bool enabled: true
    property var rectProvider: null
    property int openDuration: 520
    readonly property string fxdPath: (Quickshell.env("LICKINTOSH_DATA") || (Quickshell.env("HOME") + "/.local/share/lickintosh")) + "/bin/lickintosh-fxd"
    readonly property string shaderDir: Quickshell.shellDir + "/assets/shaders/windowfx"
    property bool _running: false

    function _num(v) { return Math.round(v * 100) / 100 }

    function _onOpened(f) {
        if (!root.enabled || !root.rectProvider || f.length < 8)
            return
        var r = root.rectProvider(f[2])
        if (!r)
            return
        var m = 8000
        var cmd = ["fx", f[1], root.shaderDir + "/genie.vert", root.shaderDir + "/genie.frag", "24", "32", String(root.openDuration),
                   m, m, m, m, root._num(r.x), root._num(r.y), root._num(r.w), root._num(r.h)]
        fxd.write(cmd.join("\t") + "\n")
    }

    Process {
        id: fxd
        command: [root.fxdPath, "--watch"]
        running: root.enabled
        stdinEnabled: true
        stdout: SplitParser {
            onRead: function(line) {
                var f = line.split("\t")
                if (f[0] === "opened")
                    root._onOpened(f)
            }
        }
        onExited: function(code) { root._running = false }
        onStarted: root._running = true
    }
}
