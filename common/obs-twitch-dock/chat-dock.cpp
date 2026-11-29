// Twitch chat as a real OBS dock.
// OBS 33.0.3's built-in browser docks are dead here (obs-browser returns a
// null panel), and Qt's socket stack never completes a connect on this
// machine, so chat is read by a small python relay and piped in.
// Read-only: sending needs an OAuth token, so type in the browser instead.
#include <obs-module.h>
#include <obs-frontend-api.h>

#include <QAction>
#include <QDir>
#include <QDockWidget>
#include <QFont>
#include <QProcess>
#include <QScrollBar>
#include <QSettings>
#include <QTextBrowser>
#include <QTextCursor>
#include <QTimer>
#include <QVBoxLayout>
#include <QWidget>

#define MAX_BLOCKS 400

static const char *CHAT_DOCK_ID = "twitch-chat-dock";
static const char *INFO_DOCK_ID = "twitch-stream-info";

// stream-info.cpp
QWidget *create_stream_info();

class TwitchChat : public QWidget {
public:
	TwitchChat()
	{
		auto *layout = new QVBoxLayout(this);
		layout->setContentsMargins(0, 0, 0, 0);

		view = new QTextBrowser(this);
		view->setOpenExternalLinks(true);
		QFont font = view->font();
		font.setPointSize(13);
		view->setFont(font);
		view->document()->setDefaultFont(font);
		layout->addWidget(view);

		channel = qEnvironmentVariable("TWITCH_CHAT_CHANNEL", "zsweezzy");

		relay = new QProcess(this);
		connect(relay, &QProcess::readyReadStandardOutput, this, &TwitchChat::onOutput);
		connect(relay, &QProcess::finished, this, &TwitchChat::onFinished);
		connect(relay, &QProcess::errorOccurred, this, [this](QProcess::ProcessError) { onFinished(); });

		restart.setSingleShot(true);
		restart.setInterval(5000);
		connect(&restart, &QTimer::timeout, this, &TwitchChat::start);

		start();
	}

private:
	void start()
	{
		char *script = obs_module_file("chat-relay.py");
		if (!script) {
			status(QStringLiteral("chat-relay.py missing from the plugin"));
			return;
		}
		relay->start(QStringLiteral("python3"), {QString::fromUtf8(script), channel});
		bfree(script);
	}

	void onFinished()
	{
		if (restart.isActive())
			return;
		status(QStringLiteral("relay stopped, retrying…"));
		restart.start();
	}

	void onOutput()
	{
		buffer += QString::fromUtf8(relay->readAllStandardOutput());
		int newline;
		while ((newline = buffer.indexOf(QLatin1Char('\n'))) >= 0) {
			const QString line = buffer.left(newline);
			buffer.remove(0, newline + 1);

			const QStringList parts = line.split(QLatin1Char('\t'));
			if (parts.size() < 3)
				continue;
			if (parts[0] == QLatin1String("status"))
				status(parts[2]);
			else
				append(QStringLiteral("<span style='color:%1'><b>%2</b></span>: %3")
					       .arg(parts[0], parts[1].toHtmlEscaped(), parts[2].toHtmlEscaped()));
		}
	}

	void status(const QString &text)
	{
		append(QStringLiteral("<i style='color:#8a8a8a'>%1</i>").arg(text.toHtmlEscaped()));
	}

	void append(const QString &html)
	{
		QScrollBar *bar = view->verticalScrollBar();
		const bool atBottom = bar->value() >= bar->maximum() - 4;

		view->append(html);

		QTextDocument *doc = view->document();
		while (doc->blockCount() > MAX_BLOCKS) {
			QTextCursor cursor(doc);
			cursor.movePosition(QTextCursor::Start);
			cursor.select(QTextCursor::BlockUnderCursor);
			cursor.removeSelectedText();
			cursor.deleteChar();
		}

		if (atBottom)
			bar->setValue(bar->maximum());
	}

	QTextBrowser *view;
	QProcess *relay;
	QTimer restart;
	QString channel;
	QString buffer;
};

static void add_dock(const char *id, const char *title, QWidget *widget)
{
	if (!obs_frontend_add_dock_by_id(id, title, widget)) {
		delete widget;
		return;
	}

	// First run: the dock starts hidden, so show it once. After that the
	// saved layout decides.
	const QString config = qEnvironmentVariable("XDG_CONFIG_HOME", QDir::homePath() + "/.config");
	QSettings settings(config + "/obs-studio/user.ini", QSettings::IniFormat);
	const QByteArray layout = QByteArray::fromBase64(settings.value("BasicWindow/DockState").toByteArray());
	if (!layout.contains(id)) {
		auto *dock = qobject_cast<QDockWidget *>(widget->parentWidget());
		if (dock) {
			QTimer::singleShot(0, dock, [dock] {
				dock->toggleViewAction()->trigger();
				dock->setFloating(false); // add_dock_by_id floats it; dock it right
			});
		}
	}
}

static void frontend_event(enum obs_frontend_event event, void *)
{
	static bool added = false;
	if (event != OBS_FRONTEND_EVENT_FINISHED_LOADING || added)
		return;
	added = true;

	add_dock(CHAT_DOCK_ID, "Twitch Chat", new TwitchChat());
	add_dock(INFO_DOCK_ID, "Stream Info", create_stream_info());
}

OBS_DECLARE_MODULE()

bool obs_module_load(void)
{
	obs_frontend_add_event_callback(frontend_event, nullptr);
	return true;
}
