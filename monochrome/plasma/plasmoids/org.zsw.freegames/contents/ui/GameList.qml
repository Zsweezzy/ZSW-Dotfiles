import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.plasma.components as PlasmaComponents3
import org.kde.plasma.extras as PlasmaExtras
import org.kde.kirigami as Kirigami

Item {
    id: page

    property var model
    property string statusText: ""
    property string errorText: ""

    signal refreshRequested()

    readonly property int gameCount: model ? model.count : 0

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        PlasmaExtras.PlasmoidHeading {
            Layout.fillWidth: true

            contentItem: RowLayout {
                spacing: Kirigami.Units.smallSpacing

                PlasmaComponents3.Label {
                    Layout.fillWidth: true
                    text: "Gratis-Spiele"
                    font.bold: true
                    elide: Text.ElideRight
                }

                PlasmaComponents3.Label {
                    text: page.statusText
                    font: Kirigami.Theme.smallFont
                    opacity: 0.6
                }

                PlasmaComponents3.ToolButton {
                    icon.name: "view-refresh"
                    text: "Aktualisieren"
                    display: PlasmaComponents3.AbstractButton.IconOnly
                    onClicked: page.refreshRequested()

                    PlasmaComponents3.ToolTip {
                        text: "Jetzt aktualisieren"
                    }
                }
            }
        }

        PlasmaComponents3.Label {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            visible: text !== ""
            text: page.errorText
            color: Kirigami.Theme.negativeTextColor
            font: Kirigami.Theme.smallFont
            wrapMode: Text.WordWrap
        }

        PlasmaComponents3.ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: page.gameCount > 0

            ListView {
                clip: true
                model: page.model
                section.property: "section"
                section.delegate: PlasmaExtras.ListSectionHeader {
                    label: section
                }

                delegate: PlasmaComponents3.ItemDelegate {
                    width: ListView.view.width
                    onClicked: Qt.openUrlExternally(model.url)

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Image {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 4
                            Layout.preferredHeight: Kirigami.Units.gridUnit * 2.25
                            visible: source !== "" && status !== Image.Error
                            source: model.image
                            sourceSize.width: Math.round(width * Screen.devicePixelRatio)
                            fillMode: Image.PreserveAspectCrop
                            clip: true
                            asynchronous: true
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            PlasmaComponents3.Label {
                                Layout.fillWidth: true
                                text: model.title
                                elide: Text.ElideRight
                            }

                            PlasmaComponents3.Label {
                                Layout.fillWidth: true
                                text: model.store + (model.whenText ? " · " + model.whenText : "")
                                font: Kirigami.Theme.smallFont
                                opacity: 0.7
                                elide: Text.ElideRight
                            }
                        }
                    }
                }
            }
        }

        PlasmaComponents3.Label {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: Kirigami.Units.largeSpacing
            visible: page.gameCount === 0
            text: page.errorText !== "" ? "Keine Daten verfügbar." : (page.statusText === "" ? "Lade Gratis-Spiele …" : "Gerade keine Gratis-Spiele.")
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.WordWrap
            opacity: 0.7
        }
    }
}
