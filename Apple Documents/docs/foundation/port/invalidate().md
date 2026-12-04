---
title: "invalidate()"
path: /documentation/foundation/port/invalidate()
url: https://developer.apple.com/documentation/foundation/port/invalidate()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidate()

*Instance Method*

Marks the receiver as invalid and posts an [`didBecomeInvalidNotification`](didbecomeinvalidnotification.md) to the default notification center.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invalidate()
```

## Discussion

You must call this method before releasing a port object (or removing strong references to it if your application is garbage collected).

## See Also

### Validation

- [`isValid`](isvalid.md) — A Boolean value that indicates whether the receiver is valid.
