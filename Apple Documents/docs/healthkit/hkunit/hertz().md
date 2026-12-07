---
title: "hertz()"
path: /documentation/healthkit/hkunit/hertz()
url: https://developer.apple.com/documentation/healthkit/hkunit/hertz()
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hertz()

*Type Method*

Returns a HealthKit unit for measuring frequency in hertz.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func hertz() -> Self
```

## Discussion

Hertz represent cycles per second.

## See Also

### Constructing frequency units

- [`hertzUnit(with:)`](hertzunit(with_)~2d8b46.md) — Returns a HealthKit unit for measuring frequency in hertz with the provided prefix.
