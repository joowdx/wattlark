#!/bin/sh
# Installs the app's next five versions one over the other and checks each time that the tablet is still
# enrolled and signed in, that its PIN opens it and that its 10 waiting records are there (017 M1).
#
#   android/scripts/update-check.sh emulator-5554
#
# It removes the app and its data from the emulator, before and after. It refuses a real device.
set -eu

serial=${1:?"Name the emulator, as adb devices lists it."}
cd "$(dirname "$0")/.."
code=app.wattlark.attendant
app=$code.check
apk=app/build/outputs/apk
now=$(sed -n 's/.*versionCode = .*getOrElse(\([0-9]*\)).*/\1/p' app/build.gradle.kts)

on_device() { adb -s "$serial" "$@" </dev/null; }

if [ "$(on_device shell getprop ro.boot.qemu | tr -d '\r')" != 1 ]; then
    echo "$serial is not an emulator. This removes the app and all that it keeps." >&2
    exit 1
fi

build() { ./gradlew --quiet "$1" -Pwattlark.versionCode="$2" </dev/null; }

# Android does not say with its exit status that a check failed.
check() {
    said=$(on_device shell am instrument -w -e class "$code.UpdateCheck#$1" -e version "$2" \
        "$app.test/androidx.test.runner.AndroidJUnitRunner")
    case $said in
        *"OK (1 test)"*) ;;
        *)
            printf 'Version %s: %s failed\n%s\n' "$2" "$1" "$said" >&2
            exit 1
            ;;
    esac
}

remove() {
    on_device uninstall "$app.test" >/dev/null 2>&1 || true
    on_device uninstall "$app" >/dev/null 2>&1 || true
}

remove
trap remove EXIT
build assembleCheckAndroidTest "$now"
build assembleCheck "$now"
on_device install -t "$apk/check/app-check.apk" >/dev/null
on_device install -t "$apk/androidTest/check/app-check-androidTest.apk" >/dev/null
check fill "$now"
check isAllThere "$now"

for version in $(seq $((now + 1)) $((now + 5))); do
    build assembleCheck "$version"
    on_device install -r -t "$apk/check/app-check.apk" >/dev/null
    check isAllThere "$version"
    echo "Version $version: enrolled, signed in, the same PIN, 10 records waiting"
done
build assembleCheck "$now"
