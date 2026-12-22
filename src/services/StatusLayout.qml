pragma Singleton

import QtQuick
import Quickshell
import "StatusOrder.js" as O

Singleton {
    id: root

    readonly property var ids: O.DEFAULT_ORDER
    readonly property var order: O.normalize(ShellConfig.options.topbar.statusOrder)
    readonly property var visibleIds: O.visibleOrder(ShellConfig.options.topbar.statusOrder, ShellConfig.options.topbar.statusHidden)

    function isHidden(id) {
        return O.isHidden(ShellConfig.options.topbar.statusHidden, id)
    }

    function setHidden(id, hide) {
        ShellConfig.options.topbar.statusHidden = O.toggleHidden(ShellConfig.options.topbar.statusHidden, id, hide)
    }

    function move(id, delta) {
        ShellConfig.options.topbar.statusOrder = O.move(ShellConfig.options.topbar.statusOrder, id, delta)
    }

    function reset() {
        ShellConfig.options.topbar.statusOrder = []
        ShellConfig.options.topbar.statusHidden = []
    }

    function trayIsHidden(id) {
        return O.isHidden(ShellConfig.options.topbar.trayHidden, id)
    }

    function setTrayHidden(id, hide) {
        ShellConfig.options.topbar.trayHidden = O.toggleHidden(ShellConfig.options.topbar.trayHidden, id, hide)
    }
}
