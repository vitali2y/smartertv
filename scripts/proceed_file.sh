#!/bin/bash

PUBLIC="cordova/www"
ASSETS="cordova/assets"
TARGET="target/debug/smartertv"

proceed_file()
{
    FILE_NAME=$1    # full path to changed file
    FILE_TYPE=$(echo $FILE_NAME | awk '{ split($0, a, "."); print a[2] }')
    echo -e "changed "$FILE_NAME": "
    case $(echo $FILE_NAME | awk '{ a=index(substr($0, length($0)-6), "."); print substr($0, a + length($0)-6) }') in
        "js")
            if [ $(echo $FILE_NAME | awk '{ print index($0, "viui.js") }') -gt 0 ];
            then
                CMD="cp $ASSETS/viui.js "$PUBLIC
            else
                CMD="px -x crypto,zlib,fs,url,http,https,canvas -E $ASSETS/index.js $PUBLIC/bundle.js"
            fi
            echo $CMD; eval $CMD
        ;;
        "css"|"ico"|"json"|"png"|"svg"|"ttf"|"woff"|"woff2")
            CMD="cp $FILE_NAME "$PUBLIC
            echo $CMD; eval $CMD
        ;;
        "pug")
            FILE_NAME_WO_EXT=$(basename -s .pug $FILE_NAME)
            CMD="pug < $FILE_NAME > $PUBLIC/$FILE_NAME_WO_EXT.html"
            echo $CMD; eval $CMD
            sed -i "s/SMARTERTV_VERSION/$($TARGET -v)/g" public/$FILE_NAME_WO_EXT.html
        ;;
        "rs"|"toml"|"sql")
            # pkill -f '^$TARGET' &> /dev/null
            cargo check && RUST_LOG=debug cargo run
        ;;
        *)
            echo "Oops, unexpected file type: "$FILE_TYPE
    esac
}

proceed_file $1
