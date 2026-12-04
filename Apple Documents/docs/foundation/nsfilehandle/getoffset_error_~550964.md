---
title: "getOffset:error:"
path: /documentation/foundation/nsfilehandle/getoffset:error:
url: https://developer.apple.com/documentation/foundation/nsfilehandle/getoffset:error:
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# getOffset:error:

*Instance Method*

Get the current position of the file pointer within the file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (BOOL) getOffset:(unsigned long long *) offsetInFile error:(NSError **) error;
```

## Parameters

- `offsetInFile`: When the return value is [`true`](../../swift/true.md), this provides the current position of the file pointer within the file.
- `error`: When the return value is [`false`](../../swift/false.md), this provides an [`NSError`](../nserror.md) indicating why the operation failed.

## Return Value

Returns [`false`](../../swift/false.md) when there was an error. Otherwise, returns  [`true`](../../swift/true.md) and sets the `offsetInFile` parameter’s pointee to the current position of the file pointer within the file.

## Discussion

Returns [`false`](../../swift/false.md) if called on a file handle representing a pipe or socket, or if the file descriptor is closed.

## See Also

### Seeking within a file

- [`seekToEndReturningOffset:error:`](seektoendreturningoffset_error_~ad0bb1.md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset.
- [`seek(toOffset:)`](../filehandle/seek(tooffset_)~b2d1ec.md) — Moves the file pointer to the specified offset within the file.
