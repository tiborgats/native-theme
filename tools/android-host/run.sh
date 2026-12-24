#!/bin/bash
# Runs on an ubuntu runner with KVM, from the repository's root: installs the
# pinned Android SDK packages into a fresh SDK folder (each archive fetched by
# its exact name from Google's repository, its SHA-1 checked against the
# repository's and its SHA-256 against the one recorded at the first fetch;
# never sdkmanager, which installs only a package's newest revision), builds the host (the pinned Gradle wrapper,
# AGP and Kotlin of gradle/libs.versions.toml), then twice: boots a fresh AVD
# of the chosen system image (cold boot, wiped data, no window, SwiftShader)
# and runs the passes selected, in the order of the 0.8.5 probe plan
# (probe-passes.md, "One workflow run"): E-1 to E-4; P-4, P-5, P-8, P-9 and
# P-11 at the default settings and at animation scale 10; the settings loop (P-1, P-3, P-6, P-2, each
# setting set by adb shell, a new instrumentation process per setting, the
# densities of P-2 and P-4 last, then wm density reset and every setting
# restored); then P-7 and P-10. It pulls their PNGs and TOML, merges the
# fragments, and compares the two runs (measure.py compare): files from
# Compose's test clock and API reads byte for byte, files from the device's
# real clock value by value, each difference listed in compare.txt.
#
#     bash tools/android-host/run.sh <image> <out> [<passes>]
#
# <image> is 37.1 (Android 17 QPR1, 16 KB pages only) or 37.0 (Android 17,
# 4 KB pages). <passes> is a comma-separated list of E-1 to E-4 and P-1 to
# P-11; empty or left out, every pass. Writes into <out>:
#   index.toml        the system image, emulator, SDK packages, device build,
#                     Compose and build versions, the runner
#   sdk.txt           each SDK archive: package path, revision, name, SHA-1, SHA-256
#   build.txt, dependencies.txt, build-environment.txt, gradle-version.txt
#                     Gradle's output; accel-check.txt, the emulator's KVM check
#   run<N>/capture/   E-1: the PNGs and index.toml (device.toml and each test's
#                     fragment, merged)
#   run<N>/measure/   E-2 to E-4: MeasureTest's fonts.toml, popup-menu.toml, focus.toml
#                     and focus-*.png; RippleTest's ripple-*.png and ripple.toml;
#                     ButtonGroupTest's button-group-*.csv; AllHostsTest's all-hosts.toml
#   run<N>/measure/<pass>/<variant>/  P-1 to P-11: each test's TOML fragment
#                     (a [context] table, then [[value]] tables) and PNGs;
#                     <variant> is the setting (default at the default settings)
#   run<N>/measure/index.toml  the P-* fragments merged
#   run<N>/records/   P-11: the screen recordings (screenrecord's MP4) of the
#                     dialog's open and dismiss, outside measure/ (not compared)
#   run<N>/system-fonts/  the device's fonts.xml, font_fallback.xml,
#                     fonts_customization.xml and /system/fonts listing
#   run<N>/           emulator.txt, instrument-<label>.txt per instrumentation
#                     run, settings.txt (each setting command and its output),
#                     getprop.txt, logcat.txt
#   run.txt           each step's exit status, the comparison
#   run<N>.sha256     every file of run N
#   compare.txt       run 1 against run 2
#   sha256.txt        every capture PNG's SHA-256 (run 1)
set -u
image=$1
out=$2
passes=${3:-}
all_passes="E-1,E-2,E-3,E-4,P-1,P-2,P-3,P-4,P-5,P-6,P-7,P-8,P-9,P-10,P-11"
# selected <pass>: whether the pass is in the selection (an empty selection is every pass).
selected() { [ -z "$passes" ] || [[ ",$passes," == *",$1,"* ]]; }
mkdir -p "$out"
out=$(cd "$out" && pwd)
host=$(cd "$(dirname "$0")" && pwd)
log="$out/run.txt"
: >"$log"
note() { echo "$*" | tee -a "$log"; }
manifest() { (cd "$1" && find . -type f -print | sort | xargs sha256sum); }
fail() { note "$*"; chmod -R a+rX "$out"; exit 1; }

