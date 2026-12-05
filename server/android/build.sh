#!/bin/bash

#
# Building Smarter TV Android app (smartertv.apk)
#
# Usage:  ./android/build.sh
#

ANDROID_HOME=/home/vit/.android-240706
NDK_HOME=$PWD/android-ndk-r21e
ANDROID_SDK_ROOT=$ANDROID_HOME
BUILD_TOOLS=$ANDROID_SDK_ROOT/build-tools/34.0.0
PLATFORM=$ANDROID_SDK_ROOT/platforms/android-31/android.jar
PATH=$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/:$ANDROID_HOME/cmdline-tools/latest/bin/:$ANDROID_HOME/platform-tools/:$BUILD_TOOLS:$PATH

# TODO: sed -i "s/{{VERSION}}/$VERSION/g" panel.pug, etc - see client/webext/build.sh

mkdir -p ./android/libs/
echo "compiling Rust code as shared .so lib..."
mkdir -p android/app/src/main/jniLibs/armeabi-v7a
cargo build --target armv7-linux-androideabi --release --features android || exit

F="target/armv7-linux-androideabi/release/libsmartertv.so"
ls -la $F
arm-linux-androideabi-strip $F || exit
file $F; ls -la $F
cp $F android/app/src/main/jniLibs/armeabi-v7a/

cp sources.toml android/libs/

cd android/ || exit

# clean up previous build artifacts
rm -rf ./obj ./gen ./target
mkdir -p ./obj ./gen ./target

echo "compiling Android resources..."
aapt2 compile --dir res -o ./gen/resources.zip

# link resources, generate R.java, and create the base apk structure
aapt2 link \
    -o ./target/smartertv-unaligned.apk \
    -I $PLATFORM \
    --manifest AndroidManifest.xml \
    -A libs \
    --java ./gen \
    --auto-add-overlay \
    ./gen/resources.zip || exit

echo "compiling Java code..."
javac --release 11 \
    -Xlint:deprecation -Xdiags:verbose \
    -d ./obj \
    -classpath $PLATFORM \
    -sourcepath ./src:./gen \
    ./src/com/smartertv/app/SmarterTVActivity.java \
    ./gen/com/smartertv/app/R.java || exit

echo "converting to dex..."
$BUILD_TOOLS/d8 \
    --output ./target \
    --lib $PLATFORM \
    ./obj/com/smartertv/app/*.class || exit

cd target || exit

echo "injecting classes.dex into apk..."
zip -j smartertv-unaligned.apk ./classes.dex || exit

echo "injecting native library into apk..."
mkdir -p lib/armeabi-v7a
cp ../app/src/main/jniLibs/armeabi-v7a/libsmartertv.so lib/armeabi-v7a/
zip smartertv-unaligned.apk lib/armeabi-v7a/libsmartertv.so || exit

cd -

echo "aligning apk..."
$BUILD_TOOLS/zipalign -f 4 ./target/smartertv-unaligned.apk \
    ./target/smartertv-aligned.apk || exit

echo "signing apk..."
if [ ! -f ~/.android/debug.keystore ]; then
    keytool -genkey -v -keystore ~/.android/debug.keystore -storepass android -alias \
        androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 || exit
fi

apksigner sign \
    --ks ~/.android/debug.keystore \
    --ks-pass pass:android \
    --key-pass pass:android \
    --out ./target/smartertv.apk \
    ./target/smartertv-aligned.apk || exit

# # verifying the resulting metadata
# $BUILD_TOOLS/aapt dump badging target/smartertv.apk
# apksigner verify --print-certs --verbose target/smartertv.apk

DST_APK=$(pwd)"/target/smartertv.apk"
echo "done: $DST_APK"; file $DST_APK; ls -la $DST_APK
unzip -l $DST_APK

cd -
