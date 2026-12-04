---
title: "useStoredAccessor()"
path: /documentation/objectivec/nsobject-swift.class/usestoredaccessor()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/usestoredaccessor()
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# useStoredAccessor()

*Type Method*

Returns `true` if the stored value methods [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](takestoredvalue(__forkey_)~d7edf0.md) should use private accessor methods in preference to public accessors.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func useStoredAccessor() -> Bool
```

## Discussion

Returning [`NO`](../no.md) causes the stored value methods to use the same accessor method or instance variable search order as the corresponding basic key-value coding methods ([`value(forKey:)`](value(forkey_)~1e7783.md) and [`takeValue(_:forKey:)`](takevalue(__forkey_)~2f769b.md)). The default implementation returns [`YES`](../yes.md).

Applications should use the `valueForKey:` and `setValue:forKey:` methods instead of `storedValueForKey:` and `takeStoredValue:forKey:`.

## See Also

### Deprecated Class Methods

- [`defaultPlaceholder(for:with:)`](defaultplaceholder(for_with_)~f25520.md) — Returns an object that will be used as the placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`setDefaultPlaceholder(_:for:with:)`](setdefaultplaceholder(__for_with_)~880a70.md) — Sets `placeholder` as the default placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
