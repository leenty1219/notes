---
title: "invoke"
path: /documentation/foundation/nsinvocation/invoke
url: https://developer.apple.com/documentation/foundation/nsinvocation/invoke
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invoke

*Instance Method*

Sends the receiver’s message (with arguments) to its target and sets the return value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) invoke;
```

## Discussion

You must set the receiver’s target, selector, and argument values before calling this method.

## See Also

### Related Documentation

- [`selector`](selector.md) — The receiver’s selector, or 0 if it hasn’t been set.
- [`setArgument:atIndex:`](setargument_atindex_~dbdc0f.md) — Sets an argument of the receiver.
- [`getReturnValue:`](getreturnvalue_~059a5c.md) — Gets the invocation’s return value.

### Dispatching an Invocation

- [`invokeWithTarget:`](invokewithtarget_~f46482.md) — Sets the receiver’s target, sends the receiver’s message (with arguments) to that target, and sets the return value.
