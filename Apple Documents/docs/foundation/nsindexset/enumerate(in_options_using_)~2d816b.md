---
title: "enumerate(in:options:using:)"
path: /documentation/foundation/nsindexset/enumerate(in:options:using:)
url: https://developer.apple.com/documentation/foundation/nsindexset/enumerate(in:options:using:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerate(in:options:using:)

*Instance Method*

Executes a given Block using the indexes in the specified range, using the specified enumeration options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerate(in range: NSRange, options opts: NSEnumerationOptions = [], using block: (Int, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `range`: The range to enumerate.
- `opts`: A bitmask that specifies the options for the enumeration (whether it should be performed concurrently and whether it should be performed in reverse order). See [`NSEnumerationOptions`](../nsenumerationoptions.md) for the supported values.
- `block`: The Block to apply to elements in the set.

  The Block takes two arguments:

  - **idx**: The index of the object.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the set. The `stop` argument is an out-only argument. You should only ever set this Boolean to YES within the Block.

## Discussion

This method executes synchronously.

## See Also

### Enumerating Indexes

- [`enumerate(_:)`](enumerate(__)~33a5bf.md) — Executes a given Block using each object in the index set.
- [`enumerate(options:using:)`](enumerate(options_using_)~f0fbd6.md) — Executes a given Block over the index set’s indexes, using the specified enumeration options.
- [`makeIterator()`](makeiterator().md) — Returns an *iterator* over the elements of this *sequence*.
- [`NSIndexSetIterator`](../nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.
