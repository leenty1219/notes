---
title: "methodSignatureForSelector:"
path: /documentation/foundation/nsproxy/methodsignatureforselector:
url: https://developer.apple.com/documentation/foundation/nsproxy/methodsignatureforselector:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# methodSignatureForSelector:

*Instance Method*

Raises `NSInvalidArgumentException`. Override this method in your concrete subclass to return a proper `NSMethodSignature` object for the given selector and the class your proxy objects stand in for.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (NSMethodSignature *) methodSignatureForSelector:(SEL) sel;
```

## Parameters

- `sel`: The selector for which to return a method signature.

## Return Value

Not applicable. The implementation provided by `NSProxy` raises an exception.

## Discussion

Be sure to avoid an infinite loop when necessary by checking that `sel` isn’t the selector for this method itself and by not sending any message that might invoke this method.

For example, if your proxy merely forwards messages to an instance variable named `realObject`, it can implement [`methodSignatureForSelector:`](methodsignatureforselector_~f58ce7.md) like this:

```objc
– (NSMethodSignature *)methodSignatureForSelector:(SEL)aSelector
{
    return [realObject methodSignatureForSelector:aSelector];
}
```

## See Also

### Related Documentation

- [`methodSignatureForSelector:`](../../objectivec/nsobject-swift.class/methodsignatureforselector_~f58ce7.md) — Returns an `NSMethodSignature` object that contains a description of the method identified by a given selector.

### Handling Unimplemented Methods

- [`forwardInvocation(_:)`](forwardinvocation(__)~f3abd2.md) — Passes a given invocation to the real object the proxy represents.
