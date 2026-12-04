---
title: "endEditing()"
path: /documentation/foundation/nsmutableattributedstring/endediting()
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/endediting()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endEditing()

*Instance Method*

Ends the buffering of changes to the string’s characters and attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func endEditing()
```

## Discussion

Override this method in a subclass to consolidate changes made since a previous call to [`beginEditing()`](beginediting().md). When you call this method, the string notifies observers of the changes.

The default implementation of this method does nothing. Subclasses such as [`NSTextStorage`](../../appkit/nstextstorage.md) override this method and use it to tell the layout manager to update the text layout.

## See Also

### Related Documentation

- [`processEditing()`](../../appkit/nstextstorage/processediting().md) — Cleans up changes to the text storage object and notifies its delegate and layout managers of changes.

### Grouping Changes

- [`beginEditing()`](beginediting().md) — Begins the buffering of changes to the string’s characters and attributes.
