---
title: "CGFontCreateWithPlatformFont"
path: /documentation/coregraphics/cgfontcreatewithplatformfont
url: https://developer.apple.com/documentation/coregraphics/cgfontcreatewithplatformfont
kind: func
module: Core Graphics
platforms: "macOS 10.0+ (deprecated 10.6)"
---

# CGFontCreateWithPlatformFont

*Function*

Creates a font object from an Apple Type Services (ATS) font.

**Availability:** macOS 10.0+ (deprecated 10.6)

```occ
extern CGFontRefCGFontCreateWithPlatformFont(void *platformFontReference);
```

## Parameters

- `platformFontReference`: A generic pointer to a font object. The font should be of a type appropriate to the platform on which your program is running. For macOS, you should pass a pointer to an ATS font.

## Return Value

The font object, or `NULL` if the platform font could not be located. In Objective-C, you’re responsible for releasing this object using [`CGFontRelease`](cgfontrelease.md).

## Discussion

Before drawing text in a Core Graphics context, you must set the font in the current graphics state. For ATS Fonts, call this function to create a font, and pass it to [`setFont(_:)`](cgcontext/setfont(__)~e793cc.md).

### Special Considerations

This function is deprecated because it takes a pointer to an `ATSFontRef` object—itself deprecated—and is used almost solely by QuickDraw-based applications. There’s no direct one-to-one replacement for the function. Clients using ATSUI and QuickDraw should move to Core Text and Core Graphics instead.

## See Also

### Creating Font Objects

- [`init(_:)`](cgfont/init(__)-9aour~71ddd8.md) — Creates a font object from data supplied from a data provider.
- [`init(_:)`](cgfont/init(__)-1p4b~b1fcd1.md) — Creates a font object corresponding to the font specified by a PostScript or full name.
