---
title: "setValue(_:forKeyPath:)"
path: /documentation/objectivec/nsobject-swift.class/setvalue(_:forkeypath:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setvalue(_:forkeypath:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# setValue(_:forKeyPath:)

*Instance Method*

Sets the value for the property identified by a given key path to a given value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func setValue(_ value: Any?, forKeyPath keyPath: String)
```

## Parameters

- `value`: The value for the property identified by `keyPath`.
- `keyPath`: A key path of the form relationship.property (with one or more relationships): for example “department.name” or “department.manager.lastName.”

## Discussion

The default implementation of this method gets the destination object for each relationship using [`value(forKey:)`](value(forkey_)~1e7783.md), and sends the final object a [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) message.

### Special Considerations

When using this method, and the destination object does not implement an accessor for the value, the default behavior is for that object to retain `value` rather than copy or assign `value`.

## See Also

### Related Documentation

- [`value(forKeyPath:)`](value(forkeypath_)~9103f5.md) — Returns the value for the derived property identified by a given key path.

### Setting Values

- [`setValuesForKeys(_:)`](setvaluesforkeys(__)~8a1a7f.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.
- [`setNilValueForKey(_:)`](setnilvalueforkey(__)~cfe33f.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it’s given a `nil` value for a scalar value (such as an `int` or `float`).
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the property of the receiver specified by a given key to a given value.
- [`setValue(_:forUndefinedKey:)`](setvalue(__forundefinedkey_)~07e6b7.md) — Invoked by [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) when it finds no property for a given key.
