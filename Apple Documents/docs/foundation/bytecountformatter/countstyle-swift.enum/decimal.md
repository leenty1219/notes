---
title: "ByteCountFormatter.CountStyle.decimal"
path: /documentation/foundation/bytecountformatter/countstyle-swift.enum/decimal
url: https://developer.apple.com/documentation/foundation/bytecountformatter/countstyle-swift.enum/decimal
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ByteCountFormatter.CountStyle.decimal

*Case*

Causes 1000 bytes to be shown as 1 KB. It is better to use [`ByteCountFormatter.CountStyle.file`](file.md) or [`ByteCountFormatter.CountStyle.memory`](memory.md) in most cases.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case decimal
```

## See Also

### Constants

- [`ByteCountFormatter.CountStyle.file`](file.md) — Specifies display of file byte counts. The actual behavior for this is platform-specific; in macOS 10.8, this uses the decimal style, but that may change over time.
- [`ByteCountFormatter.CountStyle.memory`](memory.md) — Specifies display of memory byte counts. The actual behavior for this is platform-specific; in macOS 10.8, this uses the binary style, but that may change over time.
- [`ByteCountFormatter.CountStyle.binary`](binary.md) — Causes 1024 bytes to be shown as 1 KB. It is better to use [`ByteCountFormatter.CountStyle.file`](file.md) or [`ByteCountFormatter.CountStyle.memory`](memory.md) in most cases.
