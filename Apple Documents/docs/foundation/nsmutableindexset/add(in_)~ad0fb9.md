---
title: "add(in:)"
path: /documentation/foundation/nsmutableindexset/add(in:)
url: https://developer.apple.com/documentation/foundation/nsmutableindexset/add(in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# add(in:)

*Instance Method*

Adds the indexes in an index range to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func add(in range: NSRange)
```

## Parameters

- `range`: Index range to add. Must be in the range `0 .. NSNotFound - 1`.

## Discussion

This method raises an [`rangeException`](../nsexceptionname/rangeexception.md) when `range` would add an index that exceeds the maximum allowed value for unsigned integers.

## See Also

### Adding Indexes

- [`add(_:)`](add(__)-6dtkj~847655.md) — Adds an index  to the receiver.
- [`add(_:)`](add(__)-6zmti~718a96.md) — Adds the indexes in an index set to the receiver.
