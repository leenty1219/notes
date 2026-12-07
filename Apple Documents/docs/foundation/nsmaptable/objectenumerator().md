---
title: "objectEnumerator()"
path: /documentation/foundation/nsmaptable/objectenumerator()
url: https://developer.apple.com/documentation/foundation/nsmaptable/objectenumerator()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectEnumerator()

*Instance Method*

Returns an enumerator object that lets you access each value in the map table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectEnumerator() -> NSEnumerator?
```

## Return Value

An enumerator object that lets you access each value in the map table.

## Discussion

The following code fragment illustrates how you might use the method.

```objc
NSEnumerator *enumerator = [myMapTable objectEnumerator];
id value;
 
while ((value = [enumerator nextObject])) {
    /* code that acts on the map table's values */
}
```

### Special Considerations

It is more efficient to use the fast enumeration protocol (see [`NSFastEnumeration`](../nsfastenumeration.md)).

## See Also

### Accessing Content

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns a the value associated with a given key.
- [`keyEnumerator()`](keyenumerator().md) — Returns an enumerator object that lets you access each key in the map table.
- [`count`](count.md) — The number of key-value pairs in the map table.
