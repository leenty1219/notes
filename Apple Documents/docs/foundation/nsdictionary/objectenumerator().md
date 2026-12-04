---
title: "objectEnumerator()"
path: /documentation/foundation/nsdictionary/objectenumerator()
url: https://developer.apple.com/documentation/foundation/nsdictionary/objectenumerator()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectEnumerator()

*Instance Method*

Returns an enumerator object that lets you access each value in the dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectEnumerator() -> NSEnumerator
```

## Return Value

An enumerator object that lets you access each value in the dictionary.

## Discussion

The following code fragment illustrates how you might use the method.

```objc
NSEnumerator *enumerator = [myDictionary objectEnumerator];
id value;
 
while ((value = [enumerator nextObject])) {
    /* code that acts on the dictionary’s values */
}
```

If you use this method with instances of mutable subclasses of `NSDictionary`, your code should not modify the entries during enumeration. If you intend to modify the entries, use the [`allValues`](allvalues.md) method to create a “snapshot” of the dictionary’s values. Work from this snapshot to modify the values.

### Special Considerations

It is more efficient to use the fast enumeration protocol (see [`NSFastEnumeration`](../nsfastenumeration.md)). Fast enumeration is available in macOS 10.5 and later and iOS 2.0 and later.

## See Also

### Related Documentation

- [`nextObject()`](../nsenumerator/nextobject().md) — Returns the next object from the collection being enumerated.

### Enumerating Dictionaries

- [`keyEnumerator()`](keyenumerator().md) — Provides an enumerator to access the keys in the dictionary.
- [`enumerateKeysAndObjects(_:)`](enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.
- [`enumerateKeysAndObjects(options:using:)`](enumeratekeysandobjects(options_using_)~e122ee.md) — Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.
- [`makeIterator()`](makeiterator().md) — Returns an iterator over the elements of this sequence.
