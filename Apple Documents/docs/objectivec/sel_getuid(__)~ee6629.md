---
title: "sel_getUid(_:)"
path: /documentation/objectivec/sel_getuid(_:)
url: https://developer.apple.com/documentation/objectivec/sel_getuid(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# sel_getUid(_:)

*Function*

Registers a method name with the Objective-C runtime system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func sel_getUid(_ str: UnsafePointer<CChar>) -> Selector
```

## Parameters

- `str`: A pointer to a C string. Pass the name of the method you wish to register.

## Return Value

A pointer of type [`SEL`](sel.md) specifying the selector for the named method.

## Discussion

The implementation of this method is identical to the implementation of [`sel_registerName(_:)`](sel_registername(__)~e48e13.md).

### Version-Notes

Prior to OS X version 10.0, this method tried to find the selector mapped to the given name and returned `NULL` if the selector was not found. This was changed for safety, because it was observed that many of the callers of this function did not check the return value for `NULL`.

## See Also

### Working with Selectors

- [`sel_getName(_:)`](sel_getname(__)~10c94f.md) — Returns the name of the method specified by a given selector.
- [`sel_registerName(_:)`](sel_registername(__)~e48e13.md) — Registers a method with the Objective-C runtime system, maps the method name to a selector, and returns the selector value.
- [`sel_isEqual(_:_:)`](sel_isequal(____)~8dfadd.md) — Returns a Boolean value that indicates whether two selectors are equal.
