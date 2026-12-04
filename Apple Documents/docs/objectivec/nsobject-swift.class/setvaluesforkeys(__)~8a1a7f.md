---
title: "setValuesForKeys(_:)"
path: /documentation/objectivec/nsobject-swift.class/setvaluesforkeys(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setvaluesforkeys(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setValuesForKeys(_:)

*Instance Method*

Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setValuesForKeys(_ keyedValues: [String : Any])
```

## Parameters

- `keyedValues`: A dictionary whose keys identify properties in the receiver. The values of the properties in the receiver are set to the corresponding values in the dictionary.

## Discussion

The default implementation invokes [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) for each key-value pair, substituting `nil` for `NSNull` values in `keyedValues`.

## See Also

### Related Documentation

- [`dictionaryWithValues(forKeys:)`](dictionarywithvalues(forkeys_)~21d860.md) — Returns a dictionary containing the property values identified by each of the keys in a given array.

### Setting Values

- [`setValue(_:forKeyPath:)`](setvalue(__forkeypath_)~29e1fc.md) — Sets the value for the property identified by a given key path to a given value.
- [`setNilValueForKey(_:)`](setnilvalueforkey(__)~cfe33f.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it’s given a `nil` value for a scalar value (such as an `int` or `float`).
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the property of the receiver specified by a given key to a given value.
- [`setValue(_:forUndefinedKey:)`](setvalue(__forundefinedkey_)~07e6b7.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it finds no property for a given key.
