---
title: "sel_registerName(_:)"
path: /documentation/objectivec/sel_registername(_:)
url: https://developer.apple.com/documentation/objectivec/sel_registername(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# sel_registerName(_:)

*Function*

Registers a method with the Objective-C runtime system, maps the method name to a selector, and returns the selector value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func sel_registerName(_ str: UnsafePointer<CChar>) -> Selector
```

## Parameters

- `str`: A pointer to a C string. Pass the name of the method you wish to register.

## Return Value

A pointer of type [`SEL`](sel.md) specifying the selector for the named method.

## Discussion

You must register a method name with the Objective-C runtime system to obtain the method’s selector before you can add the method to a class definition. If the method name has already been registered, this function simply returns the selector.

## See Also

### Working with Selectors

- [`sel_getName(_:)`](sel_getname(__)~10c94f.md) — Returns the name of the method specified by a given selector.
- [`sel_getUid(_:)`](sel_getuid(__)~ee6629.md) — Registers a method name with the Objective-C runtime system.
- [`sel_isEqual(_:_:)`](sel_isequal(____)~8dfadd.md) — Returns a Boolean value that indicates whether two selectors are equal.
