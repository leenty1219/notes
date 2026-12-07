---
title: "isAvailable"
path: /documentation/corenfc/nfctag-swift.enum/isavailable
url: https://developer.apple.com/documentation/corenfc/nfctag-swift.enum/isavailable
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+"
---

# isAvailable

*Instance Property*

A Boolean value that indicates whether a detected tag is available.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+

```swift
var isAvailable: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) when the tag is available in the current reader session. When a tag is removed from an RF field, it becomes unavailable.
