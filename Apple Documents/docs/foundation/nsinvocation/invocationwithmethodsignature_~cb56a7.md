---
title: "invocationWithMethodSignature:"
path: /documentation/foundation/nsinvocation/invocationwithmethodsignature:
url: https://developer.apple.com/documentation/foundation/nsinvocation/invocationwithmethodsignature:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invocationWithMethodSignature:

*Type Method*

Returns an `NSInvocation` object able to construct messages using a given method signature.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSInvocation *) invocationWithMethodSignature:(NSMethodSignature *) sig;
```

## Parameters

- `sig`: An object encapsulating a method signature.

## Discussion

The new object must have its selector set with [`NSInvocation`](../nsinvocation.md) and its arguments set with [`setArgument:atIndex:`](setargument_atindex_~dbdc0f.md) before it can be invoked. Do not use the [`alloc`](../../objectivec/nsobject-swift.class/alloc.md)/[`init()`](../../objectivec/nsobject-swift.class/init().md) approach to create `NSInvocation` objects.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)