for pass in ${passes//,/ }; do
  [[ ",$all_passes," == *",$pass,"* ]] || fail "unknown pass $pass (the passes: $all_passes)"
done
note "passes: ${passes:-all ($all_passes)}"

repository=https://dl.google.com/android/repository
case "$image" in
  37.1)
    image_path="system-images;android-37.1;google_apis_ps16k;x86_64" image_revision=9
    image_archive=sys-img/google_apis/x86_64-ps16k-37.1_r09.zip
    image_sha1=35c0da1cd298f3426a5b48233f59515097446a28
    image_sha256=11b9682183827379e8d415db880a30b9ec84d4032650e08e6149b69b30d545a0 ;;
  37.0)
    image_path="system-images;android-37.0;google_apis;x86_64" image_revision=8
    image_archive=sys-img/google_apis/x86_64-37.0_r08.zip
    image_sha1=a266cfbcf4d6c769b166c0af4d68eff0e4f4a5e3
    image_sha256= ;;
  *) fail "unknown image $image (37.1 or 37.0)" ;;
esac

# package path | revision | archive | SHA-1 (repository2-3.xml, read 2026-10-30)
# | SHA-256 (run 40981395261; empty: recorded, not checked)
packages=(
  "platform-tools|37.0.1|platform-tools_r37.0.1-linux.zip|477254aa5f903c15cf51001717bdf347fb6b53e0|d230f13842f60f782a8645f9c813f8f845bf36089ea7289f28c48f17979313f1"
  "platforms;android-37.1|1|platform-37.1_r01.zip|62aeba1ec09c2b1fdf888e79549daf678fa0d75f|cadf0a541847820ea3d8ffc5c192562a18376cf9ba510bf9659c772f9a442184"
  "build-tools;37.0.0|37.0.0|build-tools_r37_linux.zip|70954e99f4c3d9d46ee70fa32624672fe7cd6ebe|01af179347cbcd9c208b7f8171f7b21f6dd1d2f85bcd15e88caa51d5d7b86060"
  "emulator|37.2.13|emulator-linux_x64-16740729.zip|f41f9e31eb5ca64926603c03265c50bbc0ff4172|cbc7c3cfb83220b8a0f9c513fdab557712e74d339ec19ddffa43f23350ae9bdd"
  "$image_path|$image_revision|$image_archive|$image_sha1|$image_sha256"
)

# The runner's own SDK gives only its accepted licences.
runner_sdk=${ANDROID_HOME:-}
sdk=${RUNNER_TEMP:-/tmp}/android-sdk
rm -rf "$sdk"
mkdir -p "$sdk"
if [ -n "$runner_sdk" ] && [ -d "$runner_sdk/licenses" ]; then cp -r "$runner_sdk/licenses" "$sdk/licenses"; fi
export ANDROID_HOME=$sdk ANDROID_SDK_ROOT=$sdk ANDROID_AVD_HOME=$sdk/avd

note "cpu: $(grep -m1 '^model name' /proc/cpuinfo | cut -d: -f2-) ($(nproc) CPUs)"
note "runner: ${ImageOS:-?} ${ImageVersion:-?}"
note "kvm: $(ls -l /dev/kvm 2>&1)"
note "java: $(java -version 2>&1 | head -n 1)"
df -h / "$sdk" | tee -a "$log"

: >"$out/sdk.txt"
for entry in "${packages[@]}"; do
  IFS='|' read -r path revision archive sha1 pinned_sha256 <<<"$entry"
  zip="$sdk/download.zip"
  curl -sSfL --retry 3 -o "$zip" "$repository/$archive" || fail "download $archive: failed"
  got_sha1=$(sha1sum "$zip" | cut -d' ' -f1)
  sha256=$(sha256sum "$zip" | cut -d' ' -f1)
  [ "$got_sha1" = "$sha1" ] || fail "$archive: SHA-1 $got_sha1, expected $sha1"
  [ -z "$pinned_sha256" ] || [ "$sha256" = "$pinned_sha256" ] || fail "$archive: SHA-256 $sha256, expected $pinned_sha256"
  echo "$path	$revision	$archive	sha1:$sha1	sha256:$sha256" >>"$out/sdk.txt"
  target="$sdk/${path//;//}"
  unpack=$(mktemp -d "$sdk/unpack.XXXXXX")
  unzip -q "$zip" -d "$unpack" || fail "unzip $archive: failed"
  rm -f "$zip"
  top=$(find "$unpack" -mindepth 1 -maxdepth 1)
  [ "$(echo "$top" | wc -l)" = 1 ] || fail "$archive: not one top-level folder"
  mkdir -p "$(dirname "$target")"
  mv "$top" "$target"
  rmdir "$unpack"
  installed=$(grep -m1 '^Pkg.Revision=' "$target/source.properties" | cut -d= -f2)
  note "$path: $archive, Pkg.Revision $installed"
