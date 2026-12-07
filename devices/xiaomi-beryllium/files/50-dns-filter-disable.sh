#!/bin/sh
# Override postmarketOS 50-dns-filter.sh on Poco F1:
# Grameenphone LTE provides IPv6-only with DNS64 while Wi-Fi is IPv4-only;
# toggling dnsmasq --filter-A / --filter-AAAA on PrimaryConnection changes
# causes IPv4 DNS resolution to break across Wi-Fi/Cellular transitions.
exit 0
