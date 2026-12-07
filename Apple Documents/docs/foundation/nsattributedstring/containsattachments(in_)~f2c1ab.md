---
title: "containsAttachments(in:)"
path: /documentation/foundation/nsattributedstring/containsattachments(in:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/containsattachments(in:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# containsAttachments(in:)

*Instance Method*

Returns a Boolean value that indicates if the attributed string contains an attachment in the specified range.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func containsAttachments(in range: NSRange) -> Bool
```

## Parameters

- `range`: The range.

## Return Value

[`true`](../../swift/true.md) if the attributed string contains a property configured as [`attachment`](key/attachment.md) with [`character`](../../appkit/nstextattachment/character.md) in `range`; otherwise, [`false`](../../swift/false.md).

## See Also

### Getting metrics for the string

- [`size()`](size().md) — Returns the size necessary to draw the string.
- [`boundingRect(with:options:context:)`](boundingrect(with_options_context_)~539ed2.md) — Returns the bounding rectangle necessary to draw the string.
