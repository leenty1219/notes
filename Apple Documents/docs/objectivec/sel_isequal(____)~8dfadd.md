---
title: "sel_isEqual(_:_:)"
path: /documentation/objectivec/sel_isequal(_:_:)
url: https://developer.apple.com/documentation/objectivec/sel_isequal(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# sel_isEqual(_:_:)

*Function*

Returns a Boolean value that indicates whether two selectors are equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func sel_isEqual(_ lhs: Selector, _ rhs: Selector) -> Bool
```

## Parameters

- `lhs`: The selector to compare with `rhs`.
- `rhs`: The selector to compare with `lhs`.

## Return Value

[`YES`](yes.md) if `rhs` and `rhs` are equal, otherwise [`NO`](no.md).

## Discussion

`sel_isEqual` is equivalent to `==`.

## See Also

### Working with Selectors

- [`sel_getName(_:)`](sel_getname(__)~10c94f.md) — Returns the name of the method specified by a given selector.
- [`sel_registerName(_:)`](sel_registername(__)~e48e13.md) — Registers a method with the Objective-C runtime system, maps the method name to a selector, and returns the selector value.
- [`sel_getUid(_:)`](sel_getuid(__)~ee6629.md) — Registers a method name with the Objective-C runtime system.
