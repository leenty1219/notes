---
title: "objc_getAssociatedObject(_:_:)"
path: /documentation/objectivec/objc_getassociatedobject(_:_:)
url: https://developer.apple.com/documentation/objectivec/objc_getassociatedobject(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_getAssociatedObject(_:_:)

*Function*

Returns the value associated with a given object for a given key.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_getAssociatedObject(_ object: Any, _ key: UnsafeRawPointer) -> Any?
```

## Parameters

- `object`: The source object for the association.
- `key`: The key for the association.

## Return Value

The value associated with the key `key` for `object`.

## See Also

### Associative References

- [`objc_setAssociatedObject(_:_:_:_:)`](objc_setassociatedobject(________)~d4189b.md) — Sets an associated value for a given object using a given key and association policy.
- [`objc_removeAssociatedObjects(_:)`](objc_removeassociatedobjects(__)~0487e3.md) — Removes all associations for a given object.
