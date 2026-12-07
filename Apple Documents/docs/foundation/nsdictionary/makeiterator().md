---
title: "makeIterator()"
path: /documentation/foundation/nsdictionary/makeiterator()
url: https://developer.apple.com/documentation/foundation/nsdictionary/makeiterator()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeIterator()

*Instance Method*

Returns an iterator over the elements of this sequence.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func makeIterator() -> NSDictionary.Iterator
```

## Discussion

Complexity: O(1).

## See Also

### Enumerating Dictionaries

- [`keyEnumerator()`](keyenumerator().md) — Provides an enumerator to access the keys in the dictionary.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each value in the dictionary.
- [`enumerateKeysAndObjects(_:)`](enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.
- [`enumerateKeysAndObjects(options:using:)`](enumeratekeysandobjects(options_using_)~e122ee.md) — Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.
