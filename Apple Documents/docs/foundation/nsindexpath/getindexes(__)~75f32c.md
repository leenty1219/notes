---
title: "getIndexes(_:)"
path: /documentation/foundation/nsindexpath/getindexes(_:)
url: https://developer.apple.com/documentation/foundation/nsindexpath/getindexes(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# getIndexes(_:)

*Instance Method*

Copies the objects contained in the index path into indexes.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func getIndexes(_ indexes: UnsafeMutablePointer<Int>)
```

## Parameters

- `indexes`: Pointer to a C array of objects of size at least the length of the index path. On return, the index path’s indexes.

## Discussion

You must allocate the memory for the C array.

## See Also

### Working with Indexes

- [`index(atPosition:)`](index(atposition_)~462988.md) — Provides the value at a particular node in the index path.
- [`getIndexes(_:range:)`](getindexes(__range_)~82dcad.md) — Copies the indexes stored in the index path from the positions specified by the position range into the specified indexes.
