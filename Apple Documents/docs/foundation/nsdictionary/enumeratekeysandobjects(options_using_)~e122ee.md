---
title: "enumerateKeysAndObjects(options:using:)"
path: /documentation/foundation/nsdictionary/enumeratekeysandobjects(options:using:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/enumeratekeysandobjects(options:using:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateKeysAndObjects(options:using:)

*Instance Method*

Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateKeysAndObjects(options opts: NSEnumerationOptions = [], using block: (Any, Any, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `opts`: Enumeration options.
- `block`: A block object to operate on entries in the dictionary.

## Discussion

If the block sets `*stop` to [`true`](../../swift/true.md), the enumeration stops.

## See Also

### Enumerating Dictionaries

- [`keyEnumerator()`](keyenumerator().md) — Provides an enumerator to access the keys in the dictionary.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each value in the dictionary.
- [`enumerateKeysAndObjects(_:)`](enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.
- [`makeIterator()`](makeiterator().md) — Returns an iterator over the elements of this sequence.
