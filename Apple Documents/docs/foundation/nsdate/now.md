---
title: "now"
path: /documentation/foundation/nsdate/now
url: https://developer.apple.com/documentation/foundation/nsdate/now
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# now

*Type Property*

The current date and time, as of the time of access.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var now: Date { get }
```

## Discussion

This is equivalent to initializing a new instance with `NSDate()` (or `[[NSDate alloc] init]` in Objective-C). The [`NSDate`](../nsdate.md) instance doesn’t automatically update its time after you retrieve it.
