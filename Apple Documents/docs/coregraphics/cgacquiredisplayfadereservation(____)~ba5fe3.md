---
title: "CGAcquireDisplayFadeReservation(_:_:)"
path: /documentation/coregraphics/cgacquiredisplayfadereservation(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgacquiredisplayfadereservation(_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.2+"
---

# CGAcquireDisplayFadeReservation(_:_:)

*Function*

Reserves the fade hardware for a specified time interval.

**Availability:** Mac Catalyst 13.1+, macOS 10.2+

```swift
func CGAcquireDisplayFadeReservation(_ seconds: CGDisplayReservationInterval, _ token: UnsafeMutablePointer<CGDisplayFadeReservationToken>?) -> CGError
```

## Parameters

- `seconds`: The desired number of seconds to reserve the fade hardware. An application can specify any value in the interval `(0, kCGMaxDisplayReservationInterval]`.
- `token`: A pointer to storage (provided by the caller) for a fade reservation token. On return, the storage contains a new token.

## Return Value

Returns [`CGError.noneAvailable`](cgerror/noneavailable.md) if another fade reservation is in effect. Otherwise, returns [`CGError.success`](cgerror/success.md).

## Discussion

Before performing a fade operation, an application must reserve the fade hardware for a specified period of time. Quartz returns a token that represents a new fade reservation. The application uses this token as an argument in subsequent calls to other display fade functions.

During the fade reservation interval, the application has exclusive rights to use the fade hardware. At the end of the interval, the token becomes invalid and the hardware automatically returns to a normal state. Typically, the application calls [`CGReleaseDisplayFadeReservation(_:)`](cgreleasedisplayfadereservation(__)~de1ad2.md) to release the fade reservation before it expires.

## See Also

### Functions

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
- [`CGDirectDisplayCopyCurrentMetalDevice(_:)`](cgdirectdisplaycopycurrentmetaldevice(__)~fda5e3.md) — Returns the GPU device instance that’s currently driving a display.
