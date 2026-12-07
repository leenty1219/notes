---
title: "methodSignatureForSelector:"
path: /documentation/objectivec/nsobject-swift.class/methodsignatureforselector:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/methodsignatureforselector:
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# methodSignatureForSelector:

*Instance Method*

Returns an `NSMethodSignature` object that contains a description of the method identified by a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
- (NSMethodSignature *) methodSignatureForSelector:(SEL) aSelector;
```

## Parameters

- `aSelector`: A [Selector](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Selector.html#//apple_ref/doc/uid/TP40008195-CH48) that identifies the method for which to return the implementation address. When the receiver is an instance, `aSelector` should identify an instance method; when the receiver is a class, it should identify a class method.

## Return Value

An `NSMethodSignature` object that contains a description of the method identified by `aSelector`, or `nil` if the method can’t be found.

## Discussion

This method is used in the implementation of protocols. This method is also used in situations where an `NSInvocation` object must be created, such as during message forwarding. If your object maintains a delegate or is capable of handling messages that it does not directly implement, you should override this method to return an appropriate method signature.

## See Also

### Related Documentation

- [`forwardInvocation:`](forwardinvocation_~4b73ec.md) — Overridden by subclasses to forward messages to other objects.

### Obtaining Information About Methods

- [`method(for:)`](method(for_)~5bbb7e.md) — Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.
- [`instanceMethod(for:)`](instancemethod(for_)~dd97bf.md) — Locates and returns the address of the implementation of the instance method identified by a given selector.
- [`instanceMethodSignatureForSelector:`](instancemethodsignatureforselector_~ed3a14.md) — Returns an `NSMethodSignature` object that contains a description of the instance method identified by a given selector.
