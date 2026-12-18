pragma Singleton
pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    reloadableId: "keyboardState"

    readonly property string inputLuaPath: Quickshell.env("HOME") + "/.config/hypr/hyprlua/input.lua"

    readonly property var layoutOptions: [
        { id: "us",    label: "Américain (US)" },
        { id: "fr",    label: "Français" },
        { id: "fr-ca", label: "Français (Canada)" },
        { id: "de",    label: "Allemand" }
    ]

    readonly property string selectedLayout: ShellConfig.options.general.keyboardLayout

    function _isKnownLayout(id) {
        return root.layoutOptions.some(function(o) { return o.id === id })
    }

    Process {
        id: _applyProc
    }

    FileView {
        id: _luaFileView
        path: root.inputLuaPath
        printErrors: false
        onLoaded: {
            var m = _luaFileView.text().match(/kb_layout\s*=\s*"([^"]*)"/)
            if (!root._isKnownLayout(root.selectedLayout)) {
                ShellConfig.options.general.keyboardLayout = (m && root._isKnownLayout(m[1])) ? m[1] : "us"
                root._applyNow()
                return
            }
            root._applyNow()
            root._writeLua(root.selectedLayout)
        }
        onLoadFailed: {
            if (!root._isKnownLayout(root.selectedLayout))
                ShellConfig.options.general.keyboardLayout = "us"
            root._applyNow()
        }
    }

    function apply() {
        if (!root._isKnownLayout(root.selectedLayout))
            ShellConfig.options.general.keyboardLayout = "us"
        root._applyNow()
        root._writeLua(root.selectedLayout)
    }

    function _applyNow() {
        _applyProc.command = "hyprctl dispatch setxkbmap " + root.selectedLayout
        _applyProc.running = true
    }

    function _writeLua(layout) {
        if (!_luaFileView.loaded) return
        var text = _luaFileView.text()
        var re = /kb_layout\s*=\s*"[^"]*"/
        if (!re.test(text)) return
        var updated = text.replace(re, 'kb_layout = "' + layout + '"')
        updated = updated.replace(/kb_variant\s*=\s*"[^"]*"/, 'kb_variant = ""')
        if (updated !== text)
            _luaFileView.setText(updated)
    }
}
