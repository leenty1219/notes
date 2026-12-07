---
title: "isContentDiscarded()"
path: /documentation/foundation/nsdiscardablecontent/iscontentdiscarded()
url: https://developer.apple.com/documentation/foundation/nsdiscardablecontent/iscontentdiscarded()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isContentDiscarded()

*Instance Method*

Returns a Boolean value indicating whether the content has been discarded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isContentDiscarded() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the content has been discarded; otherwise, [`false`](../../swift/false.md).

## See Also

### Discarding Content

- [`discardContentIfPossible()`](discardcontentifpossible().md) — Called to discard the contents of the receiver if the value of the accessed counter is 0.
