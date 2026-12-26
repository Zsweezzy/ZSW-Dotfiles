# XDG base directories and apps that default to dotdirs in $HOME.
# Keep in sync with ~/.config/environment.d/10-xdg.conf and
# ~/.config/hypr/hyprland.lua.
set -gx XDG_DATA_HOME "$HOME/.local/share"
set -gx XDG_CONFIG_HOME "$HOME/.config"
set -gx XDG_STATE_HOME "$HOME/.local/state"
set -gx XDG_CACHE_HOME "$HOME/.cache"
set -gx CARGO_HOME "$XDG_DATA_HOME/cargo"
set -gx RUSTUP_HOME "$XDG_DATA_HOME/rustup"
set -gx DOTNET_CLI_HOME "$XDG_DATA_HOME/dotnet"
set -gx GNUPGHOME "$XDG_DATA_HOME/gnupg"
set -gx GOPATH "$XDG_DATA_HOME/go"
set -gx WINEPREFIX "$XDG_DATA_HOME/wine"
set -gx GTK2_RC_FILES "$XDG_CONFIG_HOME/gtk-2.0/gtkrc:$XDG_CONFIG_HOME/gtkrc-2.0"
set -gx NPM_CONFIG_USERCONFIG "$XDG_CONFIG_HOME/npm/npmrc"
set -gx _JAVA_OPTIONS "-Djava.util.prefs.userRoot=$XDG_CONFIG_HOME/java"
set -gx XCURSOR_PATH "/usr/share/icons:$XDG_DATA_HOME/icons"
for dir in "$XDG_DATA_HOME/cargo/bin" "$XDG_DATA_HOME/npm/bin"
    if not contains -- "$dir" $PATH
        set -gx PATH "$dir" $PATH
    end
end
