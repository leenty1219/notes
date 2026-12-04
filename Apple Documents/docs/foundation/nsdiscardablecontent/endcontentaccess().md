---
title: "endContentAccess()"
path: /documentation/foundation/nsdiscardablecontent/endcontentaccess()
url: https://developer.apple.com/documentation/foundation/nsdiscardablecontent/endcontentaccess()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endContentAccess()

*Instance Method*

Called if the discardable contents are no longer being accessed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func endContentAccess()
```

## Discussion

This method decrements the counter variable of the object, which will usually bring the value of the counter variable back down to 0, which allows the discardable contents of the object to be thrown away if necessary.

## See Also

### Accessing Content

- [`beginContentAccess()`](begincontentaccess().md) — Returns a Boolean value indicating whether the discardable contents are still available and have been successfully accessed.
