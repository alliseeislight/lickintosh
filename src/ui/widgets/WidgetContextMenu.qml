import QtQuick
import qs.services
import qs.components

Item {
    id: root

    property var entries: []
    property var subEntries: []
    property var subThumbs: []   // lickintosh-grid
    property real subY: 0
    readonly property int rowHeight: 26
    readonly property int separatorHeight: 9
    signal chosen(string action)

    anchors.fill: parent
    visible: false
    z: 1000

    function heightOf(list) {
        var h = 12
        for (var i = 0; i < list.length; i++) h += list[i].separator ? root.separatorHeight : root.rowHeight
        return h
    }

    function openAt(px, py, list) {
        root.subEntries = []
        root.subThumbs = []
        root.entries = list
        panel.x = Math.max(8, Math.min(px, root.width - panel.width - 8))
        panel.y = Math.max(8, Math.min(py, root.height - root.heightOf(list) - 8))
        root.visible = true
    }

    function pick(action) {

        root.close()

        root.chosen(action)

    }


    function close() {

        root.visible = false

        root.subEntries = []

        root.subThumbs = []
    }

    component MenuPanel: Rectangle {
        id: menuPanel

        property var items: []
        signal picked(string action)
        signal rowHovered(var item, real rowY)

        width: 210
        height: root.heightOf(menuPanel.items)
        radius: 12
        color: Qt.rgba(0.16, 0.16, 0.18, 0.97)
        border.width: 1
        border.color: Qt.rgba(1, 1, 1, 0.12)

        Column {
            x: 6
            y: 6
            width: parent.width - 12

            Repeater {
                model: menuPanel.items

                delegate: Item {
                    id: row
                    required property var modelData

                    readonly property bool isSeparator: row.modelData.separator === true
                    readonly property bool isDisabled: row.modelData.disabled === true
                    readonly property bool hasChildren: row.modelData.children !== undefined || row.modelData.thumbs !== undefined

                    width: parent.width
                    height: row.isSeparator ? root.separatorHeight : root.rowHeight

                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.leftMargin: 4
                        anchors.rightMargin: 4
                        height: 1
                        color: Qt.rgba(1, 1, 1, 0.12)
                        visible: row.isSeparator
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: 6
                        color: Theme.accent
                        visible: !row.isSeparator && !row.isDisabled && area.containsMouse
                    }

                    Text {
                        anchors.left: parent.left
                        anchors.leftMargin: 8
                        anchors.verticalCenter: parent.verticalCenter
                        visible: row.modelData.checked === true
                        text: "✓"
                        color: "#ffffff"
                        font.pixelSize: 12
                        font.family: "SF Pro Text"
                        renderType: Text.NativeRendering
                    }

                    Text {
                        anchors.left: parent.left
                        anchors.leftMargin: row.modelData.checkable === true ? 26 : 10
                        anchors.right: parent.right
                        anchors.rightMargin: 26
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !row.isSeparator
                        text: row.modelData.label !== undefined ? row.modelData.label : ""
                        elide: Text.ElideRight
                        color: row.isDisabled ? Qt.rgba(1, 1, 1, 0.35) : (row.modelData.danger === true && !area.containsMouse ? "#ff6961" : "#ffffff")
                        font.pixelSize: 13
                        font.family: "SF Pro Text"
                        renderType: Text.NativeRendering
                    }

                    Text {
                        anchors.right: parent.right
                        anchors.rightMargin: 10
                        anchors.verticalCenter: parent.verticalCenter
                        visible: row.hasChildren
                        text: "›"
                        color: "#ffffff"
                        font.pixelSize: 16
                        font.family: "SF Pro Text"
                        renderType: Text.NativeRendering
                    }

                    MouseArea {
                        id: area
                        anchors.fill: parent
                        hoverEnabled: true
                        enabled: !row.isSeparator
                        onEntered: menuPanel.rowHovered(row.modelData, row.y)
                        onClicked: {
                            if (row.isDisabled || row.hasChildren) return
                            menuPanel.picked(row.modelData.action)
                        }
                    }
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onPressed: root.close()
    }

    MenuPanel {
        id: panel
        items: root.entries
        onPicked: function(action) {
            root.close()
            root.chosen(action)
        }
        onRowHovered: function(item, rowY) {
            root.subEntries = item.children !== undefined ? item.children : []
            root.subThumbs = item.thumbs !== undefined ? item.thumbs : []
            root.subY = panel.y + 6 + rowY
        }
    }

    MenuPanel {
        id: subPanel
        visible: root.subEntries.length > 0
        items: root.subEntries
        x: panel.x + panel.width + subPanel.width + 8 > root.width ? panel.x - subPanel.width + 2 : panel.x + panel.width - 2
        y: Math.max(8, Math.min(root.subY, root.height - subPanel.height - 8))
        onPicked: function(action) {
            root.close()
            root.chosen(action)
        }
    }

    // lickintosh-grid
    Rectangle {
        id: thumbPanel
        visible: root.subThumbs.length > 0
        readonly property int cols: 4
        readonly property int cell: 96
        readonly property int rowsShown: Math.min(Math.ceil(root.subThumbs.length / thumbPanel.cols), 4)
        width: 8 + thumbPanel.cols * thumbPanel.cell + 16
        height: 38 + thumbPanel.rowsShown * thumbPanel.cell + 10
        radius: 16
        color: Qt.rgba(0.13, 0.13, 0.15, 0.96)
        border.width: 1
        border.color: Qt.rgba(1, 1, 1, 0.10)
        x: panel.x + panel.width + thumbPanel.width + 8 > root.width ? panel.x - thumbPanel.width + 2 : panel.x + panel.width - 2
        y: Math.max(8, Math.min(root.subY, root.height - thumbPanel.height - 8))

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
        }

        Item {
            id: thumbHdr
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            height: 38

            Text {
                anchors.left: parent.left
                anchors.leftMargin: 16
                anchors.verticalCenter: parent.verticalCenter
                text: "Choose an image"
                color: Qt.rgba(1, 1, 1, 0.92)
                font.pixelSize: 13
                font.weight: Font.DemiBold
                font.family: "SF Pro Text"
                renderType: Text.NativeRendering
            }

            Text {
                anchors.right: parent.right
                anchors.rightMargin: 16
                anchors.verticalCenter: parent.verticalCenter
                text: root.subThumbs.length
                color: Qt.rgba(1, 1, 1, 0.42)
                font.pixelSize: 12
                font.family: "SF Pro Text"
                renderType: Text.NativeRendering
            }
        }

        GridView {
            id: thumbGrid
            anchors.top: thumbHdr.bottom
            anchors.left: parent.left
            anchors.leftMargin: 8
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 10
            width: thumbPanel.cols * thumbPanel.cell
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            cellWidth: thumbPanel.cell
            cellHeight: thumbPanel.cell
            model: root.subThumbs

            delegate: Item {
                id: tcell
                required property var modelData
                readonly property string src: "file://" + encodeURI(String(tcell.modelData.path)).replace(/#/g, "%23").replace(/\?/g, "%3F")
                readonly property bool hot: tma.containsMouse
                width: thumbPanel.cell
                height: thumbPanel.cell

                Item {
                    anchors.fill: parent
                    anchors.margins: 5
                    scale: tcell.hot ? 1.05 : 1
                    Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }

                    CFClippingRect {
                        anchors.fill: parent
                        radius: 10
                        color: Qt.rgba(1, 1, 1, 0.06)

                        Image {
                            id: thumbImg
                            anchors.fill: parent
                            source: tcell.src
                            sourceSize: Qt.size(220, 220)
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            cache: false
                            opacity: thumbImg.status === Image.Ready ? 1 : 0
                            Behavior on opacity { NumberAnimation { duration: 220 } }
                        }

                        Rectangle {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            height: 22
                            color: Qt.rgba(0, 0, 0, 0.55)
                            opacity: tcell.hot ? 1 : 0
                            Behavior on opacity { NumberAnimation { duration: 120 } }

                            Text {
                                anchors.fill: parent
                                anchors.leftMargin: 6
                                anchors.rightMargin: 6
                                verticalAlignment: Text.AlignVCenter
                                text: tcell.modelData.label !== undefined ? tcell.modelData.label : ""
                                elide: Text.ElideMiddle
                                color: "#ffffff"
                                font.pixelSize: 10
                                font.family: "SF Pro Text"
                                renderType: Text.NativeRendering
                            }
                        }
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: 10
                        color: "transparent"
                        border.width: tcell.modelData.checked === true ? 2 : 0
                        border.color: Theme.accent
                    }

                    Rectangle {
                        visible: tcell.modelData.checked === true
                        anchors.top: parent.top
                        anchors.right: parent.right
                        anchors.margins: 5
                        width: 18
                        height: 18
                        radius: 9
                        color: Theme.accent

                        Text {
                            anchors.centerIn: parent
                            text: "✓"
                            color: "#ffffff"
                            font.pixelSize: 11
                            font.family: "SF Pro Text"
                            renderType: Text.NativeRendering
                        }
                    }
                }

                MouseArea {
                    id: tma
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.pick(tcell.modelData.action)
                }
            }
        }

        Item {
            id: thumbSb
            anchors.top: thumbGrid.top
            anchors.bottom: thumbGrid.bottom
            anchors.right: parent.right
            anchors.rightMargin: 5
            width: 6
            visible: thumbGrid.contentHeight > thumbGrid.height + 1
            opacity: (thumbSbMa.containsMouse || thumbSbMa.pressed || thumbGrid.moving) ? 1 : 0.4
            Behavior on opacity { NumberAnimation { duration: 150 } }

            Rectangle {
                anchors.fill: parent
                radius: 3
                color: Qt.rgba(1, 1, 1, 0.08)
            }

            Rectangle {
                id: thumbSbHandle
                width: parent.width
                radius: 3
                color: Qt.rgba(1, 1, 1, 0.6)
                height: Math.max(36, thumbSb.height * thumbGrid.height / Math.max(1, thumbGrid.contentHeight))
                y: (thumbGrid.contentHeight - thumbGrid.height) > 0
                   ? (thumbGrid.contentY / (thumbGrid.contentHeight - thumbGrid.height)) * (thumbSb.height - thumbSbHandle.height)
                   : 0
            }

            MouseArea {
                id: thumbSbMa
                anchors.fill: parent
                anchors.leftMargin: -6
                anchors.rightMargin: -4
                hoverEnabled: true

                function setFrom(my) {
                    var span = thumbSb.height - thumbSbHandle.height
                    if (span <= 0) return
                    var f = Math.max(0, Math.min(1, (my - thumbSbHandle.height / 2) / span))
                    thumbGrid.contentY = f * (thumbGrid.contentHeight - thumbGrid.height)
                }
                onPressed: function(m) { thumbSbMa.setFrom(m.y) }
                onPositionChanged: function(m) { if (thumbSbMa.pressed) thumbSbMa.setFrom(m.y) }
            }
        }
    }
}
