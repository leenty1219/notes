---
title: "sel_getName(_:)"
path: /documentation/objectivec/sel_getname(_:)
url: https://developer.apple.com/documentation/objectivec/sel_getname(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# sel_getName(_:)

*Function*

Returns the name of the method specified by a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func sel_getName(_ sel: Selector) -> UnsafePointer<CChar>
```

## Parameters

- `sel`: A pointer of type [`SEL`](sel.md). Pass the selector whose name you wish to determine.

## Return Value

A C string indicating the name of the selector.

## See Also

### Working with Selectors

- [`sel_registerName(_:)`](sel_registername(__)~e48e13.md) — Registers a method with the Objective-C runtime system, maps the method name to a selector, and returns the selector value.
- [`sel_getUid(_:)`](sel_getuid(__)~ee6629.md) — Registers a method name with the Objective-C runtime system.
- [`sel_isEqual(_:_:)`](sel_isequal(____)~8dfadd.md) — Returns a Boolean value that indicates whether two selectors are equal.
