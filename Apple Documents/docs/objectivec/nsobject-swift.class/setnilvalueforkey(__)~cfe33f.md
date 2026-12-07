---
title: "setNilValueForKey(_:)"
path: /documentation/objectivec/nsobject-swift.class/setnilvalueforkey(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setnilvalueforkey(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setNilValueForKey(_:)

*Instance Method*

Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it’s given a `nil` value for a scalar value (such as an `int` or `float`).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setNilValueForKey(_ key: String)
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Discussion

Subclasses can override this method to handle the request in some other way, such as by substituting `0` or a sentinel value for `nil` and invoking [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) again or setting the variable directly. The default implementation raises an `NSInvalidArgumentException`.

## See Also

### Setting Values

- [`setValue(_:forKeyPath:)`](setvalue(__forkeypath_)~29e1fc.md) — Sets the value for the property identified by a given key path to a given value.
- [`setValuesForKeys(_:)`](setvaluesforkeys(__)~8a1a7f.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the property of the receiver specified by a given key to a given value.
- [`setValue(_:forUndefinedKey:)`](setvalue(__forundefinedkey_)~07e6b7.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it finds no property for a given key.
