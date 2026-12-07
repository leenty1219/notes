---
title: "objc_removeAssociatedObjects(_:)"
path: /documentation/objectivec/objc_removeassociatedobjects(_:)
url: https://developer.apple.com/documentation/objectivec/objc_removeassociatedobjects(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_removeAssociatedObjects(_:)

*Function*

Removes all associations for a given object.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_removeAssociatedObjects(_ object: Any)
```

## Parameters

- `object`: An object that maintains associated objects.

## Discussion

The main purpose of this function is to make it easy to return an object to a “pristine state”. You should not use this function for general removal of associations from objects, since it also removes associations that other clients may have added to the object. Typically you should use [`objc_setAssociatedObject(_:_:_:_:)`](objc_setassociatedobject(________)~d4189b.md) with a `nil` value to clear an association.

## See Also

### Associative References

- [`objc_setAssociatedObject(_:_:_:_:)`](objc_setassociatedobject(________)~d4189b.md) — Sets an associated value for a given object using a given key and association policy.
- [`objc_getAssociatedObject(_:_:)`](objc_getassociatedobject(____)~75f9e1.md) — Returns the value associated with a given object for a given key.
