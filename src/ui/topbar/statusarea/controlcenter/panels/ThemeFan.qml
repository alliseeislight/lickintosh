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

    readonly property real labelAY: 6
    readonly property real modesY: fan.labelAY + fan.labelH + 8
    readonly property real labelBY: fan.modesY + fan.modes.length * (fan.pillH + fan.gap) + 8
    readonly property real hyprY: fan.labelBY + fan.labelH + 8
    readonly property real labelCY: fan.hyprY + fan.hyprItems.length * (fan.pillH + fan.gap) + 4
    readonly property real waterY: fan.labelCY + fan.labelH + 8
    readonly property real halfW: (fan.pillW - fan.gap) / 2
    readonly property real contentH: fan.waterY + Math.ceil(fan.waterItems.length / 2) * (fan.pillH + fan.gap) + 8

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
        progAnim.stop()
        progAnim.from = fan.prog
        progAnim.to = fan.open ? 1 : 0
        progAnim.duration = Math.max(1, Math.abs(progAnim.to - fan.prog) * fan.span * (fan.open ? 1 : 0.55))
        progAnim.start()
    }

    component Drop: Item {
        id: drop
        property int order: 0
        property real targetY: 0
        readonly property real raw: Math.max(0, Math.min(1, (fan.prog * fan.span - drop.order * fan.stagger) / fan.itemDur))
        readonly property real t: 1 - Math.pow(1 - drop.raw, 3)
        x: fan.slotX
        y: drop.targetY - 34 * (1 - drop.t)
        width: fan.pillW
        opacity: Math.max(0, Math.min(1, drop.t * 1.6))
        scale: 0.94 + 0.06 * drop.t
        visible: drop.t > 0.002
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

        CFText {
            x: 6
            text: I18n.tr("Thème de flou Hyprland")
            font.pixelSize: 13
            font.weight: Font.Bold
            color: Theme.ink(parent, true)
        }
    }

    Repeater {
        model: fan.hyprItems

        delegate: Drop {
            id: hyprDrop
            required property var modelData
            required property int index
            order: 2 + fan.modes.length + hyprDrop.index
            targetY: fan.hyprY + hyprDrop.index * (fan.pillH + fan.gap)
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

    Drop {
        order: 2 + fan.modes.length + fan.hyprItems.length
        targetY: fan.labelCY
        height: fan.labelH

        CFText {
            x: 6
            text: I18n.tr("Verre d'eau")
            font.pixelSize: 13
            font.weight: Font.Bold
            color: Theme.ink(parent, true)
        }
    }

    Repeater {
        model: fan.waterItems

        delegate: Drop {
            id: waterDrop
            required property var modelData
            required property int index
            order: 3 + fan.modes.length + fan.hyprItems.length + waterDrop.index
            targetY: fan.waterY + Math.floor(waterDrop.index / 2) * (fan.pillH + fan.gap)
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
}
