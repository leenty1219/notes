---
title: "endIndex"
path: /documentation/foundation/data/endindex
url: https://developer.apple.com/documentation/foundation/data/endindex
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endIndex

*Instance Property*

The end index into the data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var endIndex: Data.Index { get }
```

## Discussion

This is the “one-past-the-end” position, and will always be equal to the `count`.

## See Also

### Manipulating Indexes

- [`Data.Index`](index.md) — A type used to indicate a position in a data’s buffer.
- [`startIndex`](startindex.md) — The beginning index into the data.
- [`index(after:)`](index(after_)~976478.md) — Returns the index that immediately follows the specified index.
- [`index(before:)`](index(before_)~ee7e99.md) — Returns the index that immediately precedes the specified index.
