// Stream Info dock: edit the Twitch title, category and tags without leaving
// OBS. All HTTP goes through twitch-info.py because Qt's socket stack never
// completes a connect on this machine.
#include <obs-module.h>

#include <QDesktopServices>
#include <QFormLayout>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLabel>
#include <QLineEdit>
#include <QProcess>
#include <QPushButton>
#include <QUrl>
#include <QVBoxLayout>
#include <QWidget>

class StreamInfo : public QWidget {
public:
	StreamInfo()
	{
		auto *layout = new QVBoxLayout(this);
		layout->setContentsMargins(6, 6, 6, 6);

		status = new QLabel(this);
		status->setWordWrap(true);
		layout->addWidget(status);

		hint = new QLabel(
			QStringLiteral("Create an app at dev.twitch.tv (Register your application), "
				       "then paste its Client ID:"),
			this);
		hint->setWordWrap(true);
		layout->addWidget(hint);

		clientId = new QLineEdit(this);
		clientId->setPlaceholderText(QStringLiteral("Twitch Client ID"));
		layout->addWidget(clientId);

		clientSave = new QPushButton(QStringLiteral("Save Client ID"), this);
		layout->addWidget(clientSave);

		auto *form = new QFormLayout();
		title = new QLineEdit(this);
		title->setMaxLength(140);
		title->setPlaceholderText(QStringLiteral("Stream title"));
		category = new QLineEdit(this);
		category->setPlaceholderText(QStringLiteral("Category (game name)"));
		tags = new QLineEdit(this);
		tags->setPlaceholderText(QStringLiteral("tag1, tag2 — max 10"));
		form->addRow(QStringLiteral("Title"), title);
		form->addRow(QStringLiteral("Category"), category);
		form->addRow(QStringLiteral("Tags"), tags);
		layout->addLayout(form);

		save = new QPushButton(QStringLiteral("Save"), this);
		layout->addWidget(save);
		login = new QPushButton(QStringLiteral("Log in with Twitch"), this);
		layout->addWidget(login);

		layout->addStretch(1);

		connect(save, &QPushButton::clicked, this, [this] {
			run({QStringLiteral("save"), QStringLiteral("--title"), title->text(),
			     QStringLiteral("--category"), category->text(), QStringLiteral("--tags"),
			     tags->text()});
		});
		connect(login, &QPushButton::clicked, this, [this] { run({QStringLiteral("login")}); });
		connect(clientSave, &QPushButton::clicked, this, [this] {
			run({QStringLiteral("set-client"), QStringLiteral("--id"), clientId->text().trimmed()});
		});

		run({QStringLiteral("state")});
	}

private:
	void run(const QStringList &arguments)
	{
		char *script = obs_module_file("twitch-info.py");
		if (!script) {
			status->setText(QStringLiteral("twitch-info.py missing from the plugin"));
			return;
		}

		auto *process = new QProcess(this);
		process->setProgram(QStringLiteral("python3"));
		process->setArguments(QStringList{QString::fromUtf8(script)} + arguments);
		bfree(script);

		setBusy(true);
		connect(process, &QProcess::readyReadStandardOutput, process, [this, process] {
			while (process->canReadLine()) {
				const QJsonDocument document =
					QJsonDocument::fromJson(process->readLine().trimmed());
				if (document.isObject())
					handle(document.object());
			}
		});
		connect(process, &QProcess::finished, process, [this, process] {
			setBusy(false);
			process->deleteLater();
		});
		connect(process, &QProcess::errorOccurred, process, [this](QProcess::ProcessError) {
			status->setText(QStringLiteral("could not run python3"));
			setBusy(false);
		});
		process->start();
	}

	void handle(const QJsonObject &event)
	{
		const QString kind = event.value(QStringLiteral("event")).toString();
		if (kind == QLatin1String("done")) {
			setBusy(false);
			return;
		}
		if (kind == QLatin1String("error")) {
			status->setText(event.value(QStringLiteral("message")).toString());
			return;
		}
		if (kind == QLatin1String("need_client")) {
			showClientId(true);
			setFieldsEnabled(false);
			save->setEnabled(false);
			status->setText(QStringLiteral("No Twitch app configured yet."));
			return;
		}
		if (kind == QLatin1String("need_login")) {
			showClientId(false);
			setFieldsEnabled(false);
			login->setVisible(true);
			status->setText(QStringLiteral("Not logged in to Twitch."));
			return;
		}
		if (kind == QLatin1String("code")) {
			const QString uri = event.value(QStringLiteral("verification_uri")).toString();
			status->setText(QStringLiteral("Go to twitch.tv/activate and enter: %1")
						.arg(event.value(QStringLiteral("user_code")).toString()));
			QDesktopServices::openUrl(QUrl(uri));
			return;
		}
		if (kind == QLatin1String("state")) {
			showClientId(false);
			login->setVisible(false);
			setFieldsEnabled(true);

			title->setText(event.value(QStringLiteral("title")).toString());
			category->setText(event.value(QStringLiteral("category")).toString());

			QStringList list;
			for (const QJsonValue &value : event.value(QStringLiteral("tags")).toArray())
				list << value.toString();
			tags->setText(list.join(QStringLiteral(", ")));

			status->setText(
				QStringLiteral("Logged in as %1").arg(event.value(QStringLiteral("login")).toString()));
		}
	}

	void showClientId(bool show)
	{
		hint->setVisible(show);
		clientId->setVisible(show);
		clientSave->setVisible(show);
		login->setVisible(!show);
	}

	void setFieldsEnabled(bool enabled)
	{
		title->setEnabled(enabled);
		category->setEnabled(enabled);
		tags->setEnabled(enabled);
		save->setEnabled(enabled);
	}

	void setBusy(bool busy)
	{
		save->setEnabled(!busy && title->isEnabled());
		login->setEnabled(!busy);
		clientSave->setEnabled(!busy);
	}

	QLabel *status;
	QLabel *hint;
	QLineEdit *clientId;
	QPushButton *clientSave;
	QLineEdit *title;
	QLineEdit *category;
	QLineEdit *tags;
	QPushButton *save;
	QPushButton *login;
};

QWidget *create_stream_info()
{
	return new StreamInfo();
}
