---
title: "writeData:"
path: /documentation/foundation/nsurlhandle/writedata:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/writedata:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# writeData:

*Instance Method*

Attempts to write a specified set of data to the location specified by the receiver’s URL.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (BOOL) writeData:(NSData *) data;
```

## Parameters

- `data`: The data to write.

## Return Value

[`true`](../../swift/true.md) if successful, [`false`](../../swift/false.md) otherwise.

## Discussion

Must be overridden by subclasses.
