pragma ComponentBehavior: Bound

import QtQuick
import qs.components
import qs.services

Item {
    id: fan

    property bool open: false
    property Item glassBackdrop: null

    readonly property real pillW: 270
    readonly property real pillH: 40
    readonly property real gap: 6
    readonly property real slotX: (width - fan.pillW) / 2
    readonly property real labelH: 18

    readonly property var modes: [
        { mode: "glass", label: "Liquid Glass", icon: "glass" },
        { mode: "light", label: "Clair", icon: "light" },
        { mode: "dark", label: "Sombre", icon: "dark" }
    ]

    readonly property var hyprItems: {
        var l = [{ id: "", label: I18n.tr("Aucun") }]
        var p = Theme.blurPresets
        for (var i = 0; i < p.length; i++)
            l.push({ id: p[i].id, label: I18n.tr(p[i].name) })
        return l
    }

    readonly property var waterItems: [
        { id: "calme", label: "Calme" },
        { id: "pluie", label: "Pluie" },
        { id: "cascade", label: "Cascade" },
        { id: "tourbillon", label: "Tourbillon" },
        { id: "lagon", label: "Lagon" }
    ]

    readonly property int total: 3 + fan.modes.length + fan.hyprItems.length + fan.waterItems.length

    property string openSec: ""
    property real waterK: fan.openSec === "water" ? 1 : 0
    property real hyprK: fan.openSec === "hypr" ? 1 : 0

    Behavior on waterK { NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }
    Behavior on hyprK { NumberAnimation { duration: 240; easing.type: Easing.OutCubic } }

    readonly property real unit: fan.pillH + fan.gap
    readonly property real halfW: (fan.pillW - fan.gap) / 2
    readonly property real labelAY: 6
    readonly property real modesY: fan.labelAY + fan.labelH + 8
    readonly property real labelBY: fan.modesY + fan.modes.length * fan.unit + 8
    readonly property real waterY: fan.labelBY + fan.labelH + 8
    readonly property real labelCY: fan.waterY + fan.waterK * Math.ceil(fan.waterItems.length / 2) * fan.unit + 4
    readonly property real hyprY: fan.labelCY + fan.labelH + 8
    readonly property real contentH: fan.hyprY + fan.hyprK * fan.hyprItems.length * fan.unit + 8

    readonly property real stagger: 45
    readonly property real itemDur: 460
    readonly property real span: (fan.total - 1) * fan.stagger + fan.itemDur

    property real prog: 0

    NumberAnimation {
        id: progAnim
        target: fan
        property: "prog"
        easing.type: Easing.Linear
    }

    onOpenChanged: {
        if (fan.open)
            fan.openSec = Theme.waterStyle !== "" ? "water" : (Theme.compositorBlur ? "hypr" : "")
        progAnim.stop()
        progAnim.from = fan.prog
        progAnim.to = fan.open ? 1 : 0
        progAnim.duration = Math.max(1, Math.abs(progAnim.to - fan.prog) * fan.span * (fan.open ? 1 : 0.55))
        progAnim.start()
    }

    function toggle(sec) {
        fan.openSec = fan.openSec === sec ? "" : sec
    }

    component Header: Item {
        id: head
        property string sec: ""
        property string text: ""
        readonly property bool opened: fan.openSec === head.sec
        anchors.fill: parent

        CFText {
            x: 6
            text: head.text
            font.pixelSize: 13
            font.weight: Font.Bold
            color: Theme.ink(parent, true)
        }

        CFText {
            anchors.right: parent.right
            anchors.rightMargin: 8
            text: "›"
            font.pixelSize: 15
            gray: true
            rotation: head.opened ? 90 : 0
            Behavior on rotation { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: fan.toggle(head.sec)
        }
    }

    component Drop: Item {
        id: drop
        property int order: 0
        property real targetY: 0
        property real showK: 1
        readonly property real raw: Math.max(0, Math.min(1, (fan.prog * fan.span - drop.order * fan.stagger) / fan.itemDur))
        readonly property real t: 1 - Math.pow(1 - drop.raw, 3)
        x: fan.slotX
        y: drop.targetY - 34 * (1 - drop.t)
        width: fan.pillW
        opacity: Math.max(0, Math.min(1, drop.t * 1.6)) * drop.showK
        scale: 0.94 + 0.06 * drop.t
        visible: drop.t > 0.002 && drop.showK > 0.01
    }

    Drop {
        order: 0
        targetY: fan.labelAY
        height: fan.labelH

        CFText {
            x: 6
            text: I18n.tr("Appearance")
            font.pixelSize: 13
            font.weight: Font.Bold
            color: Theme.ink(parent, true)
        }
    }

    Repeater {
        model: fan.modes

        delegate: Drop {
            id: modeDrop
            required property var modelData
            required property int index
            order: 1 + modeDrop.index
            targetY: fan.modesY + modeDrop.index * (fan.pillH + fan.gap)
            height: fan.pillH

            ThemePill {
                anchors.fill: parent
                glassBackdrop: fan.glassBackdrop
                label: I18n.tr(modeDrop.modelData.label)
                icon: modeDrop.modelData.icon
                picked: Theme.mode === modeDrop.modelData.mode
                onActivated: Theme.setMode(modeDrop.modelData.mode)
            }
        }
    }

    Drop {
        order: 1 + fan.modes.length
        targetY: fan.labelBY
        height: fan.labelH

        Header {
            sec: "water"
            text: I18n.tr("Poséidon")
        }
    }

    Repeater {
        model: fan.waterItems

        delegate: Drop {
            id: waterDrop
            required property var modelData
            required property int index
            order: 2 + fan.modes.length + waterDrop.index
            showK: fan.waterK
            targetY: fan.waterY + Math.floor(waterDrop.index / 2) * fan.unit * fan.waterK
            x: fan.slotX + (waterDrop.index % 2) * (fan.halfW + fan.gap)
            width: fan.halfW
            height: fan.pillH

            ThemePill {
                anchors.fill: parent
                glassBackdrop: fan.glassBackdrop
                label: I18n.tr(waterDrop.modelData.label)
                picked: Theme.waterStyle === waterDrop.modelData.id
                onActivated: {
                    if (Theme.compositorBlur)
                        Theme.setBlurPreset("")
                    if (Theme.mode !== "glass")
                        Theme.setMode("glass")
                    ShellConfig.options.glass.waterStyle = Theme.waterStyle === waterDrop.modelData.id ? "" : waterDrop.modelData.id
                }
            }
        }
    }

    Drop {
        order: 2 + fan.modes.length + fan.waterItems.length
        targetY: fan.labelCY
        height: fan.labelH

        Header {
            sec: "hypr"
            text: I18n.tr("Thème de flou Hyprland")
        }
    }

    Repeater {
        model: fan.hyprItems

        delegate: Drop {
            id: hyprDrop
            required property var modelData
            required property int index
            order: 3 + fan.modes.length + fan.waterItems.length + hyprDrop.index
            showK: fan.hyprK
            targetY: fan.hyprY + hyprDrop.index * fan.unit * fan.hyprK
            height: fan.pillH

            ThemePill {
                anchors.fill: parent
                glassBackdrop: fan.glassBackdrop
                label: hyprDrop.modelData.label
                picked: hyprDrop.modelData.id === "" ? !Theme.compositorBlur : Theme.blurPreset === hyprDrop.modelData.id
                onActivated: Theme.setBlurPreset(hyprDrop.modelData.id)
            }
        }
    }
}
