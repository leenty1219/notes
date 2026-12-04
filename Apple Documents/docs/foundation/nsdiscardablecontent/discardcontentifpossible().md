---
title: "discardContentIfPossible()"
path: /documentation/foundation/nsdiscardablecontent/discardcontentifpossible()
url: https://developer.apple.com/documentation/foundation/nsdiscardablecontent/discardcontentifpossible()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# discardContentIfPossible()

*Instance Method*

Called to discard the contents of the receiver if the value of the accessed counter is 0.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func discardContentIfPossible()
```

## Discussion

This method should only discard the contents of the object if the value of the accessed counter is 0. Otherwise, it should do nothing.

## See Also

### Discarding Content

- [`isContentDiscarded()`](iscontentdiscarded().md) — Returns a Boolean value indicating whether the content has been discarded.
