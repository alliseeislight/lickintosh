import QtQuick
import QtQuick.Effects
import QtQuick.VectorImage
import Quickshell
import Quickshell.Bluetooth
import qs.services

Item {
    id: root

    property int iconSize: 14
    property color color: BarStyle.barInk
    property var adapter: Bluetooth.defaultAdapter
    property bool bluetoothOn: adapter ? adapter.enabled : false

    implicitWidth: iconSize
    implicitHeight: iconSize

    VectorImage {
        source: Qt.resolvedUrl(Quickshell.shellDir + "/assets/icons/bluetooth/bluetooth.svg")
        width: root.iconSize
        height: root.iconSize
        anchors.centerIn: parent
        preferredRendererType: VectorImage.CurveRenderer
        opacity: bluetoothOn ? 1.0 : 0.4
        layer.enabled: true
        layer.effect: MultiEffect {
            colorization: 1
            colorizationColor: root.color
        }
    }
}
