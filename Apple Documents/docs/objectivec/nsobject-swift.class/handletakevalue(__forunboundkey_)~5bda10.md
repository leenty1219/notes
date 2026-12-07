---
title: "handleTakeValue(_:forUnboundKey:)"
path: /documentation/objectivec/nsobject-swift.class/handletakevalue(_:forunboundkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/handletakevalue(_:forunboundkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# handleTakeValue(_:forUnboundKey:)

*Instance Method*

Invoked by [`takeValue(_:forKey:)`](takevalue(__forkey_)~2f769b.md) when it finds no property binding for `key`.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func handleTakeValue(_ value: Any?, forUnboundKey key: String)
```

## See Also

### Deprecated Methods

- [`useStoredAccessor()`](usestoredaccessor().md) — Returns `true` if the stored value methods [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](takestoredvalue(__forkey_)~d7edf0.md) should use private accessor methods in preference to public acce... *(deprecated)*
- [`handleQuery(withUnboundKey:)`](handlequery(withunboundkey_)~990a31.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to `key`. *(deprecated)*
- [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) — Returns the property identified by a given key. *(deprecated)*
- [`takeStoredValue(_:forKey:)`](takestoredvalue(__forkey_)~d7edf0.md) — Sets the value of the property identified by a given key. *(deprecated)*
- [`takeValues(from:)`](takevalues(from_)~09a370.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties *(deprecated)*
- [`takeValue(_:forKeyPath:)`](takevalue(__forkeypath_)~2abbbd.md) — Sets the value for the property identified by `keyPath` to `value`. *(deprecated)*
- [`takeValue(_:forKey:)`](takevalue(__forkey_)~2f769b.md) — Sets the value for the property identified by `key` to `value`. *(deprecated)*
- [`unableToSetNil(forKey:)`](unabletosetnil(forkey_)~ec4e26.md) — Invoked if `key` is represented by a scalar attribute. *(deprecated)*
- [`values(forKeys:)`](values(forkeys_)~fa5975.md) — Returns a dictionary containing as keys the property names in `keys`, with corresponding values being the corresponding property values. *(deprecated)*
