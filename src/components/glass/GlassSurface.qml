import QtQuick

Item {
    id: root

    property Item backdrop: null
    property real cornerRadius: 20.0
    property bool autoDarken: true

    readonly property bool watery: backdrop !== null && backdrop.water !== undefined && backdrop.water !== null

    Loader {
        anchors.fill: parent
        sourceComponent: root.watery ? waterComponent : tahoeComponent
    }

    Component {
        id: tahoeComponent

        TahoeGlass {
            backdrop: root.backdrop
            cornerRadius: root.cornerRadius
            autoDarken: root.autoDarken
        }
    }

    Component {
        id: waterComponent

        WaterGlass {
            backdrop: root.backdrop
            cornerRadius: root.cornerRadius
            autoDarken: root.autoDarken
        }
    }
}
