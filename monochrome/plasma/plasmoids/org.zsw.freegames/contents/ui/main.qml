import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.components as PlasmaComponents3
import org.kde.plasma.extras as PlasmaExtras
import org.kde.plasma.plasma5support as P5Support
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root

    readonly property string scriptPath: decodeURIComponent(Qt.resolvedUrl("../scripts/freegames.py").toString().replace("file://", ""))
    property int refreshNonce: 0
    // The data engine caches per source string, so a reconnect alone returns stale output.
    readonly property string command: "python3 '" + scriptPath + "'" + (refreshNonce > 0 ? " # " + refreshNonce : "")
    readonly property bool onDesktop: Plasmoid.formFactor === PlasmaCore.Types.Planar

    // A desktop applet shows its compact representation unless told otherwise.
    preferredRepresentation: onDesktop ? fullRepresentation : null

    property string statusText: ""
    property string errorText: ""
    property int currentCount: 0

    ListModel { id: gameModel }

    function formatDate(iso) {
        const date = new Date(iso)
        return isNaN(date) ? "" : Qt.formatDateTime(date, "dd.MM. hh:mm")
    }

    function applyOutput(output) {
        let result
        try {
            result = JSON.parse(output)
        } catch (error) {
            root.errorText = "Ungültige Antwort vom Abruf"
            return
        }

        gameModel.clear()
        for (const game of result.games || []) {
            gameModel.append({
                section: "Jetzt kostenlos",
                title: game.title,
                store: game.store,
                url: game.url,
                image: game.image,
                whenText: game.ends ? "bis " + formatDate(game.ends) : ""
            })
        }
        for (const game of result.upcoming || []) {
            gameModel.append({
                section: "Demnächst kostenlos",
                title: game.title,
                store: game.store,
                url: game.url,
                image: game.image,
                whenText: game.starts ? "ab " + formatDate(game.starts) : ""
            })
        }

        root.currentCount = (result.games || []).length
        root.errorText = (result.errors || []).join(" · ")
        root.statusText = result.updated ? "Stand " + Qt.formatDateTime(new Date(result.updated), "hh:mm") : ""
    }

    function refresh() {
        const previous = root.command
        executor.disconnectSource(previous)
        executor.removeSource(previous)
        root.refreshNonce += 1
    }

    P5Support.DataSource {
        id: executor
        engine: "executable"
        interval: 60 * 60 * 1000
        connectedSources: [root.command]

        onNewData: (sourceName, data) => {
            if (data.stdout !== undefined) {
                root.applyOutput(data.stdout)
            }
        }
    }

    // On early boot DNS may not be ready yet; don't wait an hour to recover.
    Timer {
        interval: 2 * 60 * 1000
        repeat: true
        running: root.errorText !== ""
        onTriggered: root.refresh()
    }

    compactRepresentation: Item {
        Layout.minimumWidth: Kirigami.Units.iconSizes.medium
        Layout.minimumHeight: Kirigami.Units.iconSizes.medium
        Layout.preferredWidth: Kirigami.Units.iconSizes.medium
        Layout.preferredHeight: Kirigami.Units.iconSizes.medium

        Kirigami.Icon {
            anchors.fill: parent
            source: "applications-games"
        }

        Rectangle {
            visible: root.currentCount > 0
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            width: Math.max(height, countLabel.implicitWidth + Kirigami.Units.smallSpacing)
            height: Math.max(Kirigami.Units.gridUnit * 0.8, countLabel.implicitHeight)
            radius: height / 2
            color: Kirigami.Theme.highlightColor
            border.width: 1
            border.color: Kirigami.Theme.backgroundColor

            PlasmaComponents3.Label {
                id: countLabel
                anchors.centerIn: parent
                text: root.currentCount
                color: Kirigami.Theme.highlightedTextColor
                font: Kirigami.Theme.smallFont
            }
        }

        MouseArea {
            anchors.fill: parent
            onClicked: root.expanded = !root.expanded
        }
    }

    fullRepresentation: PlasmaExtras.Representation {
        implicitWidth: Kirigami.Units.gridUnit * 24
        implicitHeight: Kirigami.Units.gridUnit * 18
        Layout.minimumWidth: Kirigami.Units.gridUnit * 18
        Layout.minimumHeight: Kirigami.Units.gridUnit * 10

        contentItem: GameList {
            model: gameModel
            statusText: root.statusText
            errorText: root.errorText
            onRefreshRequested: root.refresh()
        }
    }
}
