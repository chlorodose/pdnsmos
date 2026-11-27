#!/bin/sh
set -eu
if [ -d /firewall ]; then
    geoip_source=/geoip/cn.txt
    geoip_target=/firewall/R_geoip-cn.txt
    if [ ! -s "$geoip_source" ]; then
        echo "Missing or empty GeoIP list: $geoip_source" >&2
        exit 1
    fi
    if ! cmp -s "$geoip_source" "$geoip_target"; then
        geoip_tmp=$(mktemp /firewall/.R_geoip-cn.txt.XXXXXX)
        trap 'rm -f "$geoip_tmp"' EXIT
        cat "$geoip_source" > "$geoip_tmp"
        if [ -f "$geoip_target" ]; then
            chown --reference="$geoip_target" "$geoip_tmp"
            chmod --reference="$geoip_target" "$geoip_tmp"
        else
            chmod 0644 "$geoip_tmp"
        fi
        mv -fT "$geoip_tmp" "$geoip_target"
        trap - EXIT
    fi
fi

export LUA_PATH="/app/lua/?.lua"
exec dnsdist --disable-syslog --config /data/config.lua "$@"
