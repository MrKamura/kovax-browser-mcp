#!/bin/bash
# Kovax MCP with proxy support via environment variables
# This script sets up proxy environment variables for Kovax MCP

export http_proxy="http://127.0.0.1:2080"
export https_proxy="http://127.0.0.1:2080"
export HTTP_PROXY="http://127.0.0.1:2080"
export HTTPS_PROXY="http://127.0.0.1:2080"
export no_proxy="localhost,127.0.0.1"
export NO_PROXY="localhost,127.0.0.1"

# Run Kovax MCP with proxy environment
exec "$@"