---
title: "setValue(_:forUndefinedKey:)"
path: /documentation/objectivec/nsobject-swift.class/setvalue(_:forundefinedkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setvalue(_:forundefinedkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setValue(_:forUndefinedKey:)

*Instance Method*

Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it finds no property for a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setValue(_ value: Any?, forUndefinedKey key: String)
```

## Parameters

- `value`: The value for the key identified by `key`.
- `key`: A string that is not equal to the name of any of the receiver’s properties.

## Discussion

Subclasses can override this method to handle the request in some other way. The default implementation raises an `NSUndefinedKeyException`.

## See Also

### Related Documentation

- [`value(forUndefinedKey:)`](value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.

### Setting Values

- [`setValue(_:forKeyPath:)`](setvalue(__forkeypath_)~29e1fc.md) — Sets the value for the property identified by a given key path to a given value.
- [`setValuesForKeys(_:)`](setvaluesforkeys(__)~8a1a7f.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.
- [`setNilValueForKey(_:)`](setnilvalueforkey(__)~cfe33f.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it’s given a `nil` value for a scalar value (such as an `int` or `float`).
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the property of the receiver specified by a given key to a given value.
