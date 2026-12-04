---
title: "kCGDisplayStreamSourceRect"
path: /documentation/coregraphics/kcgdisplaystreamsourcerect
url: https://developer.apple.com/documentation/coregraphics/kcgdisplaystreamsourcerect
kind: var
module: Core Graphics
---

# kCGDisplayStreamSourceRect

*Global Variable*

```occ
extern CFStringRef const kCGDisplayStreamSourceRect;
```

## Discussion

This may be used to request a subregion of the display to be provided as the source of the display stream.  Use CGRectCreateDictionaryRepresentation to convert from a CGRect to the value used here.   Note: The coordinate system for the source rectangle is specified in display logical coordinates and not in pixels, in order to match the normal convention on HiDPI displays.
