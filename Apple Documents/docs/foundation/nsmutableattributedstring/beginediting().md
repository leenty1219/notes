---
title: "beginEditing()"
path: /documentation/foundation/nsmutableattributedstring/beginediting()
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/beginediting()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# beginEditing()

*Instance Method*

Begins the buffering of changes to the string’s characters and attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func beginEditing()
```

## Discussion

Override this method in a subclass to buffer or optimize a series of changes to the string’s characters or attributes. The string continues to buffer text until you call [`endEditing()`](endediting().md), at which time it consolidates the changes and notifies observers.

You can nest pairs of [`beginEditing()`](beginediting().md) and [`endEditing()`](endediting().md) messages.

## See Also

### Grouping Changes

- [`endEditing()`](endediting().md) — Ends the buffering of changes to the string’s characters and attributes.
