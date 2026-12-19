#!/usr/bin/env fish
set root (dirname (status filename))
cd $root
cargo build --release --workspace
or exit 1
mkdir -p ~/.local/bin ~/.local/share/applications ~/.local/share/icons/hicolor/scalable/apps
for app in finder
    install -Dm755 target/release/$app ~/.local/bin/$app
    install -Dm644 crates/$app/$app.desktop ~/.local/share/applications/$app.desktop
    install -Dm644 crates/$app/assets/lickintosh-$app.svg ~/.local/share/icons/hicolor/scalable/apps/lickintosh-$app.svg
end
update-desktop-database ~/.local/share/applications 2>/dev/null
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor 2>/dev/null
true
