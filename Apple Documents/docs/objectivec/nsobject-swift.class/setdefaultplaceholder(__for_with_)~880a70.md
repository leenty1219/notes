---
title: "setDefaultPlaceholder(_:for:with:)"
path: /documentation/objectivec/nsobject-swift.class/setdefaultplaceholder(_:for:with:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setdefaultplaceholder(_:for:with:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 11.0)"
---

# setDefaultPlaceholder(_:for:with:)

*Type Method*

Sets `placeholder` as the default placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified.

**Availability:** macOS 10.0+ (deprecated 11.0)

```swift
class func setDefaultPlaceholder(_ placeholder: Any?, for marker: Any?, with binding: NSBindingName)
```

## Discussion

The `marker` can be `nil` or one of the constants described in [Selection Markers](../../appkit/selection-markers.md).

## See Also

### Related Documentation

- [Cocoa Bindings Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CocoaBindings/CocoaBindings.html#//apple_ref/doc/uid/10000167i)

### Deprecated Class Methods

- [`defaultPlaceholder(for:with:)`](defaultplaceholder(for_with_)~f25520.md) — Returns an object that will be used as the placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`useStoredAccessor()`](usestoredaccessor().md) — Returns `true` if the stored value methods [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](takestoredvalue(__forkey_)~d7edf0.md) should use private accessor methods in preference to public acce... *(deprecated)*
