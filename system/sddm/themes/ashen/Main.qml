import QtQuick 2.15
import SddmComponents 2.0

Rectangle {
    id: root
    width: 1920
    height: 1080
    color: "#0e1116"

    property string mono: "JetBrainsMono Nerd Font"
    property int sessionIndex: session.index
    property int userIndex: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property string userName: userModel.lastUser
    property date now: new Date()

    function doLogin() {
        errorMessage.text = ""
        sddm.login(userName, password.text, sessionIndex)
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: root.now = new Date()
    }

    TextConstants { id: textConstants }

    Image {
        anchors.fill: parent
        source: "background.jpg"
        fillMode: Image.PreserveAspectCrop
        asynchronous: false
    }

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(0.055, 0.067, 0.086, 0.35) }
            GradientStop { position: 1.0; color: Qt.rgba(0.055, 0.067, 0.086, 0.78) }
        }
    }

    Column {
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.margins: 64
        spacing: 2

        Text {
            text: Qt.formatTime(root.now, "HH:mm")
            color: "#b4b4b4"
            font.family: root.mono
            font.pixelSize: 58
            font.weight: Font.Light
        }

        Text {
            text: Qt.formatDate(root.now, "dddd, d MMMM")
            color: "#737373"
            font.family: root.mono
            font.pixelSize: 14
        }
    }

    Rectangle {
        id: card
        anchors.centerIn: parent
        width: 380
        height: form.implicitHeight + 56
        radius: 20
        color: Qt.rgba(0.055, 0.067, 0.086, 0.86)
        border.color: Qt.rgba(1, 1, 1, 0.08)
        border.width: 1

        Column {
            id: form
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.margins: 28
            spacing: 10

            Text {
                width: parent.width
                text: sddm.hostName.length > 0 ? sddm.hostName : "Welcome"
                color: "#df6464"
                font.family: root.mono
                font.pixelSize: 20
                font.bold: true
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
            }

            Text {
                width: parent.width
                text: "Sign in to continue"
                color: "#737373"
                font.family: root.mono
                font.pixelSize: 11
                horizontalAlignment: Text.AlignHCenter
                bottomPadding: 8
            }

            Text {
                text: "USER"
                color: "#737373"
                font.family: root.mono
                font.pixelSize: 10
                font.bold: true
                font.letterSpacing: 1
            }

            Row {
                id: userRow
                width: parent.width
                spacing: 8

                Repeater {
                    model: userModel

                    delegate: Rectangle {
                        width: Math.max(0, (userRow.width - userRow.spacing * Math.max(userModel.count - 1, 0)) / Math.max(userModel.count, 1))
                        height: 38
                        radius: 14
                        color: index === root.userIndex ? "#212121" : "transparent"
                        border.width: 1
                        border.color: index === root.userIndex ? "#df6464" : "#323232"

                        Text {
                            anchors.centerIn: parent
                            width: parent.width - 16
                            text: model.name
                            color: index === root.userIndex ? "#b4b4b4" : "#737373"
                            font.family: root.mono
                            font.pixelSize: 12
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                root.userIndex = index
                                root.userName = model.name
                                password.text = ""
                                password.focus = true
                            }
                        }

                        Component.onCompleted: {
                            if (index === root.userIndex && root.userName === "")
                                root.userName = model.name
                        }
                    }
                }
            }

            Text {
                text: "PASSWORD"
                color: "#737373"
                font.family: root.mono
                font.pixelSize: 10
                font.bold: true
                font.letterSpacing: 1
                topPadding: 4
            }

            InputField {
                id: password
                width: parent.width
                height: 38
                echoMode: TextInput.Password
                font.family: root.mono
                font.pixelSize: 13

                KeyNavigation.tab: loginButton
                onAccepted: doLogin()
            }

            Rectangle {
                id: loginButton
                width: parent.width
                height: 40
                radius: 14
                color: loginArea.pressed ? "#c75454"
                     : loginArea.containsMouse ? "#e87f7f"
                     : "#df6464"

                KeyNavigation.backtab: password

                Keys.onPressed: {
                    if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                        doLogin()
                        event.accepted = true
                    }
                }

                Text {
                    anchors.centerIn: parent
                    text: "Log in"
                    color: "#0e1116"
                    font.family: root.mono
                    font.pixelSize: 13
                    font.bold: true
                }

                MouseArea {
                    id: loginArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: doLogin()
                }
            }

            Text {
                id: errorMessage
                width: parent.width
                height: 14
                text: ""
                color: "#c53030"
                font.family: root.mono
                font.pixelSize: 11
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
            }
        }
    }

    Column {
        anchors.left: parent.left
        anchors.bottom: parent.bottom
        anchors.margins: 40
        spacing: 6

        Text {
            text: "SESSION"
            color: "#737373"
            font.family: root.mono
            font.pixelSize: 10
            font.bold: true
            font.letterSpacing: 1
            leftPadding: 14
        }

        SessionBox {
            id: session
            width: 220
            height: 38
            radius: 14
            color: "#191919"
            borderColor: "#323232"
            focusColor: "#df6464"
            hoverColor: "#535353"
            menuColor: "#191919"
            textColor: "#b4b4b4"
            arrowIcon: "chevron-down.png"
            borderWidth: 1
            font.family: root.mono
            font.pixelSize: 12
            model: sessionModel
            index: sessionModel.lastIndex
            KeyNavigation.tab: password
        }
    }

    Rectangle {
        id: powerBar
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: 40
        width: powerRow.implicitWidth + 32
        height: 36
        radius: 18
        color: Qt.rgba(0.055, 0.067, 0.086, 0.55)
        border.color: Qt.rgba(1, 1, 1, 0.06)
        border.width: 1
        visible: sddm.canSuspend || sddm.canReboot || sddm.canPowerOff

        Row {
            id: powerRow
            anchors.centerIn: parent
            spacing: 20

            Text {
                visible: sddm.canSuspend
                text: "Sleep"
                color: powerMouse.containsMouse ? "#df6464" : "#949494"
                font.family: root.mono
                font.pixelSize: 12

                MouseArea {
                    id: powerMouse
                    anchors.fill: parent
                    anchors.margins: -8
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sddm.suspend()
                }
            }

            Text {
                visible: sddm.canReboot
                text: "Restart"
                color: rebootMouse.containsMouse ? "#df6464" : "#949494"
                font.family: root.mono
                font.pixelSize: 12

                MouseArea {
                    id: rebootMouse
                    anchors.fill: parent
                    anchors.margins: -8
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sddm.reboot()
                }
            }

            Text {
                visible: sddm.canPowerOff
                text: "Shut down"
                color: shutdownMouse.containsMouse ? "#df6464" : "#949494"
                font.family: root.mono
                font.pixelSize: 12

                MouseArea {
                    id: shutdownMouse
                    anchors.fill: parent
                    anchors.margins: -8
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sddm.powerOff()
                }
            }
        }
    }

    Connections {
        target: sddm

        onLoginSucceeded: {
            errorMessage.text = ""
        }

        onLoginFailed: {
            password.text = ""
            errorMessage.text = textConstants.loginFailed
            password.focus = true
        }

        onInformationMessage: {
            errorMessage.text = message
        }
    }

    Component.onCompleted: {
        password.text = ""
        password.focus = true
    }
}
