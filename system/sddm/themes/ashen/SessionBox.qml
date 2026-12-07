import QtQuick 2.0

// Based on the SDDM ComboBox component (MIT, Abdurrahman AVCI),
// modified to open upwards with a rounded menu.
FocusScope {
    id: container
    width: 80; height: 30

    property color color: "white"
    property color borderColor: "#ababab"
    property color focusColor: "#266294"
    property color hoverColor: "#5692c4"
    property color menuColor: "white"
    property color textColor: "black"

    property int borderWidth: 1
    property int radius: 14
    property font font
    property alias model: listView.model
    property int index: 0
    property alias arrowIcon: arrowIcon.source

    property Component rowDelegate: defaultRowDelegate

    signal valueChanged(int id)

    readonly property int itemHeight: height - 2 * borderWidth
    readonly property int maxRows: 6
    readonly property int visibleRows: Math.min(listView.count, maxRows)

    Component {
        id: defaultRowDelegate
        Text {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 26
            verticalAlignment: Text.AlignVCenter
            color: container.textColor
            font: container.font

            text: parent.modelItem.name
        }
    }

    onFocusChanged: if (!container.activeFocus) close(false)

    Rectangle {
        id: main

        anchors.fill: parent

        radius: container.radius
        color: container.color
        border.color: container.borderColor
        border.width: container.borderWidth

        Behavior on border.color { ColorAnimation { duration: 100 } }

        states: [
            State {
                name: "hover"; when: mouseArea.containsMouse
                PropertyChanges { target: main; border.width: container.borderWidth; border.color: container.hoverColor }
            },
            State {
                name: "focus"; when: container.activeFocus && !mouseArea.containsMouse
                PropertyChanges { target: main; border.width: container.borderWidth; border.color: container.focusColor }
            }
        ]
    }

    Loader {
        id: topRow
        anchors.fill: parent
        focus: true
        clip: true

        sourceComponent: rowDelegate
        property variant modelItem
    }

    Image {
        id: arrowIcon
        anchors.right: parent.right
        anchors.rightMargin: 12
        anchors.verticalCenter: parent.verticalCenter
        width: 12
        height: 12
        rotation: dropDown.opened ? 180 : 0
        smooth: true
        fillMode: Image.PreserveAspectFit

        Behavior on rotation { NumberAnimation { duration: 120 } }
    }

    MouseArea {
        id: mouseArea
        anchors.fill: container

        cursorShape: Qt.PointingHandCursor

        hoverEnabled: true

        onEntered: if (main.state == "") main.state = "hover";
        onExited: if (main.state == "hover") main.state = "";
        onClicked: { container.focus = true; toggle() }
        onWheel: {
            if (wheel.angleDelta.y > 0)
                listView.decrementCurrentIndex()
            else
                listView.incrementCurrentIndex()
        }
    }

    Keys.onPressed: {
        if (event.key === Qt.Key_Up) {
            listView.decrementCurrentIndex()
        } else if (event.key === Qt.Key_Down) {
            if (event.modifiers !== Qt.AltModifier)
                listView.incrementCurrentIndex()
            else
                toggle()
        } else if (event.key === Qt.Key_Enter || event.key === Qt.Key_Return) {
            close(true)
        } else if (event.key === Qt.Key_Escape) {
            close(false)
        }
    }

    Rectangle {
        id: dropDown
        property bool opened: false

        width: container.width
        height: opened ? container.itemHeight * container.visibleRows + 12 : 0
        anchors.bottom: container.top
        anchors.bottomMargin: 6

        radius: container.radius
        color: container.menuColor
        border.color: container.borderColor
        border.width: opened ? 1 : 0

        clip: true
        visible: height > 0

        Behavior on height { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }

        Component {
            id: myDelegate

            Rectangle {
                width: listView.width; height: container.itemHeight
                radius: 10
                color: index === listView.currentIndex ? container.hoverColor : "transparent"

                Loader {
                    id: loader
                    anchors.fill: parent

                    sourceComponent: rowDelegate
                    property variant modelItem: model
                }

                property variant modelItem: model

                MouseArea {
                    id: delegateMouseArea
                    anchors.fill: parent

                    cursorShape: Qt.PointingHandCursor

                    hoverEnabled: true
                    onEntered: listView.currentIndex = index
                    onClicked: close(true)
                }
            }
        }

        ListView {
            id: listView
            anchors.fill: parent
            anchors.margins: 6
            spacing: 0
            clip: true
            delegate: myDelegate
        }
    }

    function toggle() {
        if (dropDown.opened)
            close(false)
        else
            open()
    }

    function open() {
        dropDown.opened = true
        listView.currentIndex = container.index
    }

    function close(update) {
        dropDown.opened = false

        if (update) {
            container.index = listView.currentIndex
            topRow.modelItem = listView.currentItem.modelItem
            valueChanged(listView.currentIndex)
        }
    }

    Component.onCompleted: {
        listView.currentIndex = container.index
        if (listView.currentItem)
            topRow.modelItem = listView.currentItem.modelItem
    }

    onIndexChanged: {
        listView.currentIndex = container.index
        if (listView.currentItem)
            topRow.modelItem = listView.currentItem.modelItem
    }

    onModelChanged: {
        listView.currentIndex = container.index
        if (listView.currentItem)
            topRow.modelItem = listView.currentItem.modelItem
    }
}
