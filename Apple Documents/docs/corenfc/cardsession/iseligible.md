---
title: "isEligible"
path: /documentation/corenfc/cardsession/iseligible
url: https://developer.apple.com/documentation/corenfc/cardsession/iseligible
kind: property
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# isEligible

*Type Property*

A property that indicates whether the current system supports card session functionality.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
static var isEligible: Bool { get async }
```

## Discussion

Query this property before calling [`init()`](init().md) to avoid showing a system card session UI on ineligible devices.

## See Also

### Determining card session availability

- [`isSupported`](issupported.md) — A property that indicates whether the current device supports card session functionality.