done
df -h / | tee -a "$log"

cd "$host" || fail "no $host"
./gradlew --no-daemon --version >"$out/gradle-version.txt" 2>&1
# A repository that does not answer fails the build before it compiles
# anything; such a build is tried again, up to three times in all, each
# attempt's output kept in build.txt.
: >"$out/build.txt"
for attempt in 1 2 3; do
  echo "== attempt $attempt" >>"$out/build.txt"
  ./gradlew --no-daemon :app:assembleDebug :app:assembleDebugAndroidTest >>"$out/build.txt" 2>&1
  status=$?
  note "gradlew assembleDebug assembleDebugAndroidTest, attempt $attempt: exit $status"
  [ $status -eq 0 ] && break
  sed -n "/^== attempt $attempt\$/,\$p" "$out/build.txt" | grep -qiE 'could not resolve|could not get|could not head|read timed out|connect timed out' || break
  sleep 60
done
[ $status -eq 0 ] || { grep -E '^(e|w): ' "$out/build.txt" | grep -v '^w: .*deprecated' | head -n 300; tail -n 60 "$out/build.txt"; fail "build failed"; }
for configuration in debugRuntimeClasspath debugAndroidTestRuntimeClasspath; do
  ./gradlew --no-daemon :app:dependencies --configuration "$configuration" >>"$out/dependencies.txt" 2>&1
done
./gradlew --no-daemon buildEnvironment >"$out/build-environment.txt" 2>&1
apk=$host/app/build/outputs/apk/debug/app-debug.apk
test_apk=$host/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
[ -f "$apk" ] && [ -f "$test_apk" ] || fail "APKs missing"
cd - >/dev/null || exit 1

adb=$sdk/platform-tools/adb
emulator=$sdk/emulator/emulator
"$emulator" -accel-check >"$out/accel-check.txt" 2>&1
note "accel-check: $(tr '\n' ' ' <"$out/accel-check.txt")"

image_dir="${image_path//;//}"
image_tag=$(echo "$image_path" | cut -d';' -f3)
avd=$ANDROID_AVD_HOME/host.avd
package=dev.nativetheme.androidhost
runner=$package.test/androidx.test.runner.AndroidJUnitRunner
failed=0

# Runs instrumentation classes (class or class#method, comma-separated) and
# checks for the runner's OK line: instrument <label> <seconds> <classes> [-e key value]...
instrument() {
  local label=$1 limit=$2 classes=$3
  shift 3
  local file="$dir/instrument-$label.txt"
  timeout "$limit" "$adb" shell am instrument -w -r -e image "$image" "$@" -e class "$classes" "$runner" >"$file" 2>&1
  if grep -q '^OK (' "$file"; then
    note "run $run: $label $(grep -m1 '^OK (' "$file" | tr -d '\r')"
  else
    note "run $run: $label failed"
    tail -n 60 "$file"
    failed=1
  fi
}

# A device shell command, recorded with its output in run<N>/settings.txt.
device() {
  echo "\$ $*" >>"$dir/settings.txt"
  "$adb" shell "$@" 2>&1 | tr -d '\r' | tee -a "$dir/settings.txt"
}

# The settings the loop changes: read back at the boot, restored at the loop's end.
setting_keys=("secure contrast_level" "secure theme_customization_overlay_packages" "system font_scale"
  "secure font_weight_adjustment" "global debug.force_rtl" "global animator_duration_scale"
  "global transition_animation_scale" "global window_animation_scale")
