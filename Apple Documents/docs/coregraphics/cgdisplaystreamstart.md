---
title: "CGDisplayStreamStart"
path: /documentation/coregraphics/cgdisplaystreamstart
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamstart
kind: func
module: Core Graphics
---

# CGDisplayStreamStart

*Function*

```occ
extern CGError CGDisplayStreamStart(CGDisplayStreamRef displayStream);
```

## Parameters

- `displayStream`: To be started

## Return Value

kCGErrorSuccess If the display stream was started, otherwise an error.

## Discussion

Begin delivering frame updates to the handler block.
