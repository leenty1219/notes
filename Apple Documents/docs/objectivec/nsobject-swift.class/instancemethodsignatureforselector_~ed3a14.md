---
title: "instanceMethodSignatureForSelector:"
path: /documentation/objectivec/nsobject-swift.class/instancemethodsignatureforselector:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/instancemethodsignatureforselector:
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# instanceMethodSignatureForSelector:

*Type Method*

Returns an `NSMethodSignature` object that contains a description of the instance method identified by a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (NSMethodSignature *) instanceMethodSignatureForSelector:(SEL) aSelector;
```

## Parameters

- `aSelector`: A [Selector](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Selector.html#//apple_ref/doc/uid/TP40008195-CH48) that identifies the method for which to return the implementation address.

## Return Value

An `NSMethodSignature` object that contains a description of the instance method identified by `aSelector`, or `nil` if the method can’t be found.

## See Also

### Obtaining Information About Methods

- [`method(for:)`](method(for_)~5bbb7e.md) — Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.
- [`instanceMethod(for:)`](instancemethod(for_)~dd97bf.md) — Locates and returns the address of the implementation of the instance method identified by a given selector.
- [`methodSignatureForSelector:`](methodsignatureforselector_~f58ce7.md) — Returns an `NSMethodSignature` object that contains a description of the method identified by a given selector.
