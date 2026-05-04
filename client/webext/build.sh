#!/bin/bash

# Building FF extension
#
# cd client/webext && ./build.sh && cd -
#

TMPDIR=$(mktemp -d)

tar -chv icons/{smartertv_128.png,smartertv_64.png,smartertv_32.png} panel/{panel.js,panel.css,baza.js} api.js background.js manifest.json panel.pug | tar -x -C "$TMPDIR/"

cd $TMPDIR/

pug-cli panel.pug && mv panel.html panel/

mni api.js background.js --preset prod --outdir ./
mni panel/{panel.js,panel.css,baza.js} --preset prod --outdir panel/

zip smartertv.zip *.js icons/* panel/* manifest.json

cd -

mv $TMPDIR/smartertv.zip ./smartertv.xpi

echo "done: ./smartertv.xpi"
