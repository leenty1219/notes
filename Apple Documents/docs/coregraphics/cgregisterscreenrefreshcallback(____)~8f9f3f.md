---
title: "CGRegisterScreenRefreshCallback(_:_:)"
path: /documentation/coregraphics/cgregisterscreenrefreshcallback(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgregisterscreenrefreshcallback(_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+ (deprecated 13.1)"
---

# CGRegisterScreenRefreshCallback(_:_:)

*Function*

Registers a callback function to be invoked when local displays are refreshed or modified.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func CGRegisterScreenRefreshCallback(_ callback: CGScreenRefreshCallback, _ userInfo: UnsafeMutableRawPointer?) -> CGError
```

## Parameters

- `callback`: A pointer to the callback function to be registered.
- `userInfo`: A pointer to user-defined data, or `NULL`. The `userParameter` argument is passed back to the callback function each time it’s invoked.

## Return Value

A result code. See `Core Graphics Data Types and Constants`.

## Discussion

A callback function may be registered multiple times with different user-defined data pointers, resulting in multiple registration entries.  For each registration, when notification is no longer needed, you should call the function [`CGUnregisterScreenRefreshCallback(_:_:)`](cgunregisterscreenrefreshcallback(____)~d959af.md) to remove the registration.

The callback function you register is invoked only if your application has an active event loop. The callback is invoked in the same thread of execution that is processing events within your application.

### Special Considerations

In OS X v10.4 and earlier, the result code returned by this function is a random value and should be ignored. In macOS 10.5 and later, the result code is valid.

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
