---
title: "OSLogPointerFormat.timespec"
path: /documentation/os/oslogpointerformat/timespec
url: https://developer.apple.com/documentation/os/oslogpointerformat/timespec
kind: case
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# OSLogPointerFormat.timespec

*Case*

An option to display the pointer bytes as a time specification.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
case timespec
```

## Discussion

This option prints an easily readable `timespec` structure.

## See Also

### Getting the Format Options

- [`OSLogPointerFormat.none`](none.md) — An option to treat the pointer as raw bytes, and not format it.
- [`OSLogPointerFormat.ipv6Address`](ipv6address.md) — An option to display the pointer bytes as an IPv6 network address.
- [`OSLogPointerFormat.sockaddr`](sockaddr.md) — An option to display the pointer bytes as a socket address.
- [`OSLogPointerFormat.timeval`](timeval.md) — An option to display the pointer bytes as a time value.
- [`OSLogPointerFormat.uuid`](uuid.md) — An option to display the pointer bytes as a formatted UUID.
