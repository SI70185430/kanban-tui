#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
output_dir=${1:-$source_dir}

# Keep the stylesheet inside the SVG so it works when embedded as an image.
theme_svg() {
  sed '/^<\/svg>/i\
<style>\
@media (prefers-color-scheme: dark) {\
  [fill="#f6f8fa" i] { fill: #161b22; }\
  [fill="white" i], [fill="#ffffff" i] { fill: #0d1117; }\
  [fill="#eaeef2" i] { fill: #21262d; }\
  text { fill: #e6edf3; }\
  [stroke="#8c959f" i] { stroke: #6e7681; }\
  [stroke="#59636e" i] { stroke: #a5aeb8; }\
  [fill="#59636e" i] { fill: #a5aeb8; }\
}\
</style>'
}

render() {
  local diagram=$1
  shift
  "$@" -Tsvg "$source_dir/$diagram.dot" | theme_svg > "$output_dir/$diagram.svg"
}

render components neato -n2
render ui-states neato -n2
