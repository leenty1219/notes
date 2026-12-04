---
title: "headingAvailable"
path: /documentation/corelocation/cllocationmanager/headingavailable-swift.property
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/headingavailable-swift.property
kind: property
module: Core Location
platforms: "iOS 3.0+ (deprecated 4.0), iPadOS 3.0+ (deprecated 4.0), Mac Catalyst 3.0+ (deprecated 4.0), macOS 10.15+ (deprecated 10.15), visionOS 1.0+ (deprecated 1.0)"
---

# headingAvailable

*Instance Property*

A Boolean value indicating whether the location manager is able to generate heading-related events.

**Availability:** iOS 3.0+ (deprecated 4.0), iPadOS 3.0+ (deprecated 4.0), Mac Catalyst 3.0+ (deprecated 4.0), macOS 10.15+ (deprecated 10.15), visionOS 1.0+ (deprecated 1.0)

```swift
var headingAvailable: Bool { get }
```

## Discussion

Heading data may not be available on all iOS-based devices. You should check the value of this property before asking the location manager to deliver heading-related events.
