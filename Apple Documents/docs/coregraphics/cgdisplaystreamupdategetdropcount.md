---
title: "CGDisplayStreamUpdateGetDropCount"
path: /documentation/coregraphics/cgdisplaystreamupdategetdropcount
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamupdategetdropcount
kind: func
module: Core Graphics
---

# CGDisplayStreamUpdateGetDropCount

*Function*

```occ
extern size_t CGDisplayStreamUpdateGetDropCount(CGDisplayStreamUpdateRef updateRef);
```

## Parameters

- `updateRef`: The CGDisplayStreamUpdateRef

## Return Value

The number of dropped frames

## Discussion

Return how many frames (if any) have been dropped since the last call to the handler.

This call is primarily useful for performance measurement to determine if the client is keeping up with all WindowServer updates.