declare -A original
save_settings() {
  local key
  for key in "${setting_keys[@]}"; do original[$key]=$(device settings get $key); done
}
# A setting unset at the boot gets the value the device read at the boot
# written back before it is deleted: a delete alone leaves the system on the
# last value written (run 51616845081: ValueAnimator's scale stayed 0 and
# Configuration.fontWeightAdjustment 300 after their deletes). The values are
# the boot's reads, before any setting was written (P-4's [context] in that
# run: animator_duration_scale 1.0, font_weight_adjustment 0, contrast 0.0),
# and debug.force_rtl's off.
declare -A boot_value=(["global animator_duration_scale"]=1.0 ["secure font_weight_adjustment"]=0
  ["secure contrast_level"]=0.0 ["global debug.force_rtl"]=0)
restore_settings() {
  local key value
  for key in "${setting_keys[@]}"; do
    value=${original[$key]}
    if [ "$value" = null ] || [ -z "$value" ]; then
      [ -n "${boot_value[$key]+set}" ] && device settings put $key "${boot_value[$key]}" >/dev/null
      device settings delete $key >/dev/null
    else device settings put $key "'$value'" >/dev/null; fi
  done
  device setprop debug.force_rtl 0 >/dev/null
  device cmd uimode night no >/dev/null
  device cmd locale set-app-locales $package --user 0 >/dev/null
  device wm density reset >/dev/null
}

# The device's palette as the overlay manager resolves it; waits up to 20 s for
# it to change from <before>, then 5 s more: wait_palette <before>.
palette() { "$adb" shell cmd overlay lookup android android:color/system_accent1_500 2>&1 | tr -d '\r'; }
wait_palette() {
  local before=$1 start=$SECONDS now
  while [ $((SECONDS - start)) -lt 20 ]; do
    now=$(palette)
    [ "$now" != "$before" ] && break
    sleep 1
  done
  echo "palette after $((SECONDS - start)) s: $(palette) (before: $before)" >>"$dir/settings.txt"
  sleep 5
}

# P-1: a seed (default: none set), a contrast level and night mode; the API
# reads and the specimen sheet in the dynamic schemes.
p1() {
  local seed=$1 contrast=$2 night=$3 variant before
  variant="seed-${seed}_contrast-${contrast}"
  [ "$night" = yes ] && variant="night_$variant"
  before=$(palette)
  if [ "$seed" = default ]; then device settings delete secure theme_customization_overlay_packages >/dev/null
  else device settings put secure theme_customization_overlay_packages \
    "'{\"android.theme.customization.system_palette\":\"$seed\",\"android.theme.customization.theme_style\":\"TONAL_SPOT\"}'" >/dev/null; fi
  device settings put secure contrast_level "$contrast" >/dev/null
  device cmd uimode night "$night" >/dev/null
  wait_palette "$before"
  instrument "P-1-$variant" 1500 "$package.SettingsTest#colors,$package.SpecimenTest#sheet" \
    -e pass P-1 -e variant "$variant" -e schemes dynamic
}

# P-2: the text reads and the sheet at the font scale, bold text or density set.
p2() {
  local variant=$1
  sleep 3
  instrument "P-2-$variant" 1500 "$package.SettingsTest#text,$package.SpecimenTest#sheet" -e pass P-2 -e variant "$variant"
}

# P-3: the arrows, the Tab walk and the sheet in a locale or forced right to
# left; <direction> (ltr or rtl) is the layout the setting must give, which
# SettingsTest#direction checks: p3 <variant> <direction>.
p3() {
  local variant=$1 direction=$2
  sleep 3
  instrument "P-3-$variant" 1500 "$package.SettingsTest#direction,$package.SpecimenTest#sheet" -e pass P-3 -e variant "$variant" \
    -e expect_direction "$direction"
}

# P-6: the scroll and motion frames at the animation scales set.
p6() {
  local variant=$1
  sleep 3
  instrument "P-6-$variant" 900 "$package.FrameTest#scroll,$package.FrameTest#motion" -e variant "$variant"
}

for run in 1 2; do
  dir="$out/run$run"
  mkdir -p "$dir/capture"
  : >"$dir/settings.txt"
  rm -rf "$ANDROID_AVD_HOME"
  mkdir -p "$avd"
  printf 'avd.ini.encoding=UTF-8\npath=%s\ntarget=android-%s\n' "$avd" "$image" >"$ANDROID_AVD_HOME/host.ini"
  cat >"$avd/config.ini" <<CONFIG
