---
title: "distantPast"
path: /documentation/foundation/nsdate/distantpast
url: https://developer.apple.com/documentation/foundation/nsdate/distantpast
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# distantPast

*Type Property*

A date object representing a date in the distant past.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var distantPast: Date { get }
```

## Return Value

An [`NSDate`](../nsdate.md) object representing a date in the distant past (in terms of centuries).

## Discussion

You can use this object as a control date, a guaranteed temporal boundary.

## See Also

### Getting Temporal Boundaries

- [`distantFuture`](distantfuture.md) — A date object representing a date in the distant future.
