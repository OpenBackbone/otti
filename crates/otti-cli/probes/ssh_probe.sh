#!/bin/sh
# Read-only probe for Otti agentless SSH devices.
printf 'machine_id=%s\n' "$(cat /etc/machine-id 2>/dev/null)"
printf 'product_uuid=%s\n' "$(cat /sys/class/dmi/id/product_uuid 2>/dev/null)"
printf 'product_serial=%s\n' "$(cat /sys/class/dmi/id/product_serial 2>/dev/null)"
for address_file in /sys/class/net/*/address; do
  [ -r "$address_file" ] || continue
  interface_name=${address_file%/address}
  interface_name=${interface_name##*/}
  [ "$interface_name" = "lo" ] && continue
  [ -e "${address_file%/address}/device" ] || continue
  printf 'mac=%s\n' "$(cat "$address_file" 2>/dev/null)"
done
