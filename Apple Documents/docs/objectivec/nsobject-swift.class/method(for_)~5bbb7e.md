---
title: "method(for:)"
path: /documentation/objectivec/nsobject-swift.class/method(for:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/method(for:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# method(for:)

*Instance Method*

Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func method(for aSelector: Selector!) -> IMP!
```

## Parameters

- `aSelector`: A [Selector](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Selector.html#//apple_ref/doc/uid/TP40008195-CH48) that identifies the method for which to return the implementation address. The selector must be a valid and non-`NULL`. If in doubt, use the [`responds(to:)`](../nsobjectprotocol/responds(to_)~cadf98.md) method to check before passing the selector to [`method(for:)`](method(for_)~5bbb7e.md).

## Return Value

The address of the receiver’s implementation of the `aSelector`.

## Discussion

If the receiver is an instance, `aSelector` should refer to an instance method; if the receiver is a class, it should refer to a class method.

## See Also

### Obtaining Information About Methods

- [`instanceMethod(for:)`](instancemethod(for_)~dd97bf.md) — Locates and returns the address of the implementation of the instance method identified by a given selector.
