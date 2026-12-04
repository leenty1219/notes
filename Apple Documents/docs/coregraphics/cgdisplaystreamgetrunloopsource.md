---
title: "CGDisplayStreamGetRunLoopSource"
path: /documentation/coregraphics/cgdisplaystreamgetrunloopsource
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamgetrunloopsource
kind: func
module: Core Graphics
---

# CGDisplayStreamGetRunLoopSource

*Function*

```occ
extern CFRunLoopSourceRefCGDisplayStreamGetRunLoopSource(CGDisplayStreamRef displayStream);
```

## Parameters

- `displayStream`: The CGDisplayStream object

## Return Value

The CFRunLoopSource for this displayStream.  Note: This function will return NULL if the display stream was created via  CGDisplayStreamCreateWithDispatchQueue().

## Discussion

Return the singleton CFRunLoopSourceRef for a CGDisplayStream.
