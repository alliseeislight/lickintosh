import QtQuick
import QtQuick.Layouts
import QtQuick.VectorImage
import QtQuick.Effects
import Quickshell
import qs.services
import qs.ui.topbar.statusarea.systemtray
import qs.ui.topbar.statusarea.volume
import qs.ui.topbar.statusarea.battery
import qs.ui.topbar.statusarea.bluetooth
import qs.ui.topbar.statusarea.wifi
import qs.ui.topbar.statusarea.clock

RowLayout {
    id: root
    spacing: 15
    signal toggleCC()
    signal toggleSpotlight()
    signal toggleAI()
    signal toggleNotifCenter()
    signal toggleWifi(int xPos)
    signal toggleBluetooth(int xPos)
    signal toggleBattery(int xPos)
    signal toggleVolume(int xPos)

    property var hostWindow: null
    property int notifUnreadCount: 0
    property real barWidth: 0
    property real otherWidth: 0

    function enabledFor(id) {
        var t = ShellConfig.options.topbar
        switch (id) {
        case "tray":          return t.showSystemTray
        case "bluetooth":     return t.showBluetooth
        case "wifi":          return t.showWifi
        case "spotlight":     return t.showSpotlight
        case "controlcenter": return t.showControlCenter
        case "ai":            return t.showAI
        case "clock":         return t.clockVisible
        default:              return true
        }
    }

    function componentFor(id) {
        switch (id) {
        case "tray":          return trayComp
        case "btdevices":     return btDevicesComp
        case "volume":        return volumeComp
        case "battery":       return batteryComp
        case "bluetooth":     return bluetoothComp
        case "wifi":          return wifiComp
        case "spotlight":     return spotlightComp
        case "controlcenter": return controlCenterComp
        case "ai":            return aiComp
        case "clock":         return clockComp
        default:              return null
        }
    }

    function recalcOther() {
        var w = 0
        var n = 0
        for (var i = 0; i < rep.count; i++) {
            var l = rep.itemAt(i)
            if (!l || !l.visible || l.statusId === "tray") continue
            w += l.implicitWidth
            n++
        }
        root.otherWidth = w + n * root.spacing
    }

    Repeater {
        id: rep
        model: StatusLayout.visibleIds
        onItemAdded: root.recalcOther()
        onItemRemoved: root.recalcOther()

        delegate: Loader {
            required property string modelData
            readonly property string statusId: modelData
            Layout.alignment: Qt.AlignVCenter
            sourceComponent: root.componentFor(modelData)
            visible: status === Loader.Ready && root.enabledFor(modelData) && implicitWidth > 0
            onImplicitWidthChanged: root.recalcOther()
            onVisibleChanged: root.recalcOther()
        }
    }

    Component {
        id: trayComp

        Item {
            implicitWidth:  systemTray.implicitWidth
            implicitHeight: systemTray.implicitHeight

            SystemTray {
                id: systemTray
                anchors.fill: parent
                hostWindow: root.hostWindow
                maxWidth: Math.max(60, root.barWidth / 2 - root.otherWidth - root.spacing)
            }
        }
    }

    Component {
        id: btDevicesComp

        Item {
            implicitWidth:  btDevices.implicitWidth
            implicitHeight: btDevices.implicitHeight

            BTDeviceTray {
                id: btDevices
                anchors.fill: parent
            }
        }
    }

    Component {
        id: volumeComp

        Item {
            implicitWidth:  volumeIcon.implicitWidth
            implicitHeight: volumeIcon.implicitHeight

            Volume {
                id: volumeIcon
                anchors.fill: parent
                onToggleVolume: (x) => root.toggleVolume(x)
            }
        }
    }

    Component {
        id: batteryComp

        Item {
            implicitWidth:  batteryIcon.visible ? batteryIcon.implicitWidth : 0
            implicitHeight: batteryIcon.implicitHeight

            Battery {
                id: batteryIcon
                anchors.fill: parent
                onToggleBattery: (x) => root.toggleBattery(x)
            }
        }
    }

    Component {
        id: bluetoothComp

        Item {
            implicitWidth:  btIcon.implicitWidth
            implicitHeight: btIcon.implicitHeight

            Bluetooth {
                id: btIcon
                anchors.fill: parent

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.toggleBluetooth(btIcon.mapToItem(null, btIcon.width, 0).x)
                }
            }
        }
    }

    Component {
        id: wifiComp

        Item {
            implicitWidth:  wifiIcon.implicitWidth
            implicitHeight: wifiIcon.implicitHeight

            Wifi {
                id: wifiIcon
                anchors.fill: parent

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.toggleWifi(wifiIcon.mapToItem(null, wifiIcon.width, 0).x)
                }
            }
        }
    }

    Component {
        id: spotlightComp

        Item {
            id: spotlightBtn
            implicitWidth: 16
            implicitHeight: 16

            property bool hovered: false

            VectorImage {
                anchors.fill: parent
                source: Qt.resolvedUrl(Quickshell.shellDir + "/assets/icons/search.svg")
                preferredRendererType: VectorImage.CurveRenderer
                layer.enabled: true
                layer.effect: MultiEffect {
                    colorization: 1
                    colorizationColor: spotlightBtn.hovered ? "#AAAAAA" : "#FFFFFF"
                }
            }

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onEntered: spotlightBtn.hovered = true
                onExited:  spotlightBtn.hovered = false
                onClicked: root.toggleSpotlight()
            }
        }
    }

    Component {
        id: controlCenterComp

        MouseArea {
            implicitWidth: 14
            implicitHeight: 14
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.toggleCC()

            VectorImage {
                anchors.centerIn: parent
                width: 14
                height: 14
                source: Qt.resolvedUrl(Quickshell.shellDir + "/assets/icons/control-center.svg")
                preferredRendererType: VectorImage.CurveRenderer
                layer.enabled: true
                layer.effect: MultiEffect {
                    colorization: 1
                    colorizationColor: parent.containsMouse ? "#AAAAAA" : "#FFFFFF"
                }
            }
        }
    }

    Component {
        id: aiComp

        Item {
            id: aiBtn
            implicitWidth: 16
            implicitHeight: 16

            property bool hovered: false

            VectorImage {
                anchors.fill: parent
                source: Qt.resolvedUrl(Quickshell.shellDir + "/assets/icons/ai.svg")
                preferredRendererType: VectorImage.CurveRenderer
            }

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onEntered: aiBtn.hovered = true
                onExited:  aiBtn.hovered = false
                onClicked: root.toggleAI()
            }
        }
    }

    Component {
        id: clockComp

        Item {
            id: _clockWrap
            implicitWidth:  _clock.implicitWidth + (_badge.visible ? _badge.width + 4 : 0)
            implicitHeight: _clock.implicitHeight

            Clock {
                id: _clock
            }

            Rectangle {
                id: _badge
                anchors.left:           _clock.right
                anchors.leftMargin:     4
                anchors.verticalCenter: _clock.verticalCenter
                width:   Math.max(16, _badgeTxt.implicitWidth + 8)
                height:  16
                radius:  8
                color:   "#FF453A"
                visible: root.notifUnreadCount > 0 && ShellConfig.options.topbar.clockBadgeVisible

                Text {
                    id: _badgeTxt
                    anchors.centerIn: parent
                    text:           root.notifUnreadCount > 99 ? "99+" : root.notifUnreadCount.toString()
                    font.pixelSize: 10
                    font.weight:    Font.Bold
                    font.family:    "SF Pro Text"
                    color:          "#fff"
                    renderType:     Text.NativeRendering
                }
            }

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                cursorShape:  Qt.PointingHandCursor
                onClicked:    root.toggleNotifCenter()
                onEntered:    _clock.color = Qt.rgba(1, 1, 1, 0.70)
                onExited:     _clock.color = "#FFFFFF"
            }
        }
    }
}