avd.ini.encoding=UTF-8
abi.type=x86_64
hw.cpu.arch=x86_64
hw.cpu.ncore=4
hw.ramSize=4096
disk.dataPartition.size=6G
image.sysdir.1=$image_dir/
tag.id=$image_tag
PlayStore.enabled=false
hw.lcd.width=720
hw.lcd.height=1280
hw.lcd.density=320
hw.gpu.enabled=yes
hw.gpu.mode=swiftshader_indirect
hw.keyboard=yes
hw.mainKeys=no
hw.camera.back=none
hw.camera.front=none
hw.audioInput=no
hw.audioOutput=no
fastboot.forceColdBoot=yes
CONFIG
  cp "$avd/config.ini" "$dir/config.ini"

  "$emulator" -avd host -no-window -no-audio -no-boot-anim -no-snapshot -wipe-data \
    -gpu swiftshader_indirect -accel on -no-metrics >"$dir/emulator.txt" 2>&1 &
  emulator_pid=$!
  timeout 600 "$adb" wait-for-device || fail "run $run: no device in 600 s"
  start=$SECONDS
  until [ "$("$adb" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ]; do
    if ! kill -0 "$emulator_pid" 2>/dev/null; then tail -n 40 "$dir/emulator.txt"; fail "run $run: the emulator exited"; fi
    if [ $((SECONDS - start)) -gt 900 ]; then tail -n 40 "$dir/emulator.txt"; fail "run $run: no boot in 900 s"; fi
    sleep 5
  done
  note "run $run: booted in $((SECONDS - start)) s"
  "$adb" shell svc power stayon true
  "$adb" shell settings put system screen_off_timeout 2147483647
  "$adb" shell input keyevent KEYCODE_WAKEUP
  "$adb" shell wm dismiss-keyguard
  "$adb" shell getprop >"$dir/getprop.txt"
  { "$adb" shell getconf PAGE_SIZE; "$adb" shell wm size; "$adb" shell wm density; } >"$dir/display.txt" 2>&1
  "$adb" install -r -t "$apk" >"$dir/install.txt" 2>&1
  "$adb" install -r -t "$test_apk" >>"$dir/install.txt" 2>&1
  note "run $run: install $(tr '\r\n' '  ' <"$dir/install.txt")"
  "$adb" logcat -c
  save_settings

  if selected E-1; then
    instrument E-1 2400 "$package.CaptureTest"
    grep -q '^OK (50 tests)' "$dir/instrument-E-1.txt" || { note "run $run: CaptureTest did not run 50 tests"; failed=1; }
  fi
  # E-2 to E-4, the AH-pass and all-hosts reads of the 0.8.0 measurement plan
  # (ButtonGroupTest goes with E-2), into files/measure.
  existing=""
  selected E-2 && existing="$existing,$package.MeasureTest,$package.ButtonGroupTest"
  selected E-3 && existing="$existing,$package.RippleTest"
  selected E-4 && existing="$existing,$package.AllHostsTest"
  [ -n "$existing" ] && instrument E-2-4 1200 "${existing#,}"

  # The new passes at the default settings.
  selected P-4 && instrument P-4 2400 "$package.SpecimenTest#geometry" -e variant default
  selected P-5 && instrument P-5 900 "$package.SpecimenTest#decorations" -e variant default
  selected P-8 && instrument P-8 1200 "$package.FrameClockTest" -e variant default
  selected P-9 && instrument P-9 900 "$package.SpecimenTest#shadows" -e variant default
  selected P-11 && instrument P-11 600 "$package.FrameTest#dialog" -e variant default
  # P-11 again with every animation scale at 10: the dialog's motion ten times
  # slower, sampled ten times more densely at the emulator's frame rate (its
  # shape is checked against the default variant's frames).
  if selected P-11; then
    for key in animator_duration_scale transition_animation_scale window_animation_scale; do
      device settings put global $key 10 >/dev/null
    done
    sleep 3
    instrument P-11-animation_scale-10 900 "$package.FrameTest#dialog" -e variant animation_scale-10
    restore_settings
    sleep 3
  fi

  # The settings loop: each setting set, the activity restarted (a new
  # instrumentation process), its class run; densities last.
  if selected P-1; then
    for seed in default 6750A4 0000FF; do
      for contrast in 0.0 0.5 1.0; do p1 "$seed" "$contrast" no; done
    done
    for contrast in 0.0 0.5 1.0; do p1 default "$contrast" yes; done
    restore_settings
    wait_palette "$(palette)"
  fi
  if selected P-3; then
    p3 default ltr
    for locale in ar he; do
      device cmd locale set-app-locales $package --user 0 --locales "$locale" >/dev/null
      p3 "locale-$locale" rtl
    done
    device cmd locale set-app-locales $package --user 0 --locales en-US >/dev/null
    device settings put global debug.force_rtl 1 >/dev/null
    device setprop debug.force_rtl 1 >/dev/null
    p3 force_rtl rtl
    restore_settings
  fi
  if selected P-6; then
    for scale in 0 0.5 1 2; do
      device settings put global animator_duration_scale "$scale" >/dev/null
      p6 "animator_scale-$scale"
    done
    for key in animator_duration_scale transition_animation_scale window_animation_scale; do
      device settings put global $key 0 >/dev/null
    done
    p6 remove_animations
    restore_settings
    sleep 3
    instrument P-6-night 600 "$package.FrameTest#night" -e variant default
    device cmd uimode night no >/dev/null
  fi
  if selected P-2; then
    for scale in 0.85 1.0 1.15 1.3 1.5 1.8 2.0; do
      device settings put system font_scale "$scale" >/dev/null
      p2 "font_scale-$scale"
    done
    restore_settings
    device settings put secure font_weight_adjustment 300 >/dev/null
    p2 bold_text-300
    restore_settings
  fi
  if selected P-2 || selected P-4; then
    for density in 160 420 480 320; do
      device wm density "$density" >/dev/null
      selected P-2 && p2 "density-$density"
      if [ "$density" = 420 ] && selected P-4; then
        sleep 3
        instrument P-4-density-420 2400 "$package.SpecimenTest#geometry" -e variant density-420
      fi
    done
    device wm density reset >/dev/null
  fi
  restore_settings
  sleep 3

  selected P-7 && instrument P-7 1200 "$package.InteractionTest" -e variant default
  selected P-10 && instrument P-10 600 "$package.WindowTest" -e variant default
  restore_settings

  "$adb" logcat -d >"$dir/logcat.txt" 2>&1
  "$adb" exec-out run-as $package tar -cf - -C files capture | tar -xf - -C "$dir"
  "$adb" exec-out run-as $package tar -cf - -C files measure | tar -xf - -C "$dir"
  # P-11's screen recordings (screenrecord writes them as the shell user).
  if [ "$("$adb" shell '[ -d /data/local/tmp/records ] && echo yes' | tr -d '\r')" = yes ]; then
    "$adb" exec-out tar -cf - -C /data/local/tmp records | tar -xf - -C "$dir"
    note "run $run: records: $(cd "$dir/records" && ls -l | tr '\n' ' ')"
  fi
  if [ -d "$dir/measure" ]; then
    (cd "$dir/measure" && cat $(find . -maxdepth 1 -name 'ripple-*.toml' | sort) >ripple.toml 2>/dev/null \
      && find . -maxdepth 1 -name 'ripple-*.toml' -delete)
    python3 -I "$host/measure.py" merge "$dir" | tee -a "$log"
  fi
  mkdir -p "$dir/system-fonts"
  for file in /system/etc/fonts.xml /system/etc/font_fallback.xml /system/etc/fonts_customization.xml; do
    "$adb" shell cat "$file" >"$dir/system-fonts/$(basename "$file")" 2>&1
  done
  "$adb" shell ls -l /system/fonts >"$dir/system-fonts/system-fonts-ls.txt" 2>&1
  note "run $run: $(find "$dir/measure" -name '*.png' 2>/dev/null | wc -l) measure PNGs"
  note "run $run: $(find "$dir/capture" -name '*.png' | wc -l) PNGs"
  if [ -f "$dir/capture/device.toml" ]; then
    (cd "$dir/capture" && cat device.toml $(find . -name '*.toml' ! -name device.toml ! -name index.toml | sort) \
      >index.toml && find . -name '*.toml' ! -name index.toml -delete)
  fi
  "$adb" emu kill >/dev/null 2>&1
  for _ in $(seq 60); do kill -0 "$emulator_pid" 2>/dev/null || break; sleep 1; done
  kill -9 "$emulator_pid" 2>/dev/null
  wait "$emulator_pid" 2>/dev/null
done

if selected E-1; then
  pngs=$(find "$out/run1/capture" -name '*.png' | wc -l)
  [ "$pngs" -eq 50 ] || { note "run 1 wrote $pngs PNGs, not 50"; failed=1; }
fi
manifest "$out/run1" >"$out/run1.sha256"
manifest "$out/run2" >"$out/run2.sha256"
python3 -I "$host/measure.py" compare "$out/run1" "$out/run2" "$out/compare.txt" >"$out/compare-summary.txt" 2>&1
compared=$?
tee -a "$log" <"$out/compare-summary.txt"
if [ $compared -eq 0 ]; then
  note "run 1 and run 2: every byte-compared file identical (compare.txt lists the device-clock differences)"
else
  note "run 1 and run 2 differ in byte-compared files (compare.txt):"
  grep -E '^(DIFFERS|MISSING)' "$out/compare.txt" | tee -a "$log"
  failed=1
fi
(cd "$out/run1/capture" && find . -name '*.png' -print | sort | xargs -r sha256sum) >"$out/sha256.txt"

prop() { grep -m1 "^\[$1\]" "$out/run1/getprop.txt" | sed 's/^[^:]*: \[\(.*\)\]\r*$/\1/'; }
sdk_line() { grep -m1 "^$1	" "$out/sdk.txt"; }
field() { echo "$1" | cut -f"$2"; }
{
  image_line=$(sdk_line "$image_path")
  emulator_line=$(sdk_line emulator)
  echo "[system_image]"
  echo "package = \"$image_path\""
  echo "revision = $image_revision"
  echo "archive = \"$repository/$image_archive\""
  echo "sha1 = \"$image_sha1\""
  echo "sha256 = \"$(field "$image_line" 5 | cut -d: -f2)\""
  echo "fingerprint = \"$(prop ro.build.fingerprint)\""
  echo "sdk = \"$(prop ro.build.version.sdk)\""
  echo "sdk_full = \"$(prop ro.build.version.sdk_full)\""
  echo "release = \"$(prop ro.build.version.release)\""
  echo "page_size = \"$(head -n 1 "$out/run1/display.txt" | tr -d '\r')\""
  echo
  echo "[emulator]"
  echo "revision = \"$(field "$emulator_line" 2)\""
  echo "archive = \"$repository/$(field "$emulator_line" 3)\""
  echo "sha256 = \"$(field "$emulator_line" 5 | cut -d: -f2)\""
  echo "version = \"$(grep -m1 -o 'Android emulator version .*' "$out/run1/emulator.txt")\""
  echo "gpu = \"swiftshader_indirect\""
  echo "avd = \"720x1280, 320 dpi\""
  echo
  echo "[sdk]"
  while IFS='	' read -r path revision archive sha1 sha256; do
    echo "\"$path\" = { revision = \"$revision\", archive = \"$archive\", ${sha256/:/ = \"}\" }"
  done <"$out/sdk.txt"
  echo
  echo "[compose]"
  grep -E -- '--- androidx\.compose[.:]' "$out/dependencies.txt" | grep -v ' (c)$' | sed -E 's/^[-| +\\]*//' \
    | awk '{ split($1, c, ":"); v = c[3]; for (i = 2; i < NF; i++) if ($i == "->") v = $(i + 1)
             print "\"" c[1] ":" c[2] "\" = \"" v "\"" }' | sort -u
  echo
  echo "[build]"
  echo "gradle = \"$(grep -m1 '^Gradle ' "$out/gradle-version.txt" | cut -d' ' -f2)\""
  for module in com.android.tools.build:gradle org.jetbrains.kotlin:kotlin-gradle-plugin; do
    echo "\"$module\" = \"$(grep -oE "$module:[^ ]+( -> [^ ]+)?" "$out/build-environment.txt" | head -n 1 \
      | sed -E 's/.* -> //; s/^[^:]+:[^:]+://')\""
  done
  echo "java = \"$(java -version 2>&1 | head -n 1 | tr -d '"')\""
  echo
  echo "[runner]"
  echo "image = \"${ImageOS:-?} ${ImageVersion:-?}\""
  echo "cpu = \"$(grep -m1 '^model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ //')\""
} >"$out/index.toml"
cat "$out/index.toml"
chmod -R a+rX "$out"
exit $failed
