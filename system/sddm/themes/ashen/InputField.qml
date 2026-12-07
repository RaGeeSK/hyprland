import QtQuick 2.15

FocusScope {
    id: field
    width: 80
    height: 38

    property alias text: input.text
    property alias echoMode: input.echoMode
    property alias font: input.font
    property alias color: input.color

    signal accepted()

    Rectangle {
        anchors.fill: parent
        radius: 14
        color: "#191919"
        border.width: 1
        border.color: field.activeFocus ? "#df6464" : "#323232"

        TextInput {
            id: input
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 14
            verticalAlignment: TextInput.AlignVCenter
            horizontalAlignment: TextInput.AlignHCenter
            color: "#b4b4b4"
            selectionColor: "#df6464"
            selectedTextColor: "#0e1116"
            passwordCharacter: "\u25cf"
            clip: true
            focus: true

            Keys.onPressed: {
                if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                    field.accepted()
                    event.accepted = true
                }
            }
        }
    }
}
