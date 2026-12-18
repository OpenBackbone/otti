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
if command -v otti-agent >/dev/null 2>&1 ||
  [ -e /usr/local/bin/otti-agent ] ||
  [ -e /usr/bin/otti-agent ] ||
  [ -e /etc/otti/agent.yaml ] ||
  [ -e /usr/local/etc/otti/agent.yaml ] ||
  [ -e /etc/systemd/system/otti-agent.service ] ||
  [ -e /usr/lib/systemd/system/otti-agent.service ] ||
  [ -e /Library/LaunchDaemons/io.openbackbone.otti-agent.plist ] ||
  [ -e /var/lib/otti-agent ] ||
  [ -e /root/.local/state/otti-agent ]; then
  printf 'otti_agent=present\n'
fi
