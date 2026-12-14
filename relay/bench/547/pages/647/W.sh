#!/usr/bin/env bash
d=$1; shift
cd /d/lab/grade-647/engine && MSYS_NO_PATHCONV=1 node www/play/live.mjs "$@" --dir D:/lab/grade-647/page/$d
