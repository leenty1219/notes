---
title: "CGGetDisplaysWithRect(_:_:_:_:)"
path: /documentation/coregraphics/cggetdisplayswithrect(_:_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cggetdisplayswithrect(_:_:_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.0+"
---

# CGGetDisplaysWithRect(_:_:_:_:)

*Function*

Gets a list of online displays with bounds that intersect the specified rectangle.

**Availability:** Mac Catalyst 13.1+, macOS 10.0+

```swift
func CGGetDisplaysWithRect(_ rect: CGRect, _ maxDisplays: UInt32, _ displays: UnsafeMutablePointer<CGDirectDisplayID>?, _ matchingDisplayCount: UnsafeMutablePointer<UInt32>?) -> CGError
```

## Parameters

- `rect`: The location and size of a rectangle in the global display coordinate space. The origin is the upper-left corner of the main display.
- `maxDisplays`: The size of the `displays` array. This value determines the maximum number of displays that can be returned in the `displays` parameter. Generally, you should specify a number greater than 0 for this parameter. If you specify 0, the value returned in `matchingDisplayCount` is undefined and this function sets the `displays` parameter to `NULL`.
- `displays`: A pointer to storage provided by the caller for an array of display IDs. On return, the array contains a list of displays whose bounds intersect the specified rectangle.
- `matchingDisplayCount`: A pointer to a display count variable provided by the caller. On return, this variable contains the number of displays that were returned in the `displays` parameter. You must provide a non-`NULL` value for this parameter.

## Return Value

A result code. See `Core Graphics Data Types and Constants`.

## Discussion

If the `dspys` array is `NULL`, this function ignores the `maxDisplays` parameter. If the `maxDisplays` parameter is `0`, this function ignores the `displays` array. In any case, this function fills in the `matchingDisplayCount` pointer with the number of displays that intersect the specified rectangle.

## See Also

### Functions

- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGCompleteDisplayConfiguration(_:_:)`](cgcompletedisplayconfiguration(____)~0daea9.md) — Completes a set of display configuration changes.
- [`CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)`](cgconfiguredisplayfadeeffect(____________)~8706db.md) — Modifies the settings of the built-in fade effect that occurs during a display configuration.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.
- [`CGCursorIsDrawnInFramebuffer()`](cgcursorisdrawninframebuffer().md) — Returns a Boolean value indicating whether the mouse cursor is drawn in framebuffer memory. *(deprecated)*
- [`CGCursorIsVisible()`](cgcursorisvisible().md) — Returns a Boolean value indicating whether the mouse cursor is visible. *(deprecated)*
