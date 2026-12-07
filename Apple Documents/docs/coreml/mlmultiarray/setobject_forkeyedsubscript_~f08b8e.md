---
title: "setObject:forKeyedSubscript:"
path: /documentation/coreml/mlmultiarray/setobject:forkeyedsubscript:
url: https://developer.apple.com/documentation/coreml/mlmultiarray/setobject:forkeyedsubscript:
kind: method
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# setObject:forKeyedSubscript:

*Instance Method*

Assigns a number to the multiarray’s element at the location that the number array defines.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```occ
- (void) setObject:(NSNumber *) obj forKeyedSubscript:(NSArray<NSNumber *> *) key;
```

## Parameters

- `obj`: An [`NSNumber`](../../foundation/nsnumber.md) to assign to the element.
- `key`: An [`NSNumber`](../../foundation/nsnumber.md) array that represents an element’s position in the multiarray. Each element of `key` is an index into the multiarray’s corresponding dimension.

## Discussion

See [`subscript(_:)`](subscript(__)-3d9el~8f1e5e.md) for the method’s getter counterpart.

## See Also

### Accessing a multiarray’s elements

- [`setObject:atIndexedSubscript:`](setobject_atindexedsubscript_~e6c66d.md) — Assigns a number to the multiarray’s element at the location that the linear offset defines.
- [`getBytesWithHandler:`](getbyteswithhandler_~fc56e9.md) — Get the underlying buffer pointer to read.
- [`getMutableBytesWithHandler:`](getmutablebyteswithhandler_~20c48d.md) — Get the underlying buffer pointer to mutate.
- [`pixelBuffer`](pixelbuffer.md) — A reference to the multiarray’s underlying pixel buffer.
- [`dataPointer`](datapointer.md) — A pointer to the multiarray’s underlying memory. *(deprecated)*
