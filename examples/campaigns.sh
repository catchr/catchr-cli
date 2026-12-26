#!/bin/sh
set -eu
catchr query --body - --json < query.json
