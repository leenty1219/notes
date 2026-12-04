---
title: "isSupported"
path: /documentation/corenfc/cardsession/issupported
url: https://developer.apple.com/documentation/corenfc/cardsession/issupported
kind: property
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# isSupported

*Type Property*

A property that indicates whether the current device supports card session functionality.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
class var isSupported: Bool { get }
```

## Discussion

Query this property before calling [`init()`](init().md) to avoid raising [`fatalError(_:file:line:)`](../../swift/fatalerror(__file_line_)~6660e6.md) on ineligible devices.

## See Also

### Determining card session availability

- [`isEligible`](iseligible.md) — A property that indicates whether the current system supports card session functionality.
