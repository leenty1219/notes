---
title: "CGGetDisplayTransferByFormula(_:_:_:_:_:_:_:_:_:_:)"
path: /documentation/coregraphics/cggetdisplaytransferbyformula(_:_:_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cggetdisplaytransferbyformula(_:_:_:_:_:_:_:_:_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.0+"
---

# CGGetDisplayTransferByFormula(_:_:_:_:_:_:_:_:_:_:)

*Function*

Gets the coefficients of the gamma transfer formula for a display.

**Availability:** Mac Catalyst 13.1+, macOS 10.0+

```swift
func CGGetDisplayTransferByFormula(_ display: CGDirectDisplayID, _ redMin: UnsafeMutablePointer<CGGammaValue>?, _ redMax: UnsafeMutablePointer<CGGammaValue>?, _ redGamma: UnsafeMutablePointer<CGGammaValue>?, _ greenMin: UnsafeMutablePointer<CGGammaValue>?, _ greenMax: UnsafeMutablePointer<CGGammaValue>?, _ greenGamma: UnsafeMutablePointer<CGGammaValue>?, _ blueMin: UnsafeMutablePointer<CGGammaValue>?, _ blueMax: UnsafeMutablePointer<CGGammaValue>?, _ blueGamma: UnsafeMutablePointer<CGGammaValue>?) -> CGError
```

## Parameters

- `display`: The identifier of the display to access.
- `redMin`: The minimum value of the red channel in the gamma table. The value is a number in the interval `[0, redMax]`.
- `redMax`: The maximum value of the red channel in the gamma table. The value is a number in the interval `[redMin, 1]`.
- `redGamma`: A positive value used to compute the red channel in the gamma table.
- `greenMin`: The minimum value of the green channel in the gamma table. The value is a number in the interval `[0, greenMax]`.
- `greenMax`: The maximum value of the green channel in the gamma table. The value is a number in the interval `[greenMin, 1]`.
- `greenGamma`: A positive value used to compute the green channel in the gamma table.
- `blueMin`: The minimum value of the blue channel in the gamma table. The value is a number in the interval `[0, blueMax]`.
- `blueMax`: The maximum value of the blue channel in the gamma table. The value is a number in the interval `[blueMin, 1]`.
- `blueGamma`: A positive value used to compute the blue channel in the gamma table.

## Return Value

A result code. To interpret the result code, see [`CGError`](cgerror.md).

## Discussion

For information about the gamma transfer formula, see the description of the function [`CGSetDisplayTransferByFormula(_:_:_:_:_:_:_:_:_:_:)`](cgsetdisplaytransferbyformula(____________________)~601efc.md).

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
