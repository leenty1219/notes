---
title: "hasSpaceAvailable"
path: /documentation/foundation/outputstream/hasspaceavailable
url: https://developer.apple.com/documentation/foundation/outputstream/hasspaceavailable
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasSpaceAvailable

*Instance Property*

A boolean value that indicates whether the receiver can be written to.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hasSpaceAvailable: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver can be written to or if a write must be attempted in order to determine if space is available, [`false`](../../swift/false.md) otherwise.

## See Also

### Using Streams

- [`write(_:maxLength:)`](write(__maxlength_)~67d4c4.md) — Writes the contents of a provided data buffer to the receiver.
