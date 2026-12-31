#!/bin/sh
# Updates the app twenty times in a row with its own button and answers Android's question, as a person does. The
# server refuses the records, as it does with an app that is too old, so they wait all the time. Some downloads
# are cut off, some questions are answered with Cancel, and some times the app is closed during the download. After
# each the device is still enrolled and signed in, its PIN opens it and its 10 waiting records are there (031 SC-003).
#
#   android/scripts/update-check.sh emulator-5554 [how many]
#
# It removes the check app and its data from the emulator, before and after. It refuses a real device.
set -eu

serial=${1:?"Name the emulator, as adb devices lists it."}
count=${2:-20}
scripts=$(cd "$(dirname "$0")" && pwd)
cd "$scripts/.."
code=app.wattlark.attendant
app=$code.check
apk=app/build/outputs/apk
sdk=${ANDROID_HOME:?"Set ANDROID_HOME to the Android SDK."}
apksigner=$(ls -d "$sdk"/build-tools/*/apksigner | tail -1)
base=$(sed -n 's/^version = "\([0-9]*\.[0-9]*\)\.[0-9]*"$/\1/p' ../Cargo.toml | head -1)
patch=$(sed -n 's/^version = "[0-9]*\.[0-9]*\.\([0-9]*\)"$/\1/p' ../Cargo.toml | head -1)

on_device() { adb -s "$serial" "$@" </dev/null; }

if [ "$(on_device shell getprop ro.boot.qemu | tr -d '\r')" != 1 ]; then
    echo "$serial is not an emulator. This removes the app and all that it keeps." >&2
    exit 1
fi

work=$(mktemp -d)
server=
remove() {
    on_device uninstall "$app.test" >/dev/null 2>&1 || true
    on_device uninstall "$app" >/dev/null 2>&1 || true
}
finish() {
    [ -z "$server" ] || kill "$server" 2>/dev/null || true
    remove
    rm -rf "$work"
}
trap finish EXIT
trap 'exit 1' INT TERM

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

build() { ./gradlew --quiet "$1" -Pwattlark.version="$2" </dev/null; }

code_of() { echo "$1" | awk -F. '{ print $1 * 10000 + $2 * 100 + $3 }'; }

# Android does not say with its exit status that a check failed.
check() {
    version=$1 tests=$2
    shift 2
    said=$(on_device shell am instrument -w -e class "$tests" -e version "$(code_of "$version")" \
        -e port "$port" -e pin "$pin" "$app.test/androidx.test.runner.AndroidJUnitRunner")
    case $said in
        *"OK ("*) ;;
        *) fail "Version $version: $tests failed
$said" ;;
    esac
}

is_all_there() {
    check "$1" "$code.UpdateCheck#f031_as1_2_the_device_is_enrolled_and_signed_in_with_its_pin,$code.UpdateCheck#f031_sc003_every_waiting_record_is_there"
}

screen() { on_device exec-out uiautomator dump /dev/tty 2>/dev/null | tr '>' '\n'; }

# Where on the screen something with these words is, as "x y"; nothing when it is not there.
place_of() {
    screen | grep -F -e "text=\"$1" -e "content-desc=\"$1" | head -1 |
        sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }'
}

see() {
    tries=0
    while [ -z "$(place_of "$1")" ]; do
        tries=$((tries + 1))
        [ $tries -lt 60 ] || fail "Not on the screen: $1
$(screen | grep -o -E '(text|content-desc)="[^"]+"')"
        sleep 0.5
    done
}

tap() {
    see "$1"
    # Again, for what was still moving.
    sleep 0.5
    # shellcheck disable=SC2046
    on_device shell input tap $(place_of "$1")
}

open_page() {
    on_device shell am start -W -n "$app/$code.MainActivity" >/dev/null
    tap "Update the app to send"
    see "Version $1 is available"
}

# Up to Android's question, with what goes wrong on the way.
install_to_the_question() {
    case $2 in
        "cut off")
            echo cut >"$work/mode"
            tap Install
            see "The connection was lost"
            echo whole >"$work/mode"
            tap "Try again"
            ;;
        "closed")
            echo slow >"$work/mode"
            tap Install
            see "Downloading"
            on_device shell am force-stop "$app"
            echo whole >"$work/mode"
            open_page "$1"
            tap Install
            ;;
        "answered No")
            tap Install
            see "Do you want to update this app?"
            tap Cancel
            see "The app was not updated"
            tap Install
            ;;
        *) tap Install ;;
    esac
    if [ "$allowed" = no ]; then
        # Android asks this once for each app that installs others.
        tap "Open Android"
        tap "Allow from this source"
        on_device shell input keyevent BACK
        allowed=yes
    fi
    see "Do you want to update this app?"
}

(cd "$work" && openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 2 -subj /CN=wattlark \
    -keyout key.pem -out cert.pem 2>/dev/null)
pin=$(openssl x509 -in "$work/cert.pem" -pubkey -noout | openssl pkey -pubin -outform der | openssl dgst -sha256 | sed 's/.* //')
python3 "$scripts/update-server.py" "$work" "$work/port" &
server=$!
while [ ! -s "$work/port" ]; do sleep 0.1; done
port=$(cat "$work/port")

remove
now=$base.$patch
build assembleCheckAndroidTest "$now"
build assembleCheck "$now"
certificate=$("$apksigner" verify --print-certs "$apk/check/app-check.apk" | sed -n 's/.*certificate SHA-256 digest: //p' | head -1)
on_device install -t "$apk/check/app-check.apk" >/dev/null
on_device install -t "$apk/androidTest/check/app-check-androidTest.apk" >/dev/null
check "$now" "$code.UpdateCheck#fill"
is_all_there "$now"

allowed=no
turn=0
while [ $turn -lt "$count" ]; do
    turn=$((turn + 1))
    next=$base.$((patch + turn))
    build assembleCheck "$next"
    cp "$apk/check/app-check.apk" "$work/app.apk"
    echo whole >"$work/mode"
    named="\"version\":\"$next\",\"code\":$(code_of "$next")"
    cat >"$work/app.json" <<JSON
{"server":{$named},"newest_release":null,"offer":{$named,"supported":true,"size":$(wc -c <"$work/app.apk" | tr -d ' '),
"sha256":"$(openssl dgst -sha256 "$work/app.apk" | sed 's/.* //')","certificate":"$certificate","whats_new":["Update $turn of $count"]}}
JSON
    case $((turn % 4)) in
        1) way="straight on" ;;
        2) way="cut off" ;;
        3) way="answered No" ;;
        *) way="closed" ;;
    esac
    open_page "$next"
    install_to_the_question "$next" "$way"
    tap Update
    tap Open
    see "Type your PIN"
    is_all_there "$next"
    echo "$next ($way): enrolled, signed in, the same PIN, 10 records waiting"
done
build assembleCheck "$now"
