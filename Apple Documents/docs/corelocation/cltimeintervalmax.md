---
title: "CLTimeIntervalMax"
path: /documentation/corelocation/cltimeintervalmax
url: https://developer.apple.com/documentation/corelocation/cltimeintervalmax
kind: var
module: Core Location
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLTimeIntervalMax

*Global Variable*

A value representing an unlimited amount of time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CLTimeIntervalMax: TimeInterval
```

## Discussion

When scheduling deferred updates, you can use this constant to indicate that a new update should be triggered only after a large time interval has passed.
