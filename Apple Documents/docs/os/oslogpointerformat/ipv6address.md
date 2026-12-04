---
title: "OSLogPointerFormat.ipv6Address"
path: /documentation/os/oslogpointerformat/ipv6address
url: https://developer.apple.com/documentation/os/oslogpointerformat/ipv6address
kind: case
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSLogPointerFormat.ipv6Address

*Case*

An option to display the pointer bytes as an IPv6 network address.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
case ipv6Address
```

## Discussion

This option formats an `in6_addr` structure as an easily readable string.

## See Also

### Getting the Format Options

- [`OSLogPointerFormat.none`](none.md) — An option to treat the pointer as raw bytes, and not format it.
- [`OSLogPointerFormat.sockaddr`](sockaddr.md) — An option to display the pointer bytes as a socket address.
- [`OSLogPointerFormat.timespec`](timespec.md) — An option to display the pointer bytes as a time specification.
- [`OSLogPointerFormat.timeval`](timeval.md) — An option to display the pointer bytes as a time value.
- [`OSLogPointerFormat.uuid`](uuid.md) — An option to display the pointer bytes as a formatted UUID.
