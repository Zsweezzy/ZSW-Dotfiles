# Component map shared by backup.sh and apply.sh.
# Each entry is "<absolute live path>|<path inside the theme folder>".
# Keep this the only place the mapping is written down.

PAIRS=(
  # Terminal
  "$HOME/.config/oh-my-posh|oh-my-posh"
  "$HOME/.config/fastfetch|fastfetch"
  "$HOME/.config/fish|fish"
  "$HOME/.config/kitty|kitty"
  "$HOME/.config/alacritty|alacritty"

  # GTK
  "$HOME/.config/gtk-3.0|gtk/gtk-3.0"
  "$HOME/.config/gtk-4.0|gtk/gtk-4.0"
  "$HOME/.gtkrc-2.0|gtk/.gtkrc-2.0"

  # Editors / apps
  "$HOME/.config/nvim|nvim"

  # mpv (Flatpak) — YouTube-style OSC + Tokyo Night Moon colors
  "$HOME/.var/app/io.mpv.Mpv/config/mpv|mpv"

  # Spicetify (user content only — Themes, Extensions, CustomApps,
  # plus the spicetify-cli config & active theme)
  "$HOME/.spicetify/Themes|spicetify/workspace/Themes"
  "$HOME/.spicetify/Extensions|spicetify/workspace/Extensions"
  "$HOME/.spicetify/CustomApps|spicetify/workspace/CustomApps"
  "$HOME/.config/spicetify/Themes|spicetify/config/Themes"
  "$HOME/.config/spicetify/config-xpui.ini|spicetify/config/config-xpui.ini"

  # KDE Plasma theme
  "$HOME/.local/share/plasma/desktoptheme|plasma/desktoptheme"
  "$HOME/.local/share/plasma/look-and-feel|plasma/look-and-feel"
  "$HOME/.local/share/plasma/plasmoids|plasma/plasmoids"
  "$HOME/.local/share/plasma/wallpapers|plasma/wallpapers"
  "$HOME/.local/share/color-schemes|colorschemes"
  "$HOME/.local/share/aurorae|aurorae"
  "$HOME/.local/share/wallpapers|wallpapers"
  "$HOME/.local/share/icons/YAMIS/apps/scalable/cachy-launcher.svg|plasma/icons/YAMIS/apps/scalable/cachy-launcher.svg"

  # KDE config (theme/layout only — no activity history, wallets, or session state)
  "$HOME/.config/kdeglobals|kde/kdeglobals"
  "$HOME/.config/kwinrc|kde/kwinrc"
  "$HOME/.config/kwinrulesrc|kde/kwinrulesrc"
  "$HOME/.config/plasma-org.kde.plasma.desktop-appletsrc|plasma/plasma-org.kde.plasma.desktop-appletsrc"
  "$HOME/.config/plasmashellrc|plasma/plasmashellrc"
  "$HOME/.config/plasmarc|plasma/plasmarc"
  "$HOME/.config/kscreenlockerrc|kde/kscreenlockerrc"
  "$HOME/.config/ksplashrc|kde/ksplashrc"
  "$HOME/.config/kcmfonts|kde/kcmfonts"
)

# Theme-independent components. They live under common/ instead of a theme
# folder, because every theme runs the same files (only generated palettes
# differ). backup.sh and apply.sh handle both arrays.
SHARED_PAIRS=(
  "$HOME/.config/quickshell/ZSW-Quickshell|quickshell/ZSW-Quickshell"

  # OBS Studio (profile "Vice"): 4K60 HEVC recording, 1080p Twitch stream.
  # service.json is deliberately not mapped — it holds the Twitch stream key.
  "$HOME/.config/obs-studio/basic/profiles/Vice/basic.ini|obs-studio/profiles/Vice/basic.ini"
  "$HOME/.config/obs-studio/basic/profiles/Vice/streamEncoder.json|obs-studio/profiles/Vice/streamEncoder.json"
  "$HOME/.config/obs-studio/basic/profiles/Vice/recordEncoder.json|obs-studio/profiles/Vice/recordEncoder.json"
  "$HOME/.config/obs-studio/basic/scenes|obs-studio/scenes"
  "$HOME/.config/obs-studio/user.ini|obs-studio/user.ini"

  # Twitch chat window (OBS 33.0.3 has no working browser docks)
  "$HOME/.local/bin/twitch-chat|bin/twitch-chat"

  # OBS starts at login with the replay buffer already running
  "$HOME/.config/autostart/com.obsproject.Studio.desktop|autostart/com.obsproject.Studio.desktop"
)
