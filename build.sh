#!/bin/sh
set -e
cd "$(dirname "$0")"
docker build --output type=local,dest=dist .
echo "built: dist/app"
