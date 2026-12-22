import QtQuick
import QtQuick.Layouts
import QtQuick.VectorImage
import QtQuick.Effects
import Quickshell
import Quickshell.Io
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
        case "keyboard":      return keyboardComp
        case "vpn":           return vpnComp
        case "weather":       return weatherComp
        case "focus":         return focusComp
        case "nowplaying":    return nowPlayingComp
        case "record":        return recordComp
        case "mirror":        return mirrorComp
        default:              return id.indexOf("qc:") === 0 ? controlComp : null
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
            onLoaded: {
                if (item && item.qcId !== undefined) item.qcId = statusId.slice(3)
            }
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

    Component {
        id: keyboardComp

        Item {
            implicitWidth: _kbText.implicitWidth
            implicitHeight: 16

            Text {
                id: _kbText
                anchors.centerIn: parent
                text: KeyboardState.selectedLayout.toUpperCase()
                font.pixelSize: 12
                font.weight: Font.DemiBold
                font.family: "SF Pro Text"
                color: "#FFFFFF"
                renderType: Text.NativeRendering
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    var opts = KeyboardState.layoutOptions
                    var idx = 0
                    for (var i = 0; i < opts.length; i++) {
                        if (opts[i].id === KeyboardState.selectedLayout) idx = i
                    }
                    ShellConfig.options.general.keyboardLayout = opts[(idx + 1) % opts.length].id
                    KeyboardState.apply()
                }
            }
        }
    }

    Component {
        id: vpnComp

        Item {
            id: _vpn
            property bool active: false
            implicitWidth: _vpn.active ? 14 : 0
            implicitHeight: 14

            StatusGlyph {
                anchors.centerIn: parent
                visible: _vpn.active
                icon: "notch/shield.svg"
                size: 14
            }

            Process {
                id: _vpnProbe
                command: ["sh", "-c", "command -v nmcli >/dev/null 2>&1 && nmcli -t -f TYPE,STATE connection show --active | grep -Eq '^(vpn|wireguard):'"]
                onExited: (code) => _vpn.active = (code === 0)
            }

            Timer {
                interval: 10000
                repeat: true
                running: true
                triggeredOnStart: true
                onTriggered: if (!_vpnProbe.running) _vpnProbe.running = true
            }
        }
    }

    Component {
        id: weatherComp

        Item {
            implicitWidth: WeatherState.available ? _wText.implicitWidth : 0
            implicitHeight: 16

            Text {
                id: _wText
                anchors.centerIn: parent
                text: Math.round(WeatherState.tempC) + "°"
                font.pixelSize: 13
                font.family: "SF Pro Text"
                color: "#FFFFFF"
                renderType: Text.NativeRendering
            }
        }
    }

    Component {
        id: focusComp

        Item {
            implicitWidth: NotchState.focusActive ? 14 : 0
            implicitHeight: 14

            StatusGlyph {
                anchors.centerIn: parent
                visible: NotchState.focusActive
                icon: "dnd.svg"
                size: 14
            }
        }
    }

    Component {
        id: nowPlayingComp

        Item {
            id: _np
            implicitWidth: MprisState.hasPlayer ? Math.min(170, _npText.implicitWidth + 20) : 0
            implicitHeight: 16
            clip: true

            StatusGlyph {
                id: _npIcon
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                icon: "notch/music.svg"
                size: 13
                color: MprisState.isPlaying ? "#FFFFFF" : "#AAAAAA"
            }

            Text {
                id: _npText
                anchors.left: _npIcon.right
                anchors.leftMargin: 6
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, 150)
                elide: Text.ElideRight
                text: MprisState.trackTitle
                font.pixelSize: 12
                font.family: "SF Pro Text"
                color: MprisState.isPlaying ? "#FFFFFF" : "#AAAAAA"
                renderType: Text.NativeRendering
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: MprisState.togglePlaying()
            }
        }
    }

    Component {
        id: mirrorComp

        Item {
            id: _mir
            property bool active: false
            implicitWidth: _mir.active ? 14 : 0
            implicitHeight: 14

            StatusGlyph {
                anchors.centerIn: parent
                visible: _mir.active
                icon: "notch/monitor.svg"
                size: 14
            }

            Process {
                id: _mirProbe
                command: ["sh", "-c", "command -v hyprctl >/dev/null 2>&1 && hyprctl monitors -j 2>/dev/null | grep '\"mirrorOf\"' | grep -vq 'none'"]
                onExited: (code) => _mir.active = (code === 0)
            }

            Timer {
                interval: 8000
                repeat: true
                running: true
                triggeredOnStart: true
                onTriggered: if (!_mirProbe.running) _mirProbe.running = true
            }
        }
    }

    Component {
        id: recordComp

        Item {
            implicitWidth: ScreenshotState.recording ? _recRow.implicitWidth : 0
            implicitHeight: 16

            Row {
                id: _recRow
                anchors.verticalCenter: parent.verticalCenter
                spacing: 5
                visible: ScreenshotState.recording

                Rectangle {
                    width: 8
                    height: 8
                    radius: 4
                    color: "#FF453A"
                    anchors.verticalCenter: parent.verticalCenter
                }

                Text {
                    text: I18n.tr("Arrêter")
                    font.pixelSize: 12
                    font.family: "SF Pro Text"
                    color: "#FFFFFF"
                    renderType: Text.NativeRendering
                }
            }

            MouseArea {
                anchors.fill: parent
                enabled: ScreenshotState.recording
                cursorShape: Qt.PointingHandCursor
                onClicked: ScreenshotState.stopRecording()
            }
        }
    }

    Component {
        id: controlComp

        Item {
            id: _qc
            property string qcId: ""
            readonly property bool usable: _qc.qcId !== "" && QuickControls.available(_qc.qcId)
            implicitWidth: _qc.usable ? 16 : 0
            implicitHeight: 16

            StatusGlyph {
                anchors.centerIn: parent
                visible: _qc.usable
                icon: QuickControls.iconOf(_qc.qcId)
                size: 15
                color: QuickControls.isOn(_qc.qcId) ? "#0a84ff" : "#FFFFFF"
            }

            MouseArea {
                anchors.fill: parent
                enabled: _qc.usable
                cursorShape: Qt.PointingHandCursor
                onClicked: QuickControls.activate(_qc.qcId)
            }
        }
    }
}
