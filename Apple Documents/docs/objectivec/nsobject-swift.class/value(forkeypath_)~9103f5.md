---
title: "value(forKeyPath:)"
path: /documentation/objectivec/nsobject-swift.class/value(forkeypath:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/value(forkeypath:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# value(forKeyPath:)

*Instance Method*

Returns the value for the derived property identified by a given key path.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func value(forKeyPath keyPath: String) -> Any?
```

## Parameters

- `keyPath`: A key path of the form relationship.property (with one or more relationships); for example “department.name” or “department.manager.lastName”.

## Return Value

The value for the derived property identified by `keyPath`.

## Discussion

The default implementation gets the destination object for each relationship using [`value(forKey:)`](value(forkey_)~1e7783.md) and returns the result of a [`value(forKey:)`](value(forkey_)~1e7783.md) message to the final object.

## See Also

### Related Documentation

- [`setValue(_:forKeyPath:)`](setvalue(__forkeypath_)~29e1fc.md) — Sets the value for the property identified by a given key path to a given value.

### Getting Values

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for the property identified by a given key.
- [`dictionaryWithValues(forKeys:)`](dictionarywithvalues(forkeys_)~21d860.md) — Returns a dictionary containing the property values identified by each of the keys in a given array.
- [`value(forUndefinedKey:)`](value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.
- [`mutableArrayValue(forKey:)`](mutablearrayvalue(forkey_)~84d523.md) — Returns a mutable array proxy that provides read-write access to an ordered to-many relationship specified by a given key.
- [`mutableArrayValue(forKeyPath:)`](mutablearrayvalue(forkeypath_)~47ca31.md) — Returns a mutable array that provides read-write access to the ordered to-many relationship specified by a given key path.
- [`mutableSetValue(forKey:)`](mutablesetvalue(forkey_)~2a9de6.md) — Returns a mutable set proxy that provides read-write access to the unordered to-many relationship specified by a given key.
- [`mutableSetValue(forKeyPath:)`](mutablesetvalue(forkeypath_)~f426a0.md) — Returns a mutable set that provides read-write access to the unordered to-many relationship specified by a given key path.
- [`mutableOrderedSetValue(forKey:)`](mutableorderedsetvalue(forkey_)~a24ea8.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key.
- [`mutableOrderedSetValue(forKeyPath:)`](mutableorderedsetvalue(forkeypath_)~708bf3.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key path.
