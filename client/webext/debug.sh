#!/bin/bash

#
# Building web app for debugging with version embedding
#
# cd client/webext && ./debug.sh && cd -
#

BASE_DIR=$(cd "$(dirname "$0")" && pwd)

# extract version from server Cargo.toml
VERSION=$(grep -m1 '^version =' ../../server/Cargo.toml | cut -d'"' -f2)
if [ -z "$VERSION" ]; then
    echo "Warning: Could not extract version from Cargo.toml, using 'unknown'"
    VERSION="unknown"
fi

TMPDIR=$(mktemp -d)

# copy files to temp directory
tar -chv icons/{smartertv_128.png,smartertv_64.png,smartertv_32.png} panel/{panel.js,panel.css,baza.js} api.js background.js manifest.json panel.pug icons.pug | tar -x -C "$TMPDIR/"

cd $TMPDIR/

# for web app debug build, use debug versions of scripts
cp "$BASE_DIR/api_debug.js" api.js
cp "$BASE_DIR/api_debug.js" panel/api.js
cp "$BASE_DIR/panel_debug.js" panel/panel.js

# embed version, build mode, and script names into panel.pug
sed -i "s/{{VERSION}}/$VERSION/g" panel.pug
sed -i "s/{{BUILD_MODE}}/debug/g" panel.pug
sed -i "s/{{API_JS}}/api.js/g" panel.pug
sed -i "s/{{PANEL_JS}}/panel.js/g" panel.pug

pug -P -o ./panel/ ./panel.pug

# minify JavaScript files (optional for debugging - uncomment if needed)
# mni api.js background.js --preset prod --outdir ./
# mni panel/{panel.js,panel.css,baza.js} --preset prod --outdir panel/

cd "$BASE_DIR"

rm -rf target/debug/
mkdir -p target/debug/
cp -r "$TMPDIR"/* target/debug/

# creating start script for hs server
cat > target/debug/panel/start.sh << 'EOF'
#!/bin/bash
echo "starting web app debug server..."
echo "open http://192.168.10.10:8082/panel.html"
hs --ip 192.168.10.10 -p 8082
EOF
chmod +x target/debug/panel/start.sh

echo "done; now follow instructions for: cd ./client/webext/target/debug/panel/ && ./start.sh"
