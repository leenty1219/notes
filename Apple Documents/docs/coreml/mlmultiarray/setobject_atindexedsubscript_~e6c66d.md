---
title: "setObject:atIndexedSubscript:"
path: /documentation/coreml/mlmultiarray/setobject:atindexedsubscript:
url: https://developer.apple.com/documentation/coreml/mlmultiarray/setobject:atindexedsubscript:
kind: method
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# setObject:atIndexedSubscript:

*Instance Method*

Assigns a number to the multiarray’s element at the location that the linear offset defines.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```occ
- (void) setObject:(NSNumber *) obj atIndexedSubscript:(NSInteger) idx;
```

## Parameters

- `obj`: An [`NSNumber`](../../foundation/nsnumber.md) to assign to the element.
- `idx`: A linear offset index that represents a position the multiarray in the first major order.

## See Also

### Accessing a multiarray’s elements

- [`setObject:forKeyedSubscript:`](setobject_forkeyedsubscript_~f08b8e.md) — Assigns a number to the multiarray’s element at the location that the number array defines.
- [`getBytesWithHandler:`](getbyteswithhandler_~fc56e9.md) — Get the underlying buffer pointer to read.
- [`getMutableBytesWithHandler:`](getmutablebyteswithhandler_~20c48d.md) — Get the underlying buffer pointer to mutate.
- [`pixelBuffer`](pixelbuffer.md) — A reference to the multiarray’s underlying pixel buffer.
- [`dataPointer`](datapointer.md) — A pointer to the multiarray’s underlying memory. *(deprecated)*
