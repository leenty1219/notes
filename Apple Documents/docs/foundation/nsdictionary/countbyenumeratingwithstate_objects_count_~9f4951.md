---
title: "countByEnumeratingWithState:objects:count:"
path: /documentation/foundation/nsdictionary/countbyenumeratingwithstate:objects:count:
url: https://developer.apple.com/documentation/foundation/nsdictionary/countbyenumeratingwithstate:objects:count:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# countByEnumeratingWithState:objects:count:

*Instance Method*

Returns by reference a C array of objects over which the sender should iterate.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (NSUInteger) countByEnumeratingWithState:(NSFastEnumerationState *) state objects:(K[]) buffer count:(NSUInteger) len;
```

## Parameters

- `state`: Context information that is used in the enumeration to, in addition to other possibilities, ensure that the collection has not been mutated.
- `buffer`: A C array of objects over which the sender is to iterate.
- `len`: The maximum number of objects to return in `buffer`.

## Return Value

The number of objects returned in `buffer`. Returns `0` when the iteration is finished.

## See Also

### Enumerating Dictionaries

- [`keyEnumerator()`](keyenumerator().md) — Provides an enumerator to access the keys in the dictionary.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each value in the dictionary.
- [`enumerateKeysAndObjects(_:)`](enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.
- [`enumerateKeysAndObjects(options:using:)`](enumeratekeysandobjects(options_using_)~e122ee.md) — Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.
