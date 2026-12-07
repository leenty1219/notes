---
title: "frameLength"
path: /documentation/foundation/nsmethodsignature/framelength
url: https://developer.apple.com/documentation/foundation/nsmethodsignature/framelength
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# frameLength

*Instance Property*

The number of bytes that the arguments, taken together, occupy on the stack.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
@property (readonly) NSUInteger frameLength;
```

## Discussion

This number varies with the hardware architecture the application runs on.

## See Also

### Getting Information on Argument Types

- [`getArgumentTypeAtIndex:`](getargumenttypeatindex_~7a447c.md) — Returns the type encoding for the argument at a given index.
- [`numberOfArguments`](numberofarguments.md) — The number of arguments recorded in the receiver.
