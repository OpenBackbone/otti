# Host discovery fixtures

All addresses, MAC addresses and interface names are documentation-only
synthetic values. The macOS fixtures follow the layout of `netstat -rn`,
`scutil --dns`, `arp -an` and `ndp -an` captured on macOS, with synthetic values
and added malformed, duplicate, incomplete, permanent, multicast/broadcast
pseudo, loopback, AWDL and LLW cases. macOS prints unpadded colon-separated MAC
octets such as `2:0:0:aa:bb:30` and `1:0:5e:0:0:fb`. The commands match the macOS
manuals: [`netstat(1)`](https://keith.github.io/xcode-man-pages/netstat.1.html),
[`scutil(1)`](https://keith.github.io/xcode-man-pages/scutil.1.html),
[`arp(8)`](https://keith.github.io/xcode-man-pages/arp.8.html) and
[`ndp(8)`](https://keith.github.io/xcode-man-pages/ndp.8.html).

The Linux fixtures follow the documented output formats of iproute2
(`ip route show default`, `ip -6 route show default`, `ip -4/-6 neigh show`) and
net-tools (`route -n`, `arp -an`), systemd-resolved (`resolvectl status`) and
`/etc/resolv.conf`. They were source-grounded from those tools' documentation
([`ip-route(8)`](https://man7.org/linux/man-pages/man8/ip-route.8.html),
[`ip-neighbour(8)`](https://man7.org/linux/man-pages/man8/ip-neighbour.8.html),
[`route(8)`](https://man7.org/linux/man-pages/man8/route.8.html),
[`arp(8)`](https://man7.org/linux/man-pages/man8/arp.8.html),
[`resolvectl(1)`](https://www.freedesktop.org/software/systemd/man/latest/resolvectl.html),
[`resolv.conf(5)`](https://man7.org/linux/man-pages/man5/resolv.conf.5.html))
rather than captured on a Linux host in this environment.
`linux_gateways_parser.txt` combines rows from the three supported gateway
formats to cover the parser, and `linux_ip_neigh.txt` adds hyphenated and
Cisco-dotted MAC spellings, malformed lines, duplicates, incomplete entries,
multicast/broadcast pseudo entries and skipped loopback interfaces. Linux
iproute2 prints padded `%02x` MAC octets such as `02:00:00:aa:bb:30`; discovery
normalizes both macOS and Linux spellings to padded lowercase
colon-separated MAC addresses.
