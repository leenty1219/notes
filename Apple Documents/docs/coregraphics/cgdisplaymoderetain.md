---
title: "CGDisplayModeRetain"
path: /documentation/coregraphics/cgdisplaymoderetain
url: https://developer.apple.com/documentation/coregraphics/cgdisplaymoderetain
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.6+"
---

# CGDisplayModeRetain

*Function*

Retains a Core Graphics display mode.

**Availability:** Mac Catalyst 13.1+, macOS 10.6+

```occ
extern CGDisplayModeRefCGDisplayModeRetain(CGDisplayModeRef mode);
```

## Parameters

- `mode`: A display mode to be retained.

## Return Value

The input value `mode`.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `mode` parameter is `NULL`.

## See Also

### Functions

- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGColorConversionInfoCreateFromList`](cgcolorconversioninfocreatefromlist.md) — Creates a conversion between an arbitrary number of specified color spaces.
- [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md) — Completes a set of display configuration changes.
- [`CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)`](cgconfiguredisplayfadeeffect(____________)~8706db.md) — Modifies the settings of the built-in fade effect that occurs during a display configuration.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.
- [`CGContextDrawPDFDocument`](cgcontextdrawpdfdocument.md) *(deprecated)*
