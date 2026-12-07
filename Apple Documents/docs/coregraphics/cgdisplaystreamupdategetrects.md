---
title: "CGDisplayStreamUpdateGetRects"
path: /documentation/coregraphics/cgdisplaystreamupdategetrects
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamupdategetrects
kind: func
module: Core Graphics
---

# CGDisplayStreamUpdateGetRects

*Function*

```occ
extern const CGRect *CGDisplayStreamUpdateGetRects(CGDisplayStreamUpdateRef updateRef, CGDisplayStreamUpdateRectType rectType, size_t *rectCount);
```

## Parameters

- `updateRef`: The CGDisplayStreamUpdateRef
- `rectCount`: A pointer to where the count of the number of rectangles in the array is to be returned. Must not be NULL.

## Return Value

A pointer to the array of CGRectangles.  This array should not be freed by the caller.

## Discussion

Returns a pointer to an array of CGRect structs that describe what parts of the frame have changed relative to the previously delivered frame.   This rectangle list encapsulates both the update rectangles and movement rectangles.
