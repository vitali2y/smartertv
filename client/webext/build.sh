#!/bin/bash

#
# Build FF extension (SmarterTV Control Panel)
#
# cd client/webext && ./build.sh && cd -
#

# extract version from server Cargo.toml
VERSION=$(grep -m1 '^version =' ../../server/Cargo.toml | cut -d'"' -f2)
if [ -z "$VERSION" ]; then
    echo "Warning: Could not extract version from Cargo.toml, using 'unknown'"
    VERSION="unknown"
fi

mkdir -p target/

TMPDIR=$(mktemp -d)

# copy files to temp directory
tar -chv icons/{smartertv_128.png,smartertv_64.png,smartertv_32.png} panel/{panel.js,panel.css,baza.js} api.js background.js manifest.json panel.pug icons.pug | tar -x -C "$TMPDIR/"

cd $TMPDIR/

# copy api.js to panel/ directory so panel.html can find it
cp api.js panel/api.js

# for extension build, use the original files
API_JS="api.js"
PANEL_JS="panel.js"

# embed version, build mode, and script names into panel.pug
sed -i "s/{{VERSION}}/$VERSION/g" manifest.json
sed -i "s/{{VERSION}}/$VERSION/g" panel.pug
sed -i "s/{{VERSION}}/$VERSION/g" panel/panel.js
sed -i "s/{{BUILD_MODE}}/extension/g" panel.pug
sed -i "s/{{API_JS}}/$API_JS/g" panel.pug
sed -i "s/{{PANEL_JS}}/$PANEL_JS/g" panel.pug

# process Pug template
pug -P -o ./panel/ ./panel.pug

# minify JavaScript files
# NOTE: api.js is minified at root, but we also need panel/api.js minified
mni api.js background.js --preset prod --outdir ./
mni panel/{panel.js,panel.css,baza.js,api.js} --preset prod --outdir panel/

# create versioned XPI
zip smartertv.zip *.js icons/* panel/* manifest.json

cd -

mv $TMPDIR/smartertv.zip ./target/smartertv-$VERSION.xpi

echo "done: ./target/smartertv-$VERSION.xpi"
