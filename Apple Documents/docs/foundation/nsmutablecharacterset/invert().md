---
title: "invert()"
path: /documentation/foundation/nsmutablecharacterset/invert()
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/invert()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invert()

*Instance Method*

Replaces all the characters in the receiver with all the characters it didn’t previously contain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invert()
```

## Discussion

Inverting a mutable character set, whether by [`invert()`](invert().md) or by [`inverted`](../nscharacterset/inverted.md), is much less efficient than inverting an immutable character set with [`inverted`](../nscharacterset/inverted.md).

## See Also

### Related Documentation

- [`inverted`](../nscharacterset/inverted.md) — A character set containing only characters that don’t exist in the receiver.
