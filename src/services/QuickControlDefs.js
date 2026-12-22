.pragma library

function sq(s) {
    return "'" + String(s).replace(/'/g, "'\\''") + "'"
}

function defs(tr) {
    var kbd = "brightnessctl -d '*kbd_backlight*'"
    return {
        airplaneWidget: {
            title: "Mode avion", icon: "notch/send.svg", category: "connectivity",
            avail: "command -v rfkill",
            state: "rfkill list wifi 2>/dev/null | grep -q 'Soft blocked: yes' && rfkill list bluetooth 2>/dev/null | grep -q 'Soft blocked: yes'",
            on: "rfkill block all", off: "rfkill unblock all"
        },
        hotspotWidget: {
            title: "Partage de connexion", icon: "notch/share.svg", category: "connectivity",
            avail: "command -v nmcli",
            state: "nmcli -t -f NAME,TYPE connection show --active | grep -q '^Hotspot:'",
            on: "nmcli device wifi hotspot >/dev/null 2>&1 && notify-send " + sq(tr("Partage de connexion")) + " \"$(nmcli -s -g 802-11-wireless.ssid,802-11-wireless-security.psk connection show Hotspot | paste -sd ' ')\" || notify-send " + sq(tr("Partage de connexion")) + " " + sq(tr("Impossible d'activer le point d'accès")),
            off: "nmcli connection down Hotspot"
        },
        vpnWidget: {
            title: "VPN", icon: "notch/shield.svg", category: "connectivity",
            avail: "command -v nmcli",
            state: "nmcli -t -f TYPE,STATE connection show --active | grep -Eq '^(vpn|wireguard):'",
            on: "n=$(nmcli -t -f NAME,TYPE connection show | grep -E ':(vpn|wireguard)$' | head -1 | cut -d: -f1); if [ -n \"$n\" ]; then nmcli connection up \"$n\"; else notify-send VPN " + sq(tr("Aucune connexion VPN configurée dans NetworkManager")) + "; fi",
            off: "nmcli -t -f NAME,TYPE connection show --active | grep -E ':(vpn|wireguard)$' | cut -d: -f1 | while read -r n; do nmcli connection down \"$n\"; done"
        },
        kbdLightWidget: {
            title: "Luminosité du clavier", icon: "notch/type.svg", category: "display",
            avail: "brightnessctl -l 2>/dev/null | grep -q kbd_backlight",
            state: "[ \"$(" + kbd + " -m 2>/dev/null | cut -d, -f4)\" != 0% ]",
            on: kbd + " set 100%", off: kbd + " set 0"
        },
        zoomWidget: {
            title: "Zoom", icon: "notch/zoom-in.svg", category: "display",
            avail: "command -v hyprctl",
            state: "hyprctl getoption cursor:zoom_factor -j 2>/dev/null | grep -Eq '\"float\": *([2-9]|1\\.[1-9])'",
            on: "hyprctl eval 'hl.config({ cursor = { zoom_factor = 2.0 } })'",
            off: "hyprctl eval 'hl.config({ cursor = { zoom_factor = 1.0 } })'"
        },
        displaySleepWidget: {
            title: "Mettre l'écran en veille", icon: "notch/monitor.svg", category: "display", kind: "action",
            avail: "command -v hyprctl",
            cmd: "sleep 0.4; hyprctl dispatch dpms off >/dev/null 2>&1; hyprctl dispatch 'hl.dsp.dpms({ action = \"off\" })' >/dev/null 2>&1"
        },
        lockWidget: {
            title: "Verrouiller", icon: "notch/key.svg", category: "utilities", kind: "action",
            avail: "command -v hyprctl",
            cmd: "hyprctl dispatch 'hl.dsp.global(\"lickintosh:lock\")'"
        },
        screenReaderWidget: {
            title: "Lecteur d'écran", icon: "notch/eye.svg", category: "utilities",
            avail: "command -v orca",
            state: "pgrep -x orca",
            on: "setsid orca >/dev/null 2>&1 &", off: "pkill -x orca"
        },
        onScreenKeyboardWidget: {
            title: "Clavier visuel", icon: "notch/type.svg", category: "utilities",
            avail: "command -v wvkbd-mobintl",
            state: "pgrep -x wvkbd-mobintl",
            on: "setsid wvkbd-mobintl >/dev/null 2>&1 &", off: "pkill -x wvkbd-mobintl"
        },
        switchUserWidget: {
            title: "Changer d'utilisateur", icon: "notch/users.svg", category: "utilities", kind: "action",
            avail: "command -v dm-tool",
            cmd: "dm-tool switch-to-greeter"
        },
        voiceMemoWidget: {
            title: "Dictaphone", icon: "notch/mic.svg", category: "utilities", kind: "memo",
            avail: "command -v pw-record",
            cmd: "mkdir -p \"$HOME/Music/Dictaphone\" && exec pw-record --rate 48000 --channels 1 \"$HOME/Music/Dictaphone/memo-$(date +%F_%H-%M-%S).wav\""
        }
    }
}

function statusScript(d) {
    var out = []
    for (var id in d) {
        var c = d[id]
        if (c.kind === "action" || c.kind === "memo") {
            out.push("if { " + c.avail + "; } >/dev/null 2>&1; then echo " + id + "=ok; else echo " + id + "=na; fi")
        } else {
            out.push("if { " + c.avail + "; } >/dev/null 2>&1; then if { " + c.state + "; } >/dev/null 2>&1; then echo " + id + "=on; else echo " + id + "=off; fi; else echo " + id + "=na; fi")
        }
    }
    return out.join("\n")
}

function parseLine(line) {
    var i = String(line).indexOf("=")
    if (i < 1) return null
    return { id: line.slice(0, i), state: line.slice(i + 1).trim() }
}
