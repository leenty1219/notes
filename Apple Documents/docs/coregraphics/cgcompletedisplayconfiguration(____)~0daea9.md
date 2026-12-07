---
title: "CGCompleteDisplayConfiguration(_:_:)"
path: /documentation/coregraphics/cgcompletedisplayconfiguration(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgcompletedisplayconfiguration(_:_:)
kind: func
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.0+"
---

# CGCompleteDisplayConfiguration(_:_:)

*Function*

Completes a set of display configuration changes.

**Availability:** Mac Catalyst 13.1+, macOS 10.0+

```swift
func CGCompleteDisplayConfiguration(_ config: CGDisplayConfigRef?, _ option: CGConfigureOption) -> CGError
```

## Parameters

- `config`: The display configuration that contains the desired changes. On return, this configuration is no longer valid.
- `option`: The scope of the display configuration changes. Pass one of the constants listed in [`CGConfigureOption`](cgconfigureoption.md).

## Return Value

A result code. If the request to apply changes is successful, the result is `kCGErrorSuccess`. For other possible values, see [`CGError`](cgerror.md).

## Discussion

This function applies a set of display configuration changes as a single atomic transaction. The duration or scope of the changes depends on the value of the `option` parameter. For more information about possible scopes, see [`CGConfigureOption`](cgconfigureoption.md).

A configuration change can fail if you request an unsupported display mode or if another application is running in full-screen mode.

## See Also

### Functions

- [`CGAcquireDisplayFadeReservation(_:_:)`](cgacquiredisplayfadereservation(____)~ba5fe3.md) — Reserves the fade hardware for a specified time interval.
- [`CGAssociateMouseAndMouseCursorPosition(_:)`](cgassociatemouseandmousecursorposition(__)~1e47c5.md) — Connects or disconnects the mouse and cursor while an application is in the foreground.
- [`CGBeginDisplayConfiguration(_:)`](cgbegindisplayconfiguration(__)~9d5f41.md) — Begins a new set of display configuration changes.
- [`CGCancelDisplayConfiguration(_:)`](cgcanceldisplayconfiguration(__)~05ea8c.md) — Cancels a set of display configuration changes.
- [`CGCaptureAllDisplays()`](cgcapturealldisplays().md) — Obtains exclusive use of all active displays, preventing other applications and system services from using the display or changing its configuration.
- [`CGCaptureAllDisplaysWithOptions(_:)`](cgcapturealldisplayswithoptions(__)~114098.md) — Captures all attached displays, using the specified options.
- [`CGConfigureDisplayFadeEffect(_:_:_:_:_:_:)`](cgconfiguredisplayfadeeffect(____________)~8706db.md) — Modifies the settings of the built-in fade effect that occurs during a display configuration.
- [`CGConfigureDisplayMirrorOfDisplay(_:_:_:)`](cgconfiguredisplaymirrorofdisplay(______)~78c2aa.md) — Changes the configuration of a mirroring set.
- [`CGConfigureDisplayMode(_:_:_:)`](cgconfiguredisplaymode(______)~192624.md) — Configures the display mode of a display. *(deprecated)*
- [`CGConfigureDisplayOrigin(_:_:_:_:)`](cgconfiguredisplayorigin(________)~c94243.md) — Configures the origin of a display relative to the global display coordinate space.
- [`CGConfigureDisplayStereoOperation(_:_:_:_:)`](cgconfiguredisplaystereooperation(________)~f68ebd.md) — Enables or disables stereo operation for a display, as part of a display configuration.
- [`CGConfigureDisplayWithDisplayMode(_:_:_:_:)`](cgconfiguredisplaywithdisplaymode(________)~f81b74.md) — Configures the display mode of a display.
- [`CGCursorIsDrawnInFramebuffer()`](cgcursorisdrawninframebuffer().md) — Returns a Boolean value indicating whether the mouse cursor is drawn in framebuffer memory. *(deprecated)*
- [`CGCursorIsVisible()`](cgcursorisvisible().md) — Returns a Boolean value indicating whether the mouse cursor is visible. *(deprecated)*
- [`CGDirectDisplayCopyCurrentMetalDevice(_:)`](cgdirectdisplaycopycurrentmetaldevice(__)~fda5e3.md) — Returns the GPU device instance that’s currently driving a display.
